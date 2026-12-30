#!/usr/bin/env bash
set -euo pipefail
cli=$1
work=$(mktemp -d)
head -c 2147483648 /dev/zero > "$work/two-gib.iso"
mkdir "$work/out"
clock() { date +%s%N; }
for action in inspect copy; do
  start=$(clock)
  if [ "$action" = inspect ]; then
    "$cli" inspect "$work/two-gib.iso" > /dev/null
  else
    "$cli" copy "$work/two-gib.iso" "$work/out" > /dev/null
  fi
  ms=$(( ($(clock) - start) / 1000000 ))
  echo "::notice::$RUNNER_OS $action of 2 GiB took $ms ms"
done
if [ "$RUNNER_OS" = Linux ]; then
  /usr/bin/time -f '%M' -o "$work/peak" "$cli" inspect "$work/two-gib.iso" > /dev/null
  echo "::notice::Linux inspect peak memory $(cat "$work/peak") KiB"
fi
if [ "$RUNNER_OS" = Windows ]; then
  source=$(cygpath -w "$work/two-gib.iso") target=$(cygpath -w "$work/plain.bin")
  start=$(clock)
  SOURCE="$source" TARGET="$target" powershell -NoProfile -Command '$a=[IO.File]::OpenRead($env:SOURCE); $b=[IO.File]::Create($env:TARGET); $a.CopyTo($b, 1048576); $b.Flush($true); $b.Close(); $a.Close()'
  echo "::notice::Windows plain copy with flush took $(( ($(clock) - start) / 1000000 )) ms"
fi
rm -rf "$work"
