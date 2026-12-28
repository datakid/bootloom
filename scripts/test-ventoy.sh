#!/usr/bin/env bash
set -euo pipefail
cli=$(realpath "$1")
firmware=$2
boot=()
work=$(mktemp -d)
cd "$work"

tag=$(curl -sSfL -H "Authorization: Bearer $GH_TOKEN" https://api.github.com/repos/ventoy/Ventoy/releases/latest | jq -r .tag_name)
ventoy=ventoy-${tag#v}
curl -sSfLO "https://github.com/ventoy/Ventoy/releases/download/$tag/$ventoy-linux.tar.gz"
tar -xzf "$ventoy-linux.tar.gz"
echo "::notice::Ventoy $tag"

base=https://cdimage.debian.org/debian-cd/current/amd64/iso-cd
line=$(curl -sSfL "$base/SHA256SUMS" | grep ' debian-[0-9.]*-amd64-netinst.iso$')
iso=${line##* }
curl -sSfL "$base/$iso" -o "$iso"

truncate -s 4G stick.img
loop=$(losetup -fP --show stick.img)
(cd "$ventoy" && printf 'y\ny\n' | sh Ventoy2Disk.sh -i "$loop" > ../install.log 2>&1) || { echo "::error::Ventoy install: $(tail -n 5 install.log | tr '\n' '|')"; exit 1; }
partprobe "$loop" || true
sleep 3
mkdir stick
mount "${loop}p1" stick

mkdir stick/ISO
"$cli" copy "$iso" stick/ISO --sha256 "${line%% *}" > /dev/null
cat > profiles.json <<'JSON'
{"schema":2,"profiles":[{"name":"vm","target":"debian","computer_name":"lab-02","locale":"de-DE","keyboard":"de","time_zone":"Africa/Cairo"}]}
JSON
"$cli" alias stick "/ISO/$iso" "Bootloom Test Entry" > /dev/null
"$cli" attach profiles.json vm stick "/ISO/$iso" > /dev/null

jq '.control=[{"VTOY_MENU_TIMEOUT":"30"},{"VTOY_SECONDARY_BOOT_MENU":"0"}] | .auto_install[0] += {autosel:1, timeout:15}' stick/ventoy/ventoy.json > config
cp config stick/ventoy/ventoy.json
cat >> stick/ventoy/script/bootloom-vm.cfg <<'CFG'
d-i netcfg/choose_interface select auto
d-i netcfg/get_hostname string unassigned
d-i netcfg/get_domain string local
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
d-i apt-setup/cdrom/set-first boolean false
d-i partman-auto/disk string /dev/vda
d-i partman-auto/method string regular
d-i partman-auto/choose_recipe select atomic
d-i partman-partitioning/confirm_write_new_label boolean true
d-i partman/choose_partition select finish
d-i partman/confirm boolean true
d-i partman/confirm_nooverwrite boolean true
tasksel tasksel/first multiselect
d-i pkgsel/upgrade select none
d-i pkgsel/include string keyboard-configuration console-setup
popularity-contest popularity-contest/participate boolean false
d-i grub-installer/only_debian boolean true
d-i grub-installer/bootdev string /dev/vda
d-i finish-install/reboot_in_progress note
d-i debian-installer/exit/poweroff boolean true
d-i preseed/late_command string { echo "BL hostname=$(cat /target/etc/hostname)"; echo "BL zone=$(readlink /target/etc/localtime)"; grep '^LANG=' /target/etc/default/locale | sed 's/^/BL /'; grep '^XKBLAYOUT=' /target/etc/default/keyboard | sed 's/^/BL /'; echo "BL done"; } > /dev/ttyS0
CFG
umount stick
losetup -d "$loop"

qemu-img create -q -f qcow2 disk.qcow2 16G
if [ "$firmware" = uefi ]; then
  cp /usr/share/OVMF/OVMF_VARS_4M.fd vars.fd
  boot=(-drive if=pflash,format=raw,readonly=on,file=/usr/share/OVMF/OVMF_CODE_4M.fd -drive if=pflash,format=raw,file=vars.fd)
fi
qemu-system-x86_64 -enable-kvm -cpu host -m 4096 -smp 2 -display none -no-reboot "${boot[@]}" \
  -drive file=stick.img,format=raw,if=none,id=stick -device qemu-xhci -device usb-storage,drive=stick,bootindex=0 \
  -drive file=disk.qcow2,if=virtio -nic user,model=virtio-net-pci \
  -monitor unix:monitor.sock,server,nowait -serial file:serial.log &
vm=$!
monitor() { echo "$1" | socat -t3 - unix-connect:monitor.sock > /dev/null || true; }
shot() {
  monitor "screendump $work/screen.ppm"
  sleep 3
  convert screen.ppm -resize 640x480 -colorspace gray -strip -quality 30 small.jpg || return 0
  base64 -w 3900 small.jpg | head -n 8 | awk -v t="$1" '{print "::warning::PNG " t " " NR " " $0}'
}
sleep 20
shot menu
sleep 70
monitor "sendkey ret"
for _ in $(seq 150); do
  kill -0 "$vm" 2>/dev/null || break
  sleep 10
done
if kill -0 "$vm" 2>/dev/null; then
  kill "$vm"
fi
wait "$vm" || true

tr -d '\r' < serial.log | grep -ao 'BL .*' | tr -d '"' > found || true
failed=0
for want in 'BL hostname=lab-02' 'BL zone=.*Africa/Cairo' 'BL LANG=de_DE.UTF-8' 'BL XKBLAYOUT=de' 'BL done'; do
  if found_line=$(grep -m1 -x "$want" found); then
    echo "::notice::$found_line"
  else
    echo "::error::missing $want"
    failed=1
  fi
done
exit $failed
