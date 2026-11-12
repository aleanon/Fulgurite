//! A minimal PNG encoder — stored (uncompressed) deflate, so no
//! dependency. `ui.screenshot` returns an image an agent can open
//! directly; a PPM would need converting first, and the whole point of
//! the method is that the agent looks at the frame without leaving the
//! protocol.

fn crc32(data: &[u8]) -> u32 {
    let mut c = 0xFFFF_FFFFu32;
    for &b in data {
        c ^= b as u32;
        for _ in 0..8 {
            c = if c & 1 != 0 { 0xEDB8_8320 ^ (c >> 1) } else { c >> 1 };
        }
    }
    !c
}

fn adler32(data: &[u8]) -> u32 {
    let (mut a, mut b) = (1u32, 0u32);
    for &x in data {
        a = (a + x as u32) % 65521;
        b = (b + a) % 65521;
    }
    (b << 16) | a
}

fn chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    let mut body = Vec::with_capacity(4 + data.len());
    body.extend_from_slice(kind);
    body.extend_from_slice(data);
    out.extend_from_slice(&body);
    out.extend_from_slice(&crc32(&body).to_be_bytes());
}

/// Encode RGBA8 pixels as a PNG.
///
/// `None` when there is no picture to encode (M91/R-l-16): a zero
/// width or height, which the PNG specification forbids in an IHDR, or
/// an `rgba` that is not `width × height × 4` bytes. It used to split
/// rows with a chunk size of `width × 4`, which panics at zero, and with
/// a zero height wrote a zlib stream holding no deflate block.
pub fn encode_rgba(width: u32, height: u32, rgba: &[u8]) -> Option<Vec<u8>> {
    // Filter byte 0 per scanline, then the raw bytes.
    let stride = width as usize * 4;
    if width == 0 || height == 0 || stride.checked_mul(height as usize) != Some(rgba.len()) {
        return None;
    }
    let mut raw = Vec::with_capacity((stride + 1) * height as usize);
    for row in rgba.chunks_exact(stride) {
        raw.push(0);
        raw.extend_from_slice(row);
    }

    // zlib: header, then stored blocks of at most 65535 bytes, then adler.
    let mut z = vec![0x78, 0x01];
    let mut chunks = raw.chunks(65535).peekable();
    while let Some(c) = chunks.next() {
        z.push(u8::from(chunks.peek().is_none()));
        let n = c.len() as u16;
        z.extend_from_slice(&n.to_le_bytes());
        z.extend_from_slice(&(!n).to_le_bytes());
        z.extend_from_slice(c);
    }
    z.extend_from_slice(&adler32(&raw).to_be_bytes());

    let mut out = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
    let mut ihdr = Vec::with_capacity(13);
    ihdr.extend_from_slice(&width.to_be_bytes());
    ihdr.extend_from_slice(&height.to_be_bytes());
    ihdr.extend_from_slice(&[8, 6, 0, 0, 0]); // 8-bit RGBA
    chunk(&mut out, b"IHDR", &ihdr);
    chunk(&mut out, b"IDAT", &z);
    chunk(&mut out, b"IEND", &[]);
    Some(out)
}

/// Standard base64, no dependency.
pub fn base64(data: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for c in data.chunks(3) {
        let n = (c[0] as u32) << 16
            | (*c.get(1).unwrap_or(&0) as u32) << 8
            | *c.get(2).unwrap_or(&0) as u32;
        out.push(T[(n >> 18) as usize & 63] as char);
        out.push(T[(n >> 12) as usize & 63] as char);
        out.push(if c.len() > 1 { T[(n >> 6) as usize & 63] as char } else { '=' });
        out.push(if c.len() > 2 { T[n as usize & 63] as char } else { '=' });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// M91/R-l-16: no pixels, no PNG; and the pixels handed over must be
    /// the picture's.
    #[test]
    fn a_frame_with_no_pixels_or_the_wrong_number_is_not_encoded() {
        for (w, h, len) in [(0u32, 1u32, 0usize), (1, 0, 0), (0, 0, 0), (2, 2, 15), (2, 2, 20)] {
            let r = std::panic::catch_unwind(|| encode_rgba(w, h, &vec![7; len]));
            println!("{w}x{h} with {len} bytes -> {:?}", r.as_ref().map(|o| o.as_ref().map(Vec::len)).map_err(|_| "PANICKED"));
            assert!(matches!(r, Ok(None)), "{w}x{h} with {len} bytes was encoded, or panicked");
        }
    }

    /// The accepting direction: a 2 × 2 frame is a PNG whose IHDR says
    /// 2 × 2 and whose one stored block is final and holds both rows.
    #[test]
    fn a_frame_is_encoded_with_its_size_and_one_final_block() {
        let png = encode_rgba(2, 2, &[9; 16]).expect("a 2 x 2 frame of 16 bytes encodes");
        assert_eq!(&png[..8], &[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]);
        assert_eq!(&png[12..16], b"IHDR");
        assert_eq!((&png[16..20], &png[20..24]), (&2u32.to_be_bytes()[..], &2u32.to_be_bytes()[..]));
        let idat = png.windows(4).position(|w| w == b"IDAT").expect("an IDAT chunk") + 4;
        // zlib header, then a final stored block of 2 rows × (1 + 8) bytes.
        println!("IDAT starts {:02x?}", &png[idat..idat + 7]);
        assert_eq!(&png[idat..idat + 7], &[0x78, 0x01, 1, 18, 0, !18u8, 0xFF]);
    }
}
