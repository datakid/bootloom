# Your Windows tests

Use your own PC and one USB stick you can erase (16 GB or more). About 45 minutes. Note the result of each step: `ok`, or what you saw.

## A. The app (no stick)

1. From the Releases page download `bootloom-windows-x64-setup.exe`. Run it. If Windows says it protected your PC, choose **More info**, then **Run anyway**.
2. Start **Bootloom** from the Start menu.
3. **Devices**: the disk holding Windows must say **System**. Note anything missing or wrong.
4. Note your scaling (Windows **Settings > System > Display > Scale**) and whether text is sharp and nothing is cut off.

## B. The stick (erases it)

5. Unplug other USB drives.
6. Download Ventoy for Windows from https://www.ventoy.net, run `Ventoy2Disk.exe`, check the device name and size twice, press **Install**.
7. In Bootloom open **Image library**, press **Add image**, pick a Windows ISO, then **Copy to drive…** and pick the Ventoy drive. Wait for **Copied and verified** in **Activity**.
8. **Profiles**: **New profile**, set **Computer name** `TEST-PC` and **Time zone** (your Windows name from `tzutil /g`), press **Save**.
9. **Drive**: **Open drive…**, pick the Ventoy drive, type the menu name `My Windows`, **Save name**, choose your profile, **Attach**.
10. Eject, restart the PC and boot from the stick. The menu must show `My Windows`. Power off there. Do not install on your PC.

## Speed (do this first)

With the Ventoy stick plugged in as, say, `E:`, unzip `bootloom-windows-x64.zip` and run in that folder:

```powershell
powershell -ExecutionPolicy Bypass -File .\speed-test.ps1 -Folder E:\
```

It copies a 1 GB test file three ways, three times each (Windows, Bootloom, Bootloom with verify), removes it, and writes `speed-report.txt`. Send that file.

## C. Pulling the stick (the important one)

11. Back in Windows, delete the ISO from the stick. Start **Copy to drive…** again and pull the stick out halfway.
12. Bootloom must show an error and keep running.
13. Plug the stick in. A `.bootloom-part` file may be there. Try the copy again: the message must name that file. Delete it and copy once more. It must succeed.

## Send back

The number of each step that was not `ok`, a screenshot of it, your Windows edition and version (`winver`), and the Ventoy version.
