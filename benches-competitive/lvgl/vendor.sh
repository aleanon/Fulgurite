#!/usr/bin/env bash
# Re-make the vendored LVGL subset from the pinned upstream release --
# M92/T92.49, owner decision D5 (docs/plan-goal-fixes-d06e7bec.md §4: the
# comparison harness is in the repository, LVGL is its embedded arm).
#
# Run by hand, never by a recipe: it is the only step that touches the
# network, and `just compare-embedded` builds from the committed subset
# alone, so a clean checkout with no network runs the arm.
#
#   ./vendor.sh                  fetch the release and rebuild the subset
#   ./vendor.sh TARBALL          the same from a tarball already on disk
#
# PINNED: LVGL v9.6.0 (2026-09-16), the GitHub tag archive below, whose
# SHA-256 is checked before anything is read from it.
#
# WHAT IS VENDORED, AND WHY A SUBSET. The release is 111 MB compressed;
# its `src/` alone is 27 MB, most of it fonts, image and video libraries,
# and draw back ends for other GPUs. `sources.sha256` lists the 99 `.c`
# files that compile to anything under this arm's lv_conf.h for the
# target, every header those and the arm's own files include (found by
# the compiler's dependency output, not by reading), LVGL's two top-level
# headers and its licence: 409 files, 4.2 MB. They are committed as one
# xz-compressed tarball, `lvgl-9.6.0-subset.tar.xz` (about 470 KB), and
# `sources.sha256` holds each file's SHA-256 as the upstream archive has
# it, so `run.sh` proves after unpacking that every file is upstream's,
# byte for byte, and that there is no other. A configuration that needs a
# file not listed fails to compile, and the answer is to add it here.
#
# LICENCE, checked 2026-11-20 before vendoring: LVGL is MIT ("Copyright
# (c) 2025 LVGL Kft", LICENCE.txt in the release), which permits copying
# and redistribution with the notice kept. The notice is in the subset
# (LICENCE.txt) and beside it (LICENCE.lvgl). The fonts the release ships
# are not vendored: the arm draws in fulgurite's own baked face (face.c).
set -euo pipefail
export LC_ALL=C

VERSION=9.6.0
URL=https://github.com/lvgl/lvgl/archive/refs/tags/v$VERSION.tar.gz
SHA256=b20ee3acc1bba13c62d854f9ebd62e4c51e0b443b1e0225892e86442defa84df

HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

if [ $# -ge 1 ]; then
    cp "$1" "$tmp/lvgl.tar.gz"
else
    curl -sSfL -o "$tmp/lvgl.tar.gz" "$URL"
fi
echo "$SHA256  $tmp/lvgl.tar.gz" | sha256sum -c --quiet || { echo "vendor: the archive is not LVGL v$VERSION as pinned" >&2; exit 1; }
mkdir "$tmp/x"
tar -xzf "$tmp/lvgl.tar.gz" -C "$tmp/x"
src=$tmp/x/lvgl-$VERSION
cut -c67- "$HERE/sources.sha256" > "$tmp/list"
(cd "$src" && sha256sum -c --quiet "$HERE/sources.sha256") || { echo "vendor: a listed file differs from upstream's" >&2; exit 1; }
tar --sort=name --mtime=@0 --owner=0 --group=0 --numeric-owner -C "$src" -cf - -T "$tmp/list" | xz -9e > "$HERE/lvgl-$VERSION-subset.tar.xz"
cp "$src/LICENCE.txt" "$HERE/LICENCE.lvgl"
echo "vendor: $(wc -l < "$tmp/list") files from LVGL v$VERSION into lvgl-$VERSION-subset.tar.xz ($(stat -c %s "$HERE/lvgl-$VERSION-subset.tar.xz") B)"
