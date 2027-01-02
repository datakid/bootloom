# Bootloom

**One drive. Every setup.**

A native Rust desktop app and CLI to check boot images and put them on a multiboot drive without risking the drive. Alpha.

## Use it

1. Set up a USB drive once with [Ventoy](https://www.ventoy.net) (a separate tool; this erases the drive).
2. In Bootloom, open **Image library** and add an ISO, ideally with the publisher's SHA-256.
3. Press **Copy to drive…** and pick the Ventoy volume.
4. Boot from the drive and choose the image in Ventoy's menu.

Downloads for Windows x64 and Linux x64 are on the Releases page. The Linux build needs glibc 2.39 or newer (Ubuntu 24.04 or later). On Windows use `bootloom-windows-x64-setup.exe` (installs for your user only, adds a Start menu entry) or the zip, which needs no install. Uninstalling keeps your saved library and profiles. Both are unsigned, so Windows may warn.

## What it does

- Lists disks and partitions with sizes, transport and mount points, and marks system disks.
- Optionally remembers images between sessions (**Settings**): groups copies of the same file by digest, marks paths that are missing or changed in size, re-verifies on demand and forgets entries without touching your files. A moved file is relinked by adding it again. The database is `library.db` (SQLite) in the Bootloom data folder.
- **Drive** page: lists the images on a Ventoy drive (ISO, WIM, IMG, VHD, VHDX, EFI), shows the `ventoy.json` sections and warns about entries pointing to missing files. Sets or clears menu names (`menu_alias`), keeping every other setting and saving the previous file as `ventoy.json.bak-N`. A broken config is left untouched. The file is re-formatted on save.
- Streams SHA-256 with progress and cancel, compares a reference, flags duplicates.
- Reports ISO 9660 label and UDF, El Torito, GPT and MBR hints.
- Copies an inspected image to a folder: reserves the space (Windows), writes a `.bootloom-part` file while hashing, syncs, reads it back and compares the digest, then renames. The read-back can be turned off (**Verify after copy**, or `--no-verify`), which roughly halves the work; the copy is then unchecked. Speed and time left are shown. It does not overwrite a file of the same name, and removes the partial file on failure or cancel.
- Parses primary MBR tables in flat disk images (CLI).

## Setup profiles (experimental)

`target` picks the installer: `windows` (default), `debian` (preseed), `ubuntu` (autoinstall) or `fedora` (kickstart). Linux profiles use `en-US` style locales, keyboard layout codes such as `us` and IANA time zones; Ubuntu cannot set a computer name, and every Ubuntu screen stays interactive. A profile can only extend one for the same system. Linux files set no disk or account. CI installs each system in a virtual machine with a `de-DE`, `de` keyboard, `Africa/Cairo` profile and checks the installed result:

| System | Installer used | Checked on the installed system |
|---|---|---|
| Debian 13 | network installer | language, keyboard, time zone, computer name |
| Ubuntu 26.04 | live server ISO | language, keyboard, time zone (after first boot) |
| Fedora 45 | network installer | language, keyboard, time zone |

For these installs the test adds account and disk answers of its own. For Ubuntu it also removes `interactive-sections`, so the interactive screens' defaults are not what is measured. Separate runs boot each unmodified file and confirm the installer waits with the disk still blank. Those runs boot the installer directly, and desktop editions were not tested.

CI also installs Ventoy (1.1.19 when last checked) on a virtual stick, uses the Bootloom command line to copy the Debian ISO, set its menu name and attach a profile, then boots the stick: the name appears in Ventoy’s menu and the installed system matches the profile. This passes in legacy BIOS and in UEFI with Secure Boot off. The runs add menu timeouts plus account and disk answers, and do not cover Secure Boot, the desktop app or a physical stick.

 The Debian keyboard variant is filled in for `de` and `us` only (`us` is untested), so other layouts may prompt for it. Kickstart works with Fedora's network and server installers, not live images. The app cannot tell which system an ISO contains, so match the profile yourself. Version 2 profile files cannot be read by releases before 0.5.


A profile file is JSON with `schema` 2 (1 is still read) and a list of profiles; see [examples/profiles.json](examples/profiles.json). A Windows profile may set `architecture` (`amd64` default, or `arm64`), `computer_name`, `ui_language`, `locale`, `keyboard` and `time_zone` (a Windows time zone name), and may `extends` another profile. Unknown fields are rejected, so passwords and keys cannot be stored. Cycles, missing parents and duplicate names are refused.

In the app, the **Profiles** page creates, renames, deletes and previews profiles; inherited values show as hints. Changes apply after **Save**, to `profiles.json` in the Bootloom data folder. The **Drive** page attaches a saved profile to an ISO or WIM and detaches templates. Choose Windows images only: the app cannot tell what an ISO contains.

The command line does the same with any profile file:

- `answer` prints the Windows answer file for a profile.
- `attach` writes it to `ventoy/script/bootloom-<name>.xml` and adds it to that image's `auto_install` templates, keeping your existing ones. Attaching an edited profile again replaces that file and keeps the old one as `.bak-N`.
- `detach` removes a template from an image; the XML file stays on the drive.

The answer files contain no disk, account or product-key settings, so Windows Setup still asks for those. A `ui_language` must be present in the ISO. CI boots a virtual Ventoy stick prepared by the Bootloom command line with Microsoft’s **Windows 11 IoT Enterprise LTSC 2024** evaluation ISO (en-US). With test-only disk, account and license answers added, the installed system had the profile’s computer name, time zone, region format and keyboard. With the unmodified file, Setup waited at the license terms and a disk that already held data stayed byte-for-byte unchanged. Home, Pro, newer releases, Secure Boot and real hardware are untested.

## If a write is interrupted

A full drive makes the copy, rename or attach fail and removes the unfinished file. If the drive is pulled out or the app is killed during a copy, a `.bootloom-part` file can remain; delete it and copy again. CI tests the full-drive and leftover-file cases on a small Linux filesystem; pulling out a real stick has not been tested.

## What it does not do

- No detection of the installed Ventoy version. Only `menu_alias` and `auto_install` are edited. Tested with a virtual Ventoy stick, not a physical one.
- No raw disk writes, formatting, partitioning or bootloader installation.
- No proof that an image boots or comes from its publisher. A matching digest is only as good as its reference.
- The read-back can be served from the OS cache; eject the drive safely and recheck if it matters.
- FAT32 volumes cannot hold files of 4 GiB or more.
- No downloads. Without **Remember images**, history lasts for the session.
- "Missing or changed" compares only file type and size; use **Verify** to compare contents.

## CLI

```sh
bootloom-cli devices
bootloom-cli inspect installer.iso --sha256 <64 hex>
bootloom-cli copy installer.iso /path/to/drive --sha256 <64 hex>
bootloom-cli mbr disk.img
bootloom-cli answer profiles.json cairo-lab
bootloom-cli attach profiles.json cairo-lab /path/to/drive /ISO/win.iso
bootloom-cli detach /path/to/drive /ISO/win.iso /ventoy/script/bootloom-cairo-lab.xml
bootloom-cli drive /path/to/drive
bootloom-cli alias /path/to/drive /ISO/installer.iso "Menu name"
```

Output is `{"schema":1,"data":...}`. Exit codes: 0 done, 1 error (including a copy mismatch), 2 usage, 3 inspect mismatch.

## Build

```sh
cargo test --locked --workspace
cargo build --locked --release --workspace
```

Linux needs `libxkbcommon-dev libwayland-dev pkg-config`, util-linux `lsblk` and a desktop portal for file pickers. Windows needs the MSVC build tools.

## Libraries

- `eframe`/`egui` with `wgpu`: the desktop interface and GPU rendering.
- `rfd`: native file and folder pickers, and the startup error message.
- `wgpu`: named directly only to enable DirectX 12, so Windows can fall back to software drawing without a graphics card.
- `image`: decodes the embedded icon.
- `sha2`: digests.
- `rusqlite` with bundled SQLite: the saved library.
- `serde`, `serde_json`: device inventory and CLI output.
- `clap`: CLI arguments.
- `thiserror`: error types.
- `tempfile`: tests only.
- `winresource`: the Windows icon and version details.
- Inno Setup builds the Windows installer.

## What has been tested

| Area | Tested in CI | Not tested |
|---|---|---|
| Windows app | Windows Server runner without a graphics card | Windows desktop editions, display scaling |
| Linux app | built on Ubuntu 24.04; opened on a virtual display during development | real desktops, Wayland |
| Windows Setup | Windows 11 IoT Enterprise LTSC 2024 evaluation | Home, Pro, newer releases, Secure Boot |
| Linux installers | Debian 13, Ubuntu 26.04, Fedora 45 | desktop editions |
| Ventoy | virtual stick, BIOS and UEFI | physical sticks, Secure Boot |

Everything ran on x86-64 virtual machines. ARM and real hardware are untested.

## Disk writing (not available)

Bootloom cannot write a disk image to a stick yet. Development has started under the [design](docs/DISK_WRITE_DESIGN.md): `crates/broker` is a Linux test tool that is not in any download and only writes QEMU virtual disks.

## Testing on Windows

See [docs/TESTING-WINDOWS.md](docs/TESTING-WINDOWS.md). The Windows download includes the test script.

## Project notes

[Current state](docs/CURRENT_STATE.md), [plan](docs/PLAN.md), [proposal](docs/Bootloom.md). The earlier web prototype is in Git history. Bootloom is licensed under [GPL-3.0-only](LICENSE). [Disk writing design](docs/DISK_WRITE_DESIGN.md) is awaiting review.
