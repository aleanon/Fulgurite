// R7 §3 A: a `type` alias, a `hashbrown` path, `VecDeque`, `String`.
type Cache = hashbrown::HashMap<u64, Vec<u8>>;
type Outer = Cache;

pub struct Store {
    cache: Cache,
    outer: Outer,
    direct: hashbrown::HashMap<u32, u32>,
    queue: std::collections::VecDeque<u8>,
    name: String,
    pending: Option<Vec<u8>>,
}
