# Testing on Windows

Unzip `bootloom-windows-x64.zip`. Send back `test-report.txt`, plus a screenshot or note for anything that fails.

## 1. Automatic checks (no USB drive, about a minute)

Open PowerShell in the unzipped folder:

```powershell
powershell -ExecutionPolicy Bypass -File .\test-windows.ps1
```

It works only in a temporary folder and writes `test-report.txt`.

## 2. The app

Run `bootloom-windows-x64-setup.exe` from the release page, then start Bootloom from the Start menu. Windows may warn because it is unsigned.

- [ ] The installer, Start menu entry and window show the Bootloom icon.
- [ ] Uninstalling from Windows Settings removes the app.
- [ ] It opens with no console window behind it.
- [ ] **Devices** shows your disks, and the Windows disk is marked System.
- [ ] No console window flashes when you press **Refresh**.
- [ ] **Image library**: **Add image** opens the picker; dragging an ISO in also works.
- [ ] Cancel stops a large ISO part way.
- [ ] **Settings**: turn on **Remember images**, restart, and the image is still listed.
- [ ] **Profiles**: create, edit, save, rename and delete a profile.
- [ ] **Profiles**: with unsaved changes, closing the window is blocked with a message.
- [ ] Text is sharp at your display scaling (note the percentage).

## 3. A real Ventoy drive (use a drive you can erase)

Ventoy erases the drive when you install it. Check the drive letter twice.

- [ ] Copy a Windows ISO to the drive with **Copy to drive…**.
- [ ] **Drive**: open it, set a menu name, attach a profile, then **Detach** and attach again.
- [ ] Safely eject, boot, and check that the menu name appears.

## 4. Windows Setup in a virtual machine

CI covers this for Windows 11 IoT Enterprise LTSC 2024. Run it if you use another edition, such as Home or Pro.

Use an empty virtual disk and no other disks.

- [ ] Choose the Bootloom template in Ventoy's menu.
- [ ] Setup still asks which disk to use. **Stop and report if it does not.**
- [ ] Language and keyboard match the profile.
- [ ] After installing, `hostname` and `tzutil /g` match the profile.

Record the Windows version, ISO name, Ventoy version and virtual machine used.
