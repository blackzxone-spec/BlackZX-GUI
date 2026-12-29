#!/bin/bash
set -euo pipefail
out=${1:-NineWall-Rust.sh}
{
cat installer
echo "base64 -d <<'PAYLOAD' | tar -xJf - -C \"\$tmp\""
tar -cJf - icon.svg -C target/release ninewall ninewall-watch | base64
echo PAYLOAD
cat <<'INSTALL'
for f in ninewall ninewall-watch icon.svg; do
 mv -f "$tmp/$f" "$dir/$f"
done
chmod 755 "$dir/ninewall" "$dir/ninewall-watch"
rmdir "$tmp"
trap - EXIT
INSTALL
cat entries
} > "$out"
chmod +x "$out"
bash -n "$out"
