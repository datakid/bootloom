#!/usr/bin/env bash
set -uo pipefail
cli=$(realpath "$1")
work=$(mktemp -d)
drive="$work/drive"
mkdir "$drive"
mount -t tmpfs -o size=256k tmpfs "$drive"
trap 'umount "$drive"; rm -rf "$work"' EXIT
failed=0
check() {
  if eval "$2"; then echo "PASS  $1"; else echo "::error::FAIL  $1"; failed=1; fi
}

head -c 1048576 /dev/urandom > "$work/big.iso"
"$cli" copy "$work/big.iso" "$drive" >/dev/null 2>&1
code=$?
check 'copy to a full drive fails' '[ $code -eq 1 ]'
check 'copy leaves nothing behind' '[ -z "$(ls -A "$drive")" ]'

mkdir -p "$drive/ventoy"
printf x > "$drive/a.iso"
printf '{"keep":1}' > "$drive/ventoy/ventoy.json"
printf '{"schema":2,"profiles":[{"name":"p","time_zone":"UTC"}]}' > "$work/p.json"
dd if=/dev/zero of="$drive/filler" bs=1k 2>/dev/null

"$cli" alias "$drive" /a.iso Name >/dev/null 2>&1
code=$?
check 'rename on a full drive fails' '[ $code -eq 1 ]'
check 'config is unchanged' '[ "$(cat "$drive/ventoy/ventoy.json")" = "{\"keep\":1}" ]'
check 'no partial config or backup' '[ "$(ls -A "$drive/ventoy")" = ventoy.json ]'

"$cli" attach "$work/p.json" p "$drive" /a.iso >/dev/null 2>&1
code=$?
check 'attach on a full drive fails' '[ $code -eq 1 ]'
check 'no truncated answer file' '[ -z "$(find "$drive/ventoy" -type f ! -name ventoy.json)" ]'

rm "$drive/filler"
printf half > "$drive/ventoy/ventoy.json.bootloom-part"
check 'rename works after an interrupted write' '"$cli" alias "$drive" /a.iso Name >/dev/null'
cp "$drive/a.iso" "$work/b.iso"
printf half > "$drive/b.iso.bootloom-part"
message=$("$cli" copy "$work/b.iso" "$drive" 2>&1 >/dev/null)
check 'leftover partial copy is explained' 'grep -q "b.iso.bootloom-part" <<<"$message"'
exit $failed
