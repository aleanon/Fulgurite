#!/usr/bin/env bash
# The embedded comparison arm: fulgurite against LVGL on one device --
# M92/T92.49 (R-g-critic-1's embedded half; owner decisions D5 and D16,
# docs/plan-goal-fixes-d06e7bec.md §4). docs/results-competitive.md §9
# owns every figure; this is the method.
#
#   ./run.sh            measure, and write §9's block with the SHA and date
#   ./run.sh smoke      measure and assert, write nothing (`just check-extra`)
#
# THE DEVICE. Both sides are built for thumbv7em-none-eabihf (a
# Cortex-M4F) and run under `qemu-system-arm -M mps2-an386` with
# fixtures/embedded/fwq.ld's memory map: the board, the linker script and
# the stack-painting method `just stack` uses. The panel is 320x240 RGB565
# with its own memory and no framebuffer; each side paints into an 8-row
# line buffer (5,120 B) and sends only what changed.
#
# THE SCENE (scene.c says how it is written). fulgurite's
# `firmware_partial` tree, and its session: the first frame, the bound
# label changed from 0 to 1, the field's caret shown, a frame in which
# nothing changed. LVGL draws it in fulgurite's own baked face, converted
# to LVGL's font format (face.c, held to the face by
# fixtures/embedded/tests/lvgl_face.rs), so the two images carry the same
# coverage bytes. That it is the same scene is checked, not claimed: each
# side's panel after the session is written out (fulgurite's by `embedded
# --panel`, LVGL's by host.c) and the pixels that differ are counted and
# held under SCENE_BOUND, as stray ink (the check says why).
#
# WHAT IS MEASURED, each from the same build:
#   flash   `.text + .rodata + .ARM.exidx` of the image that runs the
#           session and nothing else: fulgurite's `firmware_partial` on the
#           gated `size` profile (opt-level z, fat LTO), and LVGL's
#           firmware.c built `-Os -flto` with section GC; and each less its
#           face, so the frameworks are compared without the data they
#           share.
#   RAM     what the session holds. fulgurite: the tree, `Streaming<18>`
#           and the line buffer, as `fwq` prints them (no statics, no
#           heap). LVGL: its pool's high-water mark after the session
#           (`lv_mem_monitor`), its other statics (.bss + .data less the
#           pool and the line buffer), and the line buffer. The pool
#           lv_conf.h's LV_MEM_SIZE reserves is configuration, printed apart.
#   stack   under qemu, painted and scanned, both calibrated against a
#           2,000 B local: one update for the label change and for the
#           caret, and LVGL's first frame and its start (lv_init and the
#           tree), beside fulgurite's cold frame.
#   pixels  sent to the panel for each step, out of 76,800.
# NOT MEASURED: time. qemu is not cycle-accurate, and this qemu has no
# instruction-count plugin, so a figure read from it would be the
# emulator's. A frame time needs the board.
#
# LVGL is the vendored v9.6.0 subset (vendor.sh pins it and says why it
# is a subset); every unpacked file's SHA-256 is checked against
# sources.sha256 before anything is compiled, and nothing is fetched.
# It needs arm-none-eabi-gcc with newlib (D16), qemu-system-arm, the thumb
# target and a host C compiler; without the first three it exits 77
# (scripts/probe.sh).
set -uo pipefail
export LC_ALL=C

HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
REPO=$(cd "$HERE/../.." && pwd)
MODE=${1:-measure}
case $MODE in measure|smoke) ;; *) echo "usage: run.sh [measure|smoke]" >&2; exit 2 ;; esac
DOC=$REPO/docs/results-competitive.md
VERSION=9.6.0
PANEL=76800
# The scene check (below): stray ink, each way. 0 and 0 at the arm's
# first run; the smallest injection read 152.
SCENE_BOUND=16

cd "$REPO" || exit 1
./scripts/probe.sh thumb qemu armgcc || exit $?

fail() { echo "lvgl-arm: FAIL: $*" >&2; status=1; }
die() { echo "lvgl-arm: $*" >&2; exit 1; }
status=0

B=${CARGO_TARGET_DIR:-$REPO/target}/lvgl-arm
rm -rf "${B:?}"
mkdir -p "$B/src" "$B/thumb" "$B/host"

# ---- LVGL, unpacked and checked -------------------------------------------
tar -xJf "$HERE/lvgl-$VERSION-subset.tar.xz" -C "$B/src" || die "could not unpack the vendored subset"
(cd "$B/src" && sha256sum -c --quiet "$HERE/sources.sha256") || die "a vendored LVGL file is not the one sources.sha256 pins"
listed=$(wc -l < "$HERE/sources.sha256"); unpacked=$(cd "$B/src" && find . -type f | wc -l)
[ "$listed" -eq "$unpacked" ] || die "the subset holds $unpacked files and sources.sha256 lists $listed"
echo "lvgl-arm: LVGL v$VERSION, $unpacked vendored files, each upstream's by SHA-256"

