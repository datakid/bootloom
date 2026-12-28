#!/usr/bin/env bash
set -euo pipefail
cli=$(realpath "$1")
mode=$2
work=$(mktemp -d -p /mnt)
cd "$work"

tag=$(curl -sSfL -H "Authorization: Bearer $GH_TOKEN" https://api.github.com/repos/ventoy/Ventoy/releases/latest | jq -r .tag_name)
ventoy=ventoy-${tag#v}
curl -sSfL "https://github.com/ventoy/Ventoy/releases/download/$tag/$ventoy-linux.tar.gz" | tar -xz
url=$(curl -sSfL -o windows.iso -w '%{url_effective}' 'https://go.microsoft.com/fwlink/?linkid=2270353')
echo "::notice::image ${url##*/} ($(stat -c %s windows.iso) bytes)"

truncate -s 12G stick.img
loop=$(losetup -fP --show stick.img)
(cd "$ventoy" && printf 'y\ny\n' | sh Ventoy2Disk.sh -i "$loop" > ../install.log 2>&1)
partprobe "$loop" || true
sleep 3
mkdir stick
mount "${loop}p1" stick
mkdir stick/ISO
"$cli" copy windows.iso stick/ISO > /dev/null
rm windows.iso
cat > profiles.json <<'JSON'
{"schema":2,"profiles":[{"name":"vm","computer_name":"LAB-02","ui_language":"en-US","locale":"de-DE","keyboard":"0407:00000407","time_zone":"Egypt Standard Time"}]}
JSON
"$cli" alias stick /ISO/windows.iso "Bootloom Windows Test" > /dev/null
"$cli" attach profiles.json vm stick /ISO/windows.iso > /dev/null
jq '.control=[{"VTOY_MENU_TIMEOUT":"5"},{"VTOY_SECONDARY_BOOT_MENU":"0"}] | .auto_install[0] += {autosel:1, timeout:5}' stick/ventoy/ventoy.json > config
cp config stick/ventoy/ventoy.json

if [ "$mode" = full ]; then
  python3 - stick/ventoy/script/bootloom-vm.xml <<'PY'
import sys

path = sys.argv[1]
xml = open(path).read()
head = 'processorArchitecture="amd64" publicKeyToken="31bf3856ad364e35" language="neutral" versionScope="nonSxS"'

def part(order, kind, size):
    length = f"<Size>{size}</Size>" if size else "<Extend>true</Extend>"
    return f'<CreatePartition wcm:action="add"><Order>{order}</Order><Type>{kind}</Type>{length}</CreatePartition>'

def format_(order, number, fs):
    return f'<ModifyPartition wcm:action="add"><Order>{order}</Order><PartitionID>{number}</PartitionID><Format>{fs}</Format></ModifyPartition>'

setup = f'''<component name="Microsoft-Windows-Setup" {head}>
<DiskConfiguration><Disk wcm:action="add"><DiskID>0</DiskID><WillWipeDisk>true</WillWipeDisk>
<CreatePartitions>{part(1, "EFI", 200)}{part(2, "MSR", 16)}{part(3, "Primary", 0)}</CreatePartitions>
<ModifyPartitions>{format_(1, 1, "FAT32")}{format_(2, 3, "NTFS")}</ModifyPartitions></Disk></DiskConfiguration>
<ImageInstall><OSImage><InstallFrom><MetaData wcm:action="add"><Key>/IMAGE/INDEX</Key><Value>1</Value></MetaData></InstallFrom>
<InstallTo><DiskID>0</DiskID><PartitionID>3</PartitionID></InstallTo></OSImage></ImageInstall>
<UserData><AcceptEula>true</AcceptEula></UserData>
</component>
'''
report = ("powershell -NoProfile -Command \"$p=New-Object IO.Ports.SerialPort 'COM1',115200;$p.Open();"
          "$p.WriteLine('BL name='+$env:COMPUTERNAME);$p.WriteLine('BL zone='+(tzutil /g));"
          "$p.WriteLine('BL culture='+(Get-Culture).Name);"
          "$p.WriteLine('BL keyboard='+((Get-WinUserLanguageList).InputMethodTips -join ','));"
          "$p.WriteLine('BL done');$p.Close();shutdown /s /t 5\"")
account = "<Password><Value>Throwaway-vm-1</Value><PlainText>true</PlainText></Password>"
shell = f'''<component name="Microsoft-Windows-Shell-Setup" {head}>
<OOBE><HideEULAPage>true</HideEULAPage><HideOnlineAccountScreens>true</HideOnlineAccountScreens><HideWirelessSetupInOOBE>true</HideWirelessSetupInOOBE><ProtectYourPC>3</ProtectYourPC></OOBE>
<UserAccounts><LocalAccounts><LocalAccount wcm:action="add">{account}<Name>tester</Name><Group>Administrators</Group></LocalAccount></LocalAccounts></UserAccounts>
<AutoLogon>{account}<Enabled>true</Enabled><Username>tester</Username><LogonCount>1</LogonCount></AutoLogon>
<FirstLogonCommands><SynchronousCommand wcm:action="add"><Order>1</Order><CommandLine>{report}</CommandLine></SynchronousCommand></FirstLogonCommands>
</component>
'''

def add(xml, stage, block):
    start = xml.index(f'<settings pass="{stage}">')
    end = xml.index("  </settings>", start)
    return xml[:end] + block + xml[end:]

xml = xml.replace('urn:schemas-microsoft-com:unattend"', 'urn:schemas-microsoft-com:unattend" xmlns:wcm="http://schemas.microsoft.com/WMIConfig/2002/State"')
xml = add(add(xml, "windowsPE", setup), "oobeSystem", shell)
open(path, "w").write(xml)
PY
fi
umount stick
losetup -d "$loop"

if [ "$mode" = safety ]; then
  format=raw
  truncate -s 40G disk.img
  sgdisk -n 1:0:+2G -t 1:0700 disk.img > /dev/null
  dd if=/dev/urandom of=disk.img bs=1M seek=1 count=256 conv=notrunc status=none
  before=$(sha256sum disk.img)
else
  format=qcow2
  qemu-img create -q -f qcow2 disk.img 50G
fi
cp /usr/share/OVMF/OVMF_VARS_4M.fd vars.fd
qemu-system-x86_64 -enable-kvm -machine q35 -cpu host -m 6144 -smp 4 -display none -nic none \
  -drive if=pflash,format=raw,readonly=on,file=/usr/share/OVMF/OVMF_CODE_4M.fd -drive if=pflash,format=raw,file=vars.fd \
  -drive file=disk.img,format=$format,if=none,id=target -device ide-hd,drive=target,bus=ide.0,bootindex=0 \
  -drive file=stick.img,format=raw,if=none,id=stick -device qemu-xhci -device usb-storage,drive=stick,bootindex=1 \
  -monitor unix:monitor.sock,server,nowait -serial file:serial.log &
vm=$!
rounds=360
[ "$mode" = safety ] && rounds=60
for _ in $(seq $rounds); do
  kill -0 "$vm" 2>/dev/null || break
  grep -aq 'BL done' serial.log && break
  sleep 10
done
running=no
kill -0 "$vm" 2>/dev/null && running=yes
if [ "$running" = yes ]; then
  echo "screendump $work/screen.ppm" | socat -t3 - unix-connect:monitor.sock > /dev/null || true
  sleep 3
  convert screen.ppm -resize 480x360 -colorspace gray -strip -quality 25 small.jpg || true
  base64 -w 3900 small.jpg | head -n 9 | awk '{print "::warning::PNG " NR " " $0}'
  kill "$vm"
fi
wait "$vm" || true

if [ "$mode" = safety ]; then
  if [ "$running" = yes ] && [ "$(sha256sum disk.img)" = "$before" ]; then
    echo "::notice::Setup still waiting and the existing disk is unchanged"
    exit 0
  fi
  echo "::error::running=$running, the existing disk changed or Setup exited"
  exit 1
fi

tr -d '\r' < serial.log | grep -ao 'BL .*' > found || true
failed=0
for want in 'BL name=LAB-02' 'BL zone=Egypt Standard Time' 'BL culture=de-DE' 'BL keyboard=.*0407:00000407.*' 'BL done'; do
  if line=$(grep -m1 -x "$want" found); then
    echo "::notice::$line"
  else
    echo "::error::missing $want"
    failed=1
  fi
done
[ "$failed" = 0 ] || echo "::warning::found: $(tr '\n' '|' < found)"
exit $failed
