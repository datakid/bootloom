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
rm -rf "$work"
