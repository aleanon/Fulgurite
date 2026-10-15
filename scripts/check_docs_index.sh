#!/usr/bin/env bash
# M91/T91.56 (R-docs-5): docs/README.md indexes every docs/*.md, and
# every document it links exists.
#
# The index said it covered "every document"; by 2026-10-14 it listed 57
# of 130 and called four finished milestones open, because nothing
# compared it with the directory. This does, both ways: a document with
# no row is named, and so is a row whose file is gone.
#
# A row is a markdown link whose target is the bare file name,
# `](name.md)`, which is how every row of the index is written.
set -euo pipefail
cd "$(cd "$(dirname "$0")/.." && pwd)"

index=docs/README.md
[ -f "$index" ] || { echo "docs-index: $index is missing" >&2; exit 1; }

linked=$(grep -oE '\]\([A-Za-z0-9._-]+\.md\)' "$index" | sed -E 's/^\]\((.*)\)$/\1/' | sort -u)

n=0; bad=0
for f in docs/*.md; do
    b=${f#docs/}
    [ "$b" = README.md ] && continue
    n=$((n + 1))
    if ! grep -qxF -- "$b" <<<"$linked"; then
        echo "docs-index: docs/$b is not indexed in $index"
        bad=$((bad + 1))
    fi
done
gone=0
while IFS= read -r b; do
    [ -n "$b" ] || continue
    if [ ! -f "docs/$b" ]; then
        echo "docs-index: $index links $b, which does not exist"
        gone=$((gone + 1))
    fi
done <<<"$linked"

echo "docs-index: $n documents in docs/, $(grep -c . <<<"$linked") linked from $index; $bad unindexed, $gone dangling"
# Positive control: a glob or a link parse that found nothing passes the
# loops above.
if [ "$n" -lt 100 ]; then
    echo "docs-index: found $n documents in docs/, expected at least 100 -- the glob is blind" >&2
    exit 1
fi
if [ "$bad" -ne 0 ] || [ "$gone" -ne 0 ]; then
    echo "docs-index: add a row for each unindexed document (and drop each dangling one) in $index" >&2
    exit 1
fi
