#!/usr/bin/env bash
set -euo pipefail
cli=$(realpath "$1")
distro=$2
mode=$3
work=$(mktemp -d)
cd "$work"
cat > profiles.json <<JSON
{"schema":2,"profiles":[{"name":"vm","target":"$distro","locale":"de-DE","keyboard":"de","time_zone":"Africa/Cairo"}]}
JSON
"$cli" answer profiles.json vm | jq -r .data > answer
extra=()
case $distro in
debian)
  base=https://deb.debian.org/debian/dists/trixie/main/installer-amd64/current/images/netboot/debian-installer/amd64
  curl -sSfL "$base/linux" -o kernel
  curl -sSfL "$base/initrd.gz" -o initrd
  cp answer preseed.cfg
  echo preseed.cfg | cpio -o -H newc --quiet | gzip >> initrd
  args="auto=true priority=critical consoleblank=0"
  ;;
fedora)
  base=https://dl.fedoraproject.org/pub/fedora/linux/releases/45/Everything/x86_64/os
  curl -sSfL "$base/images/pxeboot/vmlinuz" -o kernel
  curl -sSfL "$base/images/pxeboot/initrd.img" -o initrd
  cp answer ks.cfg
  if [ "$mode" = full ]; then
    cat >> ks.cfg <<CFG
url --url=$base
rootpw --plaintext throwaway-vm-only
zerombr
clearpart --all --initlabel
autopart
poweroff
%packages
@core
%end
%post
{ echo "BL \$(grep ^LANG= /etc/locale.conf)"; grep -E '^(KEYMAP|XKBLAYOUT)=' /etc/vconsole.conf | sed 's/^/BL /'; echo "BL zone=\$(readlink /etc/localtime)"; echo "BL done"; } > /dev/ttyS0
%end
CFG
  fi
  echo ks.cfg | cpio -o -H newc --quiet | gzip >> initrd
  args="inst.ks=file:/ks.cfg inst.repo=$base consoleblank=0"
  ;;
ubuntu)
  base=https://releases.ubuntu.com/26.04
  line=$(curl -sSfL "$base/SHA256SUMS" | grep 'live-server-amd64.iso$' | tail -n 1)
  iso=${line##*[ *]}
  curl -sSfL "$base/$iso" -o "$iso"
  echo "$line" | sha256sum -c --quiet -
  bsdtar -xf "$iso" casper/vmlinuz casper/initrd
  mv casper/vmlinuz kernel
  mv casper/initrd initrd
  cp answer user-data
  if [ "$mode" = full ]; then
    sed -i '/interactive-sections:/,+1d' user-data
    cat >> user-data <<CFG
  identity:
    hostname: vm
    username: tester
    password: "$(openssl passwd -6 throwaway-vm-only)"
  storage:
    layout:
      name: direct
  shutdown: poweroff
  user-data:
    runcmd:
      - |
        { grep -hs '^LANG=' /etc/locale.conf /etc/default/locale | head -n 1 | sed 's/^/BL /'; sed -n 's/^XKBLAYOUT=/BL XKBLAYOUT=/p' /etc/default/keyboard; echo "BL zone=\$(readlink /etc/localtime)"; echo "BL done"; } > /dev/ttyS0
        poweroff
CFG
  fi
  : > meta-data
  cloud-localds seed.img user-data meta-data
  extra=(-cdrom "$iso" -drive file=seed.img,format=raw,if=virtio)
  args="autoinstall consoleblank=0"
  ;;
esac

qemu-img create -q -f qcow2 disk.qcow2 16G
qemu-system-x86_64 -enable-kvm -cpu host -m 4096 -smp 2 -display none -no-reboot \
  -drive file=disk.qcow2,if=virtio "${extra[@]}" -nic user,model=virtio-net-pci \
  -kernel kernel -initrd initrd -append "$args" \
  -monitor unix:monitor.sock,server,nowait -serial file:serial.log &
vm=$!
rounds=180
[ "$mode" = safety ] && rounds=48
for _ in $(seq $rounds); do
  kill -0 "$vm" 2>/dev/null || break
  sleep 10
done
running=no
if kill -0 "$vm" 2>/dev/null; then
  running=yes
  echo "screendump $work/screen.ppm" | socat -t3 - unix-connect:monitor.sock > /dev/null || true
  sleep 3
  convert screen.ppm -resize 640x480 -colorspace gray -threshold 45% -type bilevel -strip PNG8:small.png || true
  base64 -w 3900 small.png | head -n 8 | awk '{print "::warning::PNG " NR " " $0}'
  kill "$vm"
fi
wait "$vm" || true

if [ "$distro" = ubuntu ] && [ "$mode" = full ]; then
  : > serial.log
  timeout 600 qemu-system-x86_64 -enable-kvm -cpu host -m 4096 -smp 2 -display none -no-reboot \
    -drive file=disk.qcow2,if=virtio -nic user,model=virtio-net-pci -serial file:serial.log || running=yes
fi

if [ "$mode" = safety ]; then
  qemu-img convert -O raw disk.qcow2 disk.raw
  used=$(head -c 2097152 disk.raw | tr -d '\0' | wc -c)
  if [ "$running" = yes ] && [ "$used" = 0 ]; then
    echo "::notice::installer still waiting and disk blank"
  else
    echo "::error::running=$running bytes written at disk start=$used"
    exit 1
  fi
  exit 0
fi

tr -d '\r' < serial.log | grep -ao 'BL .*' | tr -d '"' > found || true
failed=0
for want in 'BL LANG=de_DE.UTF-8' 'BL (KEYMAP|XKBLAYOUT)=de.*' 'BL zone=.*Africa/Cairo' 'BL done'; do
  if line=$(grep -m1 -xE "$want" found); then
    echo "::notice::$line"
  else
    echo "::error::missing $want (timed out: $running)"
    failed=1
  fi
done
[ "$failed" = 0 ] || echo "::warning::found: $(tr '\n' '|' < found)"
exit $failed
