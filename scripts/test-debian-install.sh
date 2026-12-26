#!/usr/bin/env bash
set -euo pipefail
cli=$(realpath "$1")
work=$(mktemp -d)
cd "$work"
base=https://deb.debian.org/debian/dists/trixie/main/installer-amd64/current/images
netboot=netboot/debian-installer/amd64
curl -sSfLO "$base/$netboot/linux"
curl -sSfLO "$base/$netboot/initrd.gz"
curl -sSfL "$base/SHA256SUMS" -o sums
for f in linux initrd.gz; do
  grep " ./$netboot/$f\$" sums | awk -v f="$f" '{print $1 "  " f}' | sha256sum -c -
done

cat > profiles.json <<'JSON'
{"schema":2,"profiles":[{"name":"vm","target":"debian","computer_name":"lab-02","locale":"de-DE","keyboard":"de","time_zone":"Africa/Cairo"}]}
JSON
"$cli" answer profiles.json vm | jq -r .data > preseed.cfg

cat >> preseed.cfg <<'CFG'
d-i netcfg/choose_interface select auto
d-i mirror/country string manual
d-i mirror/http/hostname string deb.debian.org
d-i mirror/http/directory string /debian
d-i mirror/http/proxy string
d-i passwd/root-login boolean false
d-i passwd/user-fullname string Test
d-i passwd/username string tester
d-i passwd/user-password password throwaway-vm-only
d-i passwd/user-password-again password throwaway-vm-only
d-i clock-setup/utc boolean true
d-i partman-auto/disk string /dev/vda
d-i partman-auto/method string regular
d-i partman-auto/choose_recipe select atomic
d-i partman-partitioning/confirm_write_new_label boolean true
d-i partman/choose_partition select finish
d-i partman/confirm boolean true
d-i partman/confirm_nooverwrite boolean true
tasksel tasksel/first multiselect
d-i pkgsel/upgrade select none
popularity-contest popularity-contest/participate boolean false
d-i grub-installer/only_debian boolean true
d-i grub-installer/bootdev string /dev/vda
d-i finish-install/reboot_in_progress note
d-i debian-installer/exit/poweroff boolean true
d-i preseed/late_command string { echo "BL hostname=$(cat /target/etc/hostname)"; echo "BL zone=$(readlink /target/etc/localtime)"; grep '^LANG=' /target/etc/default/locale | sed 's/^/BL /'; grep '^XKBLAYOUT=' /target/etc/default/keyboard | sed 's/^/BL /'; echo "BL done"; } > /dev/ttyS0
CFG

echo preseed.cfg | cpio -o -H newc --quiet | gzip >> initrd.gz
qemu-img create -q -f qcow2 disk.qcow2 8G
status=0
timeout 900 qemu-system-x86_64 -enable-kvm -m 2048 -smp 2 -display none -no-reboot \
  -drive file=disk.qcow2,if=virtio -nic user,model=virtio-net-pci \
  -kernel linux -initrd initrd.gz -append "auto=true priority=critical console=ttyS0" \
  -serial file:serial.log || status=$?

tr -d '\r' < serial.log | grep -ao 'BL .*' | tr -d '"' > found || true
failed=0
for want in 'BL hostname=lab-02' 'BL zone=.*Africa/Cairo' 'BL LANG=de_DE.UTF-8' 'BL XKBLAYOUT=de' 'BL done'; do
  if line=$(grep -m1 -x "$want" found); then
    echo "::notice::$line"
  else
    echo "::error::missing $want (qemu status $status)"
    failed=1
  fi
done
if [ "$failed" = 1 ]; then
  python3 - <<'PY'
import pyte
screen = pyte.Screen(100, 40)
pyte.ByteStream(screen).feed(open("serial.log", "rb").read())
text = "|".join(line.strip() for line in screen.display if line.strip(" qxlkmjtu"))
print("::error::screen: " + text[:1400])
PY
fi
exit $failed