L=$B/src
INC="-I$HERE -I$L -DLV_CONF_INCLUDE_SIMPLE"
THUMB="-mcpu=cortex-m4 -mthumb -mfloat-abi=hard -mfpu=fpv4-sp-d16 -Os -flto -ffunction-sections -fdata-sections"
jobs=$(nproc 2>/dev/null || echo 4)
# shellcheck disable=SC2016
find "$L/src" -name '*.c' | sort | xargs -P "$jobs" -I{} sh -c '
    o=$(echo "${1#$2/src/}" | tr / _)
    arm-none-eabi-gcc -c $3 $4 "$1" -o "$5/thumb/$o.o" || exit 255
    cc -c -Os $4 "$1" -o "$5/host/$o.o" || exit 255
' _ {} "$L" "$THUMB" "$INC" "$B" || die "LVGL did not compile"
LD=$REPO/fixtures/embedded/fwq.ld
link_thumb() {  # OUT SOURCES...
    local out=$1; shift
    arm-none-eabi-gcc $THUMB $INC "$@" "$B"/thumb/*.o -T "$LD" -nostartfiles \
        --specs=nano.specs --specs=nosys.specs -Wl,--gc-sections -o "$out" 2>"$out.log" \
        || { cat "$out.log" >&2; die "could not link $(basename "$out")"; }
}
link_thumb "$B/firmware.elf" "$HERE/scene.c" "$HERE/face.c" "$HERE/firmware.c"
link_thumb "$B/qemu.elf" "$HERE/scene.c" "$HERE/face.c" "$HERE/qemu.c"
cc -Os $INC "$HERE/scene.c" "$HERE/face.c" "$HERE/host.c" "$B"/host/*.o -o "$B/host.bin" -lm \
    || die "the host build did not link"

# ---- run it: on the device, and on the host -------------------------------
qemu_out=$(timeout 120 qemu-system-arm -M mps2-an386 -nographic -monitor none \
    -semihosting-config enable=on,target=native -kernel "$B/qemu.elf" </dev/null 2>&1)
qrc=$?
host_out=$("$B/host.bin" "$B/lvgl.ppm") || fail "the host build of the scene did not run"
printf '%s\n' "$qemu_out" | sed 's/^/  qemu| /'
[ "$qrc" -eq 0 ] || fail "the LVGL image exited $qrc under qemu: it faulted, its calibration was off, or the label change sent nothing"
cal=$(printf '%s\n' "$qemu_out" | sed -nE 's/^calibrate: ([0-9]+) B.*/\1/p')
{ [ -n "$cal" ] && [ "$cal" -ge 2000 ] && [ "$cal" -le 2100 ]; } \
    || fail "the stack calibration read '${cal:-nothing}' for a 2,000 B local (bound 2000..2100)"
sess_dev=$(printf '%s\n' "$qemu_out" | grep -E '^lvgl: (first frame|label change|caret toggle|still|fold)' )
sess_host=$(printf '%s\n' "$host_out" | grep -E '^lvgl: (first frame|label change|caret toggle|still|fold)')
[ "$(printf '%s\n' "$sess_dev" | grep -c .)" -eq 5 ] || fail "no five session lines from the LVGL image under qemu"
[ "$sess_dev" = "$sess_host" ] || {
    fail "the LVGL session differs between the device and the host build of the same sources:"
    diff <(printf '%s\n' "$sess_host") <(printf '%s\n' "$sess_dev") | sed 's/^/    /' >&2
}
lv_px() { printf '%s\n' "$qemu_out" | sed -nE "s/^lvgl: $1: [0-9]+ areas, ([0-9]+) px sent.*/\1/p"; }
lv_first=$(lv_px "first frame"); lv_label=$(lv_px "label change"); lv_caret=$(lv_px "caret toggle"); lv_still=$(lv_px still)
read -r lv_heap_used lv_heap_total lv_heap_hw lv_line <<<"$(printf '%s\n' "$qemu_out" \
    | sed -nE 's/^lvgl: heap ([0-9]+) B of ([0-9]+) used after the session, high water ([0-9]+) B; line buffer ([0-9]+) B$/\1 \2 \3 \4/p')"
read -r lv_st_start lv_st_first lv_st_label lv_st_caret <<<"$(printf '%s\n' "$qemu_out" \
    | sed -nE 's/^lvgl: stack: start ([0-9]+) B, first frame ([0-9]+) B, label change ([0-9]+) B, caret toggle ([0-9]+) B.*/\1 \2 \3 \4/p')"
[ "${lv_first:-0}" -eq "$PANEL" ] || fail "LVGL's first frame sent ${lv_first:-no} px, not the panel's $PANEL"
[ "${lv_still:--1}" -eq 0 ] || fail "LVGL sent ${lv_still:-no} px for a frame in which nothing changed"
{ [ "${lv_label:-0}" -gt 0 ] && [ "$lv_label" -lt "$PANEL" ]; } || fail "LVGL's label change sent ${lv_label:-no} px: the setup did not happen"
[ -n "${lv_heap_hw:-}" ] && [ -n "${lv_st_label:-}" ] || fail "no heap or stack line from the LVGL image"

# ---- fulgurite, the same quantities ---------------------------------------
# shellcheck source=../../scripts/lib/firmware.sh
source "$REPO/scripts/lib/firmware.sh"
prof=$(firmware_profile_args) || exit 1
profile_name=${FULGURITE_FIRMWARE_PROFILE:-$FIRMWARE_GATED_PROFILE}
# shellcheck disable=SC2086
fp=$(firmware_build_one firmware_partial $prof) || die "firmware_partial did not build"
# shellcheck disable=SC2086
fq=$(firmware_build_one fwq $prof) || die "fwq did not build"
fwq_out=$(timeout 120 qemu-system-arm -M mps2-an386 -nographic -monitor none \
    -semihosting-config enable=on,target=native -kernel "$fq" </dev/null 2>&1) || fail "fwq exited $? under qemu"
panel_out=$(cargo run -q -p embedded --bin embedded -- --panel "$B/fulgurite.ppm") || fail "the fixture's host build did not write its panel"
fu_px() { printf '%s\n' "$fwq_out" | sed -nE "s/^partial: $1: damage [a-z]+, .* ([0-9]+) px sent of [0-9]+, .*/\1/p"; }
fu_first=$(fu_px "first frame"); fu_label=$(fu_px "label change"); fu_caret=$(fu_px "caret toggle"); fu_still=$(fu_px still)
fu_ram=$(printf '%s\n' "$fwq_out" | sed -nE 's/^partial: RAM tree ([0-9]+) B \+ session ([0-9]+) B \+ Streaming<[0-9]+> ([0-9]+) B \+ line ([0-9]+) B = ([0-9]+) B.*/\1 \2 \3 \4 \5/p')
read -r fu_tree fu_session fu_retain fu_line fu_ram_total <<<"$fu_ram"
fu_st_label=$(printf '%s\n' "$fwq_out" | sed -nE 's/^stack: partial update, label change ([0-9]+) B.*/\1/p')
fu_st_caret=$(printf '%s\n' "$fwq_out" | sed -nE 's/^stack: partial update, caret toggle ([0-9]+) B.*/\1/p')
fu_st_cold=$(printf '%s\n' "$fwq_out" | sed -nE 's/^stack: cold frame ([0-9]+) B.*/\1/p')
# M95/T95.19 (R-i-embedded-3): the quantity LVGL's first frame is -- the
# whole panel through the partial path, rasterised into the line buffer.
# The cold frame above is a layout and a hash into a `Checksum`, with no
# rasteriser, and it stood beside LVGL's first frame until then.
fu_st_first=$(printf '%s\n' "$fwq_out" | sed -nE 's/^stack: partial update, first frame ([0-9]+) B.*/\1/p')
fu_face=$(printf '%s\n' "$panel_out" | sed -nE 's/^face: .* ([0-9]+) B in all$/\1/p')
for v in fu_first fu_label fu_caret fu_still fu_session fu_ram_total fu_st_label fu_st_caret fu_st_cold fu_st_first fu_face; do
    [ -n "${!v:-}" ] || fail "no figure for $v from fwq or the fixture's host build: a line was reworded"
done

# ---- the scene is the same scene ------------------------------------------
# Counted as STRAY INK: a pixel one panel inks (anything but the page's
# white) with no inked pixel within one pixel of it on the other, each way.
# Equal pixels would be the wrong quantity: the two place a glyph at
# different sub-pixel pens, so the title alone differs in 458 px while
# every glyph is where the other side's is. A widget, a label or a glyph
# missing from either side is strays: at the first run a blank title read
# 520, a button with no label 177, the bound label unbound 152, and the
# box at zero height 1,186 (with this side's 0 and 0 as the baseline).
scene=$(python3 -I - "$B/fulgurite.ppm" "$B/lvgl.ppm" <<'EOF'
import sys
def ppm(p):
    d = open(p, "rb").read()
    head, n = [], 0
    while len(head) < 4:
        while d[n:n + 1].isspace():
            n += 1
        m = n
        while not d[m:m + 1].isspace():
            m += 1
        head.append(d[n:m]); n = m
    assert head[0] == b"P6", p
    w, h = int(head[1]), int(head[2])
    px = d[n + 1:n + 1 + w * h * 3]
    return w, h, [px[3 * i:3 * i + 3] != b"\xff\xff\xff" for i in range(w * h)], px
fw, fh, f, fpx = ppm(sys.argv[1])
lw, lh, l, lpx = ppm(sys.argv[2])
assert (fw, fh) == (lw, lh), "the two panels differ in size"
w, h = fw, fh
def stray(p, q):
    n = 0
    for y in range(h):
        for x in range(w):
            if p[y * w + x] and not any(
                q[yy * w + xx]
                for yy in range(max(0, y - 1), min(h, y + 2))
                for xx in range(max(0, x - 1), min(w, x + 2))
            ):
                n += 1
    return n
diff = sum(1 for i in range(w * h) if fpx[3 * i:3 * i + 3] != lpx[3 * i:3 * i + 3])
print(stray(f, l), stray(l, f), diff, sum(f), sum(l))
EOF
) || fail "could not compare the two panels"
read -r stray_fu stray_lv scene_diff ink_fu ink_lv <<<"$scene"
echo "lvgl-arm: the scene: fulgurite's ink with none of LVGL's within 1 px: ${stray_fu:-?} px; LVGL's with none of fulgurite's: ${stray_lv:-?} px (bound $SCENE_BOUND each); $scene_diff px differ exactly; fulgurite inked $ink_fu px, LVGL $ink_lv"
{ [ "${ink_fu:-0}" -gt 0 ] && [ "${ink_lv:-0}" -gt 0 ]; } || fail "a panel was blank after the session: nothing to compare"
{ [ "${stray_fu:-$PANEL}" -le "$SCENE_BOUND" ] && [ "${stray_lv:-$PANEL}" -le "$SCENE_BOUND" ]; } \
    || fail "the two panels hold ${stray_fu:-?} and ${stray_lv:-?} px of ink the other lacks, over $SCENE_BOUND: they no longer draw the same scene"

# ---- sizes -----------------------------------------------------------------
sect() { arm-none-eabi-size -A "$1" | awk -v s="$2" '$1 == s { print $2; f = 1 } END { if (!f) print 0 }'; }
flash() { echo $(( $(sect "$1" .text) + $(sect "$1" .rodata) + $(sect "$1" .ARM.exidx) )); }
fu_text=$(sect "$fp" .text); fu_rodata=$(sect "$fp" .rodata); fu_flash=$(flash "$fp")
lv_text=$(sect "$B/firmware.elf" .text); lv_rodata=$(sect "$B/firmware.elf" .rodata); lv_flash=$(flash "$B/firmware.elf")
symsize() {  # ELF REGEX [TYPES] -> the summed size of every symbol whose name matches
    arm-none-eabi-nm -S "$1" | while read -r _ size type name; do
        [[ $name =~ $2 ]] && [[ $type =~ ${3:-.} ]] && echo $((16#$size))
    done | awk '{ s += $1 } END { print s + 0 }'
}
lv_face=$(symsize "$B/firmware.elf" '^(glyph_bitmap|glyph_dsc|cmaps|font_dsc|fulgurite_face)($|\.)')
lv_pool=$(symsize "$B/firmware.elf" '^work_mem_int($|\.)')
lv_linebuf=$(symsize "$B/firmware.elf" '^line($|\.)' '^[bB]$')
lv_statics=$(( $(sect "$B/firmware.elf" .bss) + $(sect "$B/firmware.elf" .data) - ${lv_pool:-0} - ${lv_linebuf:-0} ))
{ [ "${lv_face:-0}" -gt 9000 ] && [ "${lv_pool:-0}" -gt 0 ] && [ "${lv_linebuf:-0}" -eq "${lv_line:-1}" ]; } \
    || fail "could not find the face (${lv_face:-0} B), the pool (${lv_pool:-none}) or the line buffer (${lv_linebuf:-none}) in the LVGL image by name"
lv_ram=$(( ${lv_heap_hw:-0} + lv_statics + ${lv_line:-0} ))

n() { echo "$1" | sed -e ':a' -e 's/\B[0-9]\{3\}\>/,&/' -e 'ta'; }  # 12345 -> 12,345
ratio() { awk -v a="$1" -v b="$2" 'BEGIN { if (b > 0) printf "%.2f", a / b; else print "-" }'; }
row() { printf '| %s | %s | %s | %s |\n' "$1" "$(n "$2")" "$(n "$3")" "$(ratio "$3" "$2")"; }
table=$(
    echo "| | fulgurite | LVGL $VERSION | LVGL / fulgurite |"
    echo "|---|---:|---:|---:|"
    row "flash: \`.text\`" "$fu_text" "$lv_text"
    row "flash: \`.rodata\`" "$fu_rodata" "$lv_rodata"
    row "**flash: the image**" "$fu_flash" "$lv_flash"
    row "the face, in it" "$fu_face" "$lv_face"
    row "**flash less the face**" "$((fu_flash - fu_face))" "$((lv_flash - lv_face))"
    row "**RAM the session holds**" "$fu_ram_total" "$lv_ram"
    row "stack: the first frame" "$fu_st_first" "$lv_st_first"
    row "stack: the label change" "$fu_st_label" "$lv_st_label"
    row "stack: the caret shown" "$fu_st_caret" "$lv_st_caret"
    row "**px sent: the label change**" "$fu_label" "$lv_label"
    row "px sent: the caret shown" "$fu_caret" "$lv_caret"
    row "px sent: the first frame" "$fu_first" "$lv_first"
    row "px sent: nothing changed" "$fu_still" "$lv_still"
)
detail="fulgurite's RAM is the tree $(n "$fu_tree") B, the session's input and invalidation state $(n "$fu_session") B, \`Streaming<18>\` $(n "$fu_retain") B and the line buffer $(n "$fu_line") B, with no statics and no heap. LVGL's is its pool's high-water mark $(n "$lv_heap_hw") B ($(n "$lv_heap_used") B still held after the session, of a $(n "$lv_pool") B pool the configuration reserves), $(n "$lv_statics") B of other statics and the line buffer $(n "$lv_line") B. LVGL's start (\`lv_init\`, the display and the tree) uses $(n "$lv_st_start") B of stack and its first frame $(n "$lv_st_first") B; fulgurite's first frame of the same tree, the whole panel through the same partial path into its line buffer, is $(n "$fu_st_first") B (its cold frame, a layout and a hash with nothing rasterised, is $(n "$fu_st_cold") B, and is not the matched quantity). After the session fulgurite's panel holds $stray_fu px of ink with none of LVGL's within a pixel, and LVGL's $stray_lv px with none of fulgurite's (bound $SCENE_BOUND each way); $scene_diff px differ exactly, most of them glyphs placed at different sub-pixel pens, and fulgurite inked $(n "$ink_fu") px to LVGL's $(n "$ink_lv")."
echo
printf '%s\n\n%s\n' "$table" "$detail"

if [ "$status" -ne 0 ]; then
    echo "lvgl-arm: FAILED; the document is not written" >&2
    exit 1
fi
[ "$MODE" = smoke ] && { echo "lvgl-arm: smoke: every assertion held; nothing written"; exit 0; }

sha=$(git -C "$REPO" rev-parse --short=8 HEAD)
dirty=$(git -C "$REPO" status --porcelain --untracked-files=no | grep -c .)
[ "$dirty" -eq 0 ] || sha="$sha, with $dirty uncommitted files"
block=$(
    echo "<!-- embedded:begin -->"
    echo "<!-- Written by \`just compare-embedded\` (benches-competitive/lvgl/run.sh) from one"
    echo "     measurement. Do not edit between the markers: re-run the recipe. -->"
    echo
    echo "**Measured $(date +%F) at \`$sha\`**, by \`just compare-embedded\`: fulgurite's \`firmware_partial\` and \`fwq\` on the \`$profile_name\` profile, LVGL v$VERSION with arm-none-eabi-gcc $(arm-none-eabi-gcc -dumpversion) at \`-Os -flto\`, both under qemu $(qemu-system-arm --version | head -1 | sed -E 's/.*version ([0-9.]+).*/\1/') \`-M mps2-an386\`. Bytes, except the pixel rows."
    echo
    printf '%s\n\n%s\n' "$table" "$detail"
    echo "<!-- embedded:end -->"
)
python3 -I - "$DOC" "$block" <<'EOF' || die "could not write $DOC"
import sys
path, block = sys.argv[1], sys.argv[2]
text = open(path).read()
a, b = "<!-- embedded:begin -->", "<!-- embedded:end -->"
i, j = text.index(a), text.index(b) + len(b)
open(path, "w").write(text[:i] + block + text[j:])
EOF
echo "lvgl-arm: wrote §9 of docs/results-competitive.md at $sha"
