# Bootloom

**One drive. Every setup.**

That's the name I would go with.

A *loom* takes multiple independent threads and weaves them together into something useful. Bootloom takes operating systems, installation configurations, recovery environments, and storage devices and brings them together.

It's a single word, reasonably short, pronounceable, relevant to what the application does, and doesn't associate us exclusively with either Windows or Linux.

It also gives us a distinctive visual identity to work with.

Other names I considered:

| Name | Concept |
|---|---|
| **Bootloom** | Weaving operating systems and configurations together |
| Bootforge | Forging bootable media |
| Bootdeck | A collection of bootable environments |
| Bootmint | Creating fresh bootable media |
| Bootnest | Multiple operating systems in one place |
| Bootarc | An archive of bootable environments |
| Bootwell | A central source of installation media |

My vote is **Bootloom**. We'd need to verify trademark, repository, package name, and domain availability before committing publicly.

---

# BOOTLOOM — Product & Engineering Specification

| | |
|---|---|
| Project name | Bootloom |
| Tagline | One drive. Every setup. |
| Specification | BL-SPEC-001 |
| Document version | 1.0 |
| Initial release target | 0.1.0 Alpha |
| Production release | 1.0.0 |
| Primary language | Rust |
| Interface | Native, GPU-accelerated |
| Primary platform | Windows x64 |
| Secondary platforms | Linux x64, Windows ARM64 |
| Distribution | Portable and installer |
| License | GPL-3.0, subject to dependency review |
| Monetization | Free and open source |
| Telemetry | None by default |
| Network requirement | None for core functionality |
| Administrator privileges | Only when required |
| Development philosophy | Correctness → Safety → Performance → Usability → Appearance |

---

# 1. Visual identity

I don't want another generic USB stick icon with a green checkmark.

The identity should communicate:

- Multiple inputs.
- A single destination.
- Modularity.
- Precision.
- Speed.
- Technical reliability.

## 1.1. The symbol

The logo consists of three independent paths converging into a common output. It references both the weaving concept and the function of the application.

Conceptually:

```text
       ╭━━━━━━╮
              ╰━━━━╮
                   ┃
       ━━━━━━━━━━━━╋━━━━━━▶
                   ┃
              ╭━━━━╯
       ╰━━━━━━╯
```

The production mark uses three colored threads, a symmetrical geometric structure, and a forward-facing arrow.

## 1.2. Actual favicon — SVG

This is an original vector asset, not a prompt for an image generator. Save it as `assets/brand/bootloom.svg`.

```svg
<svg xmlns="http://www.w3.org/2000/svg"
     width="512"
     height="512"
     viewBox="0 0 512 512"
     role="img"
     aria-labelledby="title">
  <title id="title">Bootloom</title>

  <!-- Application tile -->
  <rect width="512"
        height="512"
        rx="112"
        fill="#10151D"/>

  <!-- Upper thread -->
  <path d="M112 128
           H166
           C226 128 218 256 288 256"
        fill="none"
        stroke="#38D9C5"
        stroke-width="36"
        stroke-linecap="round"
        stroke-linejoin="round"/>

  <!-- Lower thread -->
  <path d="M112 384
           H166
           C226 384 218 256 288 256"
        fill="none"
        stroke="#8C9EFF"
        stroke-width="36"
        stroke-linecap="round"
        stroke-linejoin="round"/>

  <!-- Central thread -->
  <path d="M112 256 H400"
        fill="none"
        stroke="#F1F5F9"
        stroke-width="36"
        stroke-linecap="round"/>

  <!-- Output arrow -->
  <path d="M342 194 L404 256 L342 318"
        fill="none"
        stroke="#F1F5F9"
        stroke-width="36"
        stroke-linecap="round"
        stroke-linejoin="round"/>
</svg>
```

The mark is deliberately simple enough to remain identifiable at small resolutions.

## 1.3. Small favicon

At 16–24 pixels, the curves in the larger icon could become difficult to distinguish. This is the simplified version.

Save as `assets/brand/favicon.svg`.

```svg
<svg xmlns="http://www.w3.org/2000/svg"
     width="32"
     height="32"
     viewBox="0 0 32 32">

  <rect width="32"
        height="32"
        rx="7"
        fill="#10151D"/>

  <g fill="none"
     stroke-width="2.5"
     stroke-linecap="round"
     stroke-linejoin="round">

    <path d="M6 8 H10 L17 16"
          stroke="#38D9C5"/>

    <path d="M6 24 H10 L17 16"
          stroke="#8C9EFF"/>

    <path d="M6 16 H26 M22 12 L26 16 L22 20"
          stroke="#F1F5F9"/>

  </g>
</svg>
```

## 1.4. Wordmark

```text
   ━╮
   ━┿━━❯  Bootloom
   ━╯
```

The name should use a slightly condensed geometric sans-serif with no unnecessary styling.

| Element | Specification |
|---|---|
| Wordmark font | Space Grotesk SemiBold |
| Interface font | Inter |
| Monospace font | JetBrains Mono |
| Wordmark spacing | -3% |
| Capitalization | Bootloom |
| Symbol alignment | Optical center |
| Clear space | 25% of symbol width |
| Minimum symbol size | 16px |
| Minimum full logo width | 112px |

Fonts would be bundled locally, with their licenses, rather than fetched over the internet.

## 1.5. Color palette

### Brand colors

| Color | Hex | Purpose |
|---|---|---|
| Loom Teal | `#38D9C5` | Primary action and brand |
| Thread Indigo | `#8C9EFF` | Secondary brand |
| Carbon | `#10151D` | Logo background |
| Frost | `#F1F5F9` | Primary foreground |
| Slate | `#8491A5` | Secondary information |

### Dark interface

| Element | Hex |
|---|---|
| Application background | `#0D1117` |
| Sidebar | `#10151D` |
| Surface | `#161D27` |
| Elevated surface | `#1D2633` |
| Border | `#2B3545` |
| Primary text | `#F1F5F9` |
| Secondary text | `#A1AEC0` |
| Disabled text | `#687588` |
| Primary action | `#38D9C5` |
| Primary action text | `#071B19` |
| Selection | `#203C40` |

### Semantic colors

| State | Hex |
|---|---|
| Success | `#49D597` |
| Information | `#77B7FF` |
| Warning | `#F4B860` |
| Destructive | `#FF707D` |
| Critical | `#F04455` |

Light mode and system mode would also be supported.

Color must never be the sole indicator of an operation's status or danger.

## 1.6. Required brand assets

```text
assets/brand/
├── bootloom.svg
├── bootloom-light.svg
├── bootloom-monochrome.svg
├── bootloom-wordmark.svg
├── bootloom-horizontal.svg
├── favicon.svg
├── favicon.ico
├── bootloom.ico
├── bootloom.icns
├── png/
│   ├── 16.png
│   ├── 24.png
│   ├── 32.png
│   ├── 48.png
│   ├── 64.png
│   ├── 128.png
│   ├── 256.png
│   ├── 512.png
│   └── 1024.png
└── brand-guidelines.md
```

The SVGs above are the starting assets; the remaining variants and raster exports would be generated during implementation.

---

# 2. Product philosophy

I agree with your Rust decision, with one important distinction: **Rust alone won't make a USB drive write faster. The engineering decisions we make around Rust will.**

USB performance is usually constrained by the storage controller, flash memory, filesystem, operating system, and sustained write characteristics.

Our job is to avoid becoming an additional bottleneck.

Bootloom should feel like a native engineering utility, not a website packaged as a desktop application.

## Non-negotiable principles

1. No Electron.
2. No Chromium runtime.
3. No mandatory background service.
4. No mandatory internet connection.
5. No account.
6. No advertisements.
7. No telemetry.
8. No unnecessary administrator privileges.
9. No artificial feature limitations.
10. No modifications to original ISOs by default.
11. No destructive actions without explicit confirmation.
12. No proprietary configuration formats.
13. No vendor lock-in.
14. No unnecessary duplication of large files.
15. No UI blocking during disk operations.

Performance and data integrity come before visual effects.

---

# 3. Technology stack

## 3.1. Recommended stack

I would revise my earlier Tauri recommendation for this particular project.

Given your priorities, I'd start with **Rust + egui + wgpu**, with benchmarking against the alternative rendering backend.

| Component | Technology |
|---|---|
| Application language | Rust |
| Language edition | Rust 2024 |
| Build system | Cargo |
| Project structure | Cargo workspace |
| GUI | egui / eframe |
| Rendering | wgpu |
| Alternative rendering | glow, subject to testing |
| Windows integration | windows-rs |
| Linux integration | rustix / udev |
| Serialization | Serde |
| Application configuration | TOML |
| Portable metadata | JSON |
| Windows answer files | XML |
| XML processing | quick-xml |
| Network operations | reqwest |
| Asynchronous networking | Tokio |
| CPU-bound work | Rayon |
| Worker communication | Crossbeam channels or equivalent |
| Logging | tracing |
| Error handling | thiserror |
| Local indexing | SQLite / rusqlite |
| ISO integrity | SHA-256 |
| Internal content indexing | BLAKE3 |
| HTTP transport security | rustls |
| CLI | clap |
| Unit testing | cargo test |
| Test execution | cargo-nextest |
| Performance benchmarks | Criterion |
| Dependency auditing | cargo-deny |
| Packaging automation | xtask |
| Virtual machine testing | QEMU |
| Documentation | mdBook |

Dependencies would be selected and pinned after verifying their current maintenance status, licensing, platform compatibility, and performance.

## 3.2. Why egui?

| Property | egui | Tauri | Electron |
|---|---|---|---|
| Native Rust interface | Yes | Backend only | No |
| Embedded browser required | No | System WebView | Yes |
| HTML/CSS required | No | Usually | Yes |
| Portable deployment | Good | Platform-dependent | Heavy |
| Custom technical widgets | Excellent | Excellent | Excellent |
| Low memory potential | High | Moderate | Lower |
| Native accessibility | Requires deliberate work | Web accessibility | Web accessibility |
| Visual customization | High | Very high | Very high |

egui is particularly well suited to technical utilities with:

- Progress indicators.
- Disk maps.
- Configuration panels.
- Tables.
- Hardware information.
- Live throughput graphs.
- Custom visualizations.

However, we'd prototype accessibility, text input, high-DPI handling, idle power usage, and compatibility on older machines before permanently committing to it.

No framework gets a free pass just because it's written in Rust.

---

# 4. Application modes

Bootloom will have four primary operating modes.

```text
                         BOOTLOOM
                             │
          ┌──────────┬───────┴──────┬────────────┐
          │          │              │            │
      MULTIBOOT   SINGLE BOOT    WORKSPACE    USB TOOLS
          │          │              │            │
       Ventoy     Traditional    Portable      Storage
       Engine     USB Creation   Environments  Management
```

## 4.1. Multiboot

The default mode.

- Install a compatible Ventoy release.
- Update the installed engine.
- Add ISO files.
- Remove ISO files.
- Organize images into categories.
- Configure per-ISO profiles.
- Create persistence storage.
- Manage boot menu settings.
- Configure themes.
- Verify existing boot media.
- Import existing Ventoy installations.
- Preserve supported existing configuration.
- Export and restore configuration.

## 4.2. Single Boot

Traditional Rufus-style USB creation.

- ISO selection.
- Physical device selection.
- GPT/MBR partition layout.
- UEFI/BIOS target selection.
- Filesystem configuration.
- Cluster size configuration.
- Volume label.
- Quick or full formatting where supported.
- ISO extraction mode.
- Raw image writing mode.
- Windows installation customization.
- Write verification.
- Compatible large Windows image handling.
- Boot compatibility information.

## 4.3. Workspace

A dedicated mode for portable operating environments.

- Persistent Linux environments.
- Portable Windows environments, where supported.
- Multiple persistence containers.
- Environment metadata.
- Storage allocation.
- Environment backup.
- Environment reset.
- Compatibility reporting.

Windows To Go-like functionality would be treated as an advanced feature rather than a guaranteed supported configuration for every Windows release.

## 4.4. USB Tools

A collection of independent storage utilities.

- Device information.
- Partition visualization.
- Filesystem information.
- Restore USB to conventional storage.
- Format a volume.
- Verify readable capacity.
- Optional destructive capacity validation.
- Read speed test.
- Write speed test.
- USB health information where exposed.
- Bad block testing.
- Checksum calculator.
- Disk image backup.
- Disk image restoration.
- Safe eject.

---

# 5. Interface specification

The application should be information-dense without looking like a control panel from 1998.

No massive cards for functions that should be a simple dropdown. No animations that delay interaction. No unnecessary splash screen.

## 5.1. Main window

```text
┌─────────────────────────────────────────────────────────────────────────────────────┐
│  ━┿❯ Bootloom                                                   ─     □     ×      │
├──────────────────┬──────────────────────────────────────────────────────────────────┤
│                  │                                                                  │
│  WORKSPACE       │  Device                                      ⟳  Refresh          │
│                  │  ┌────────────────────────────────────────────────────────────┐  │
│  ▣ Dashboard     │  │ Kingston DataTraveler  •  128 GB  •  USB 3.2         ▼   │  │
│  ◫ Library       │  │ Disk 3  ·  Removable  ·  E:  ·  119.2 GiB               │  │
│  ☷ Profiles      │  └────────────────────────────────────────────────────────────┘  │
│  ↓ Downloads     │                                                                  │
│                  │  ┌─────────────┬──────────────┬──────────────┬───────────────┐  │
│  DEVICE          │  │  MULTIBOOT  │ SINGLE BOOT  │  WORKSPACE   │   USB TOOLS   │  │
│                  │  └─────────────┴──────────────┴──────────────┴───────────────┘  │
│  ◉ Overview      │                                                                  │
│  ◇ Boot menu     │  Boot engine   Ventoy             Installed          ✓ Ready   │
│  ◧ Persistence   │  Partition     GPT                Filesystem          exFAT     │
│  ▷ Boot test     │                                                                  │
│                  │  Images                                    Search...     + Add  │
│  SYSTEM          │  ┌────────────────────────────────────────────────────────────┐  │
│                  │  │ NAME               SIZE      PROFILES   VERIFIED   ACTION │  │
│  ≡ Operations    │  │────────────────────────────────────────────────────────────│  │
│  ⚙ Settings      │  │ Windows 11         6.7 GiB      3          ✓         ⋮    │  │
│  ? About         │  │ Windows 10         5.5 GiB      2          ✓         ⋮    │  │
│                  │  │ Ubuntu             5.8 GiB      2          ✓         ⋮    │  │
│                  │  │ Fedora             2.3 GiB      1          —         ⋮    │  │
│                  │  │ SystemRescue       1.1 GiB      —          ✓         ⋮    │  │
│                  │  └────────────────────────────────────────────────────────────┘  │
│                  │                                                                  │
│                  │  Storage                                                         │
│                  │  ████████████████████▒▒▒▒▒▒▒░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░  │
│                  │  ■ Images 21.4 GiB    ■ Persistence 8 GiB    □ Free 89.8 GiB  │
│                  │                                                                  │
│                  │                     [ Boot Test ]  [ Safe Eject ]  [ Apply ]      │
├──────────────────┴──────────────────────────────────────────────────────────────────┤
│  ● Ready          No pending changes                         Offline  ·  Bootloom   │
└─────────────────────────────────────────────────────────────────────────────────────┘
```

## 5.2. Window specifications

| Property | Target |
|---|---|
| Default size | 1180 × 760 logical pixels |
| Minimum size | 900 × 600 |
| Compact layout | Supported |
| High-DPI | 100–300% |
| Sidebar width | 196px |
| Collapsed sidebar | 56px |
| Standard spacing | 8px grid |
| Control height | 34px |
| Default font | 14px |
| Table row height | 36px |
| Corner radius | 6px |
| Animation duration | 80–150ms |
| Reduced motion | Supported |
| Keyboard navigation | Required |

## 5.3. Navigation

```text
Bootloom
├── Dashboard
├── Library
│   ├── All Images
│   ├── Windows
│   ├── Linux
│   ├── BSD
│   ├── Recovery
│   └── Other
├── Profiles
│   ├── Windows
│   ├── Linux
│   ├── Generic
│   └── Templates
├── Downloads
│   ├── Catalog
│   ├── Active
│   └── History
├── Device
│   ├── Overview
│   ├── Partition Map
│   ├── Boot Menu
│   ├── Persistence
│   └── Compatibility
├── Boot Test
├── USB Tools
├── Operations
├── Settings
└── About
```

---

# 6. Killer feature — Per-ISO customization

This is where Bootloom becomes something more than a graphical wrapper around existing utilities.

I would call this feature **Weaves** in branding, but label it **Profiles** in the application. Users shouldn't have to learn our terminology to accomplish a simple task.

## 6.1. The fundamental concept

An ISO is an immutable source.

A profile describes how that ISO should be used.

An engine determines which parts of that profile can actually be applied.

```text
                      Windows 11.iso
                            │
              ┌─────────────┼─────────────┐
              │             │             │
           Personal        Work        Standard
              │             │             │
          Profile A     Profile B      No changes
              │             │             │
              └─────────────┼─────────────┘
                            │
                    Boot configuration
```

The original ISO stays untouched unless the user explicitly chooses an operation that creates a separate customized image.

## 6.2. Profile hierarchy

```text
Application defaults
        │
        ▼
Operating system defaults
        │
        ▼
Reusable template
        │
        ▼
ISO-specific profile
        │
        ▼
Device-specific overrides
```

This allows you to create a Windows profile once and reuse it across multiple compatible Windows installation images.

Example:

```text
Windows Personal
├── Account
│   └── Username: Alex
├── Language
│   ├── Display: English
│   ├── Keyboard: US
│   └── Region: United Kingdom
├── Privacy
│   └── Optional diagnostics: Disabled where supported
└── Installation
    └── Edition: Pro
```

Then associate it with:

```text
Windows 10 22H2.iso
Windows 11 24H2.iso
Windows 11 25H2.iso
```

The profile compiler checks each ISO for compatibility instead of assuming the same settings work everywhere.

## 6.3. Windows profile editor

```text
┌──────────────────────────────────────────────────────────────────────────┐
│  Profiles / Windows 11 / Personal                                   ×   │
├────────────────────┬─────────────────────────────────────────────────────┤
│                    │                                                     │
│  General           │  Personal                                           │
│  Installation      │  Windows 11 · x64 · Multiple editions               │
│  Accounts          │                                                     │
│  Language          │  Account configuration                              │
│  Privacy           │                                                     │
│  Regional          │  ☑ Configure a local account                        │
│  Drivers           │                                                     │
│  Applications      │  Username      [ Alex                         ]    │
│  Advanced          │  Full name     [ Alex                         ]    │
│  Preview           │                                                     │
│                    │  Account type  [ Standard user             ▼ ]    │
│                    │                                                     │
│                    │  Password      [ Configure during setup    ▼ ]    │
│                    │                                                     │
│                    │  Regional preferences                              │
│                    │                                                     │
│                    │  ☑ Use current computer's regional settings         │
│                    │  ☐ Configure time zone manually                     │
│                    │                                                     │
│                    │  Compatibility                                      │
│                    │  ✓ Supported by selected image                     │
│                    │  ✓ Supported by selected boot engine               │
│                    │                                                     │
├────────────────────┴─────────────────────────────────────────────────────┤
│  [ Export ] [ Preview XML ]                      [ Cancel ] [ Save ]    │
└──────────────────────────────────────────────────────────────────────────┘
```

## 6.4. Windows configuration specification

### General

- Profile name.
- Description.
- Image association.
- Architecture compatibility.
- Windows release compatibility.
- Installation edition.
- Standard installation.
- Unattended installation.
- Profile icon.
- Profile tags.

### Accounts

- Local account configuration.
- Username.
- Display name.
- Account type.
- Setup-time password configuration.
- Multiple accounts where supported.

Credentials must not be stored in ordinary profile metadata or application logs. Portable profiles should default to requesting sensitive information during setup.

### Regional settings

- System language.
- Display language.
- Keyboard layout.
- Secondary keyboard layouts.
- Locale.
- Time zone.
- Regional formatting.
- Import current computer settings.

### Privacy

- Supported diagnostic data preferences.
- Advertising preferences.
- Location preferences.
- Optional setup experiences.
- Supported consumer experience settings.
- Setup prompts.

Every option must indicate whether the target Windows edition and release support it.

### Installation

- Edition selection.
- Architecture detection.
- Installation method.
- Interactive disk selection by default.
- Supported answer-file settings.
- Installation media compatibility checks.
- Unattended configuration preview.

Automatic deletion or repartitioning of the destination computer's disks would **not** be enabled by default in the initial profile system.

### Drivers

A later-stage feature:

- Import supported driver packages.
- Validate architecture.
- Display publisher information.
- Driver compatibility reporting.
- Create customized installation media as a separate output when necessary.

### Applications

A later-stage feature for reproducible post-install environments:

- Curated package selections.
- Package IDs.
- Version preferences.
- Source and publisher information.
- Installation manifest export.
- Explicit user review.

This should be declarative and transparent rather than silently embedding arbitrary executable instructions in profiles.

## 6.5. Linux profiles

Linux should not be treated as an afterthought.

Supported functionality will depend on the distribution.

| Feature | Ubuntu | Debian | Fedora | Other |
|---|---|---|---|---|
| Persistence | Conditional | Conditional | Conditional | Detect |
| Language configuration | Supported releases | Supported releases | Supported releases | Detect |
| Keyboard configuration | Conditional | Conditional | Conditional | Detect |
| Automated installation | Autoinstall | Preseed where supported | Kickstart | Adapter required |
| Boot parameters | Conditional | Conditional | Conditional | Conditional |
| Package selection | Conditional | Conditional | Conditional | Adapter required |
| Multiple profiles | Engine-dependent | Engine-dependent | Engine-dependent | Engine-dependent |

Each distribution family should have an adapter instead of a massive collection of hardcoded exceptions throughout the code.

## 6.6. Multiple persistence environments

This is another feature I'd make a priority.

```text
Ubuntu.iso
├── Live environment
├── Personal environment
│   └── 16 GiB persistence
├── Development environment
│   └── 32 GiB persistence
└── Testing environment
    └── 8 GiB persistence
```

Provided the chosen ISO and boot engine support it, a user could have independent environments without duplicating the base image.

Features:

- Create persistence containers.
- Associate multiple containers with compatible images.
- Rename.
- Backup.
- Restore.
- Delete.
- Show allocated and available space.
- Resize where safely supported.
- Validate compatibility with an updated ISO.
- Warn when changing incompatible distribution releases.

---

# 7. Profile compiler

This is the most important architectural component of Bootloom.

We should **not** make Windows XML or Ventoy JSON our primary profile format.

Instead, Bootloom should have its own versioned, engine-independent configuration model.

```text
             Bootloom Profile
                     │
                     ▼
           Compatibility checker
                     │
                     ▼
               Profile compiler
                     │
       ┌─────────────┼──────────────┐
       │             │              │
       ▼             ▼              ▼
   Windows XML   Ventoy JSON    Linux config
       │             │              │
       └─────────────┼──────────────┘
                     ▼
                 Deployment
```

## 7.1. Example profile

```json
{
  "schema_version": 1,
  "id": "d9276752-6a66-48b8-9250-0033551b5673",
  "name": "Personal",
  "description": "Personal Windows installation",
  "family": "windows",
  "compatibility": {
    "architectures": ["x86_64"],
    "releases": ["10", "11"]
  },
  "settings": {
    "account": {
      "mode": "local",
      "username": "Alex",
      "account_type": "standard",
      "password_policy": "prompt"
    },
    "regional": {
      "language": "en-GB",
      "keyboard": "en-US",
      "timezone": "GMT Standard Time"
    },
    "privacy": {
      "optional_diagnostics": false
    },
    "installation": {
      "disk_selection": "interactive",
      "edition": "professional"
    }
  }
}
```

This is Bootloom's proposed internal schema, not a native Windows or Ventoy configuration.

## 7.2. Profile actions

- Create.
- Duplicate.
- Rename.
- Compare.
- Import.
- Export.
- Reset.
- Validate.
- Apply to multiple images.
- Save as template.
- View generated configuration.
- Show differences from defaults.
- Show differences between profiles.
- Restore previous revision.

## 7.3. Capability negotiation

Not every feature works with every boot engine.

Bootloom needs to be honest about that.

```text
Windows 11 Personal

✓ Regional settings                  Supported
✓ Edition selection                  Supported
✓ Local account configuration        Supported for selected build
✓ Time zone                          Supported
△ Driver integration                 Requires separate media creation
× Portable Windows environment       Requires workspace mode
```

Four capability states:

| State | Meaning |
|---|---|
| Supported | Can be applied directly |
| Conditional | Requires another condition |
| Unsupported | Not available for this configuration |
| Unknown | Has not been validated |

Settings must never silently disappear during deployment.

## 7.4. Boot-time profile selection

For the first version, we should use Ventoy's existing supported configuration mechanisms, including its auto-installation and persistence selection functionality.

The desired experience:

```text
┌─────────────────────────────────────────────────────────┐
│                       BOOTLOOM                          │
│                                                         │
│  Windows 11                                             │
│                                                         │
│    > Standard installation                              │
│      Personal                                           │
│      Work                                               │
│      Development                                        │
│                                                         │
│  Enter: Select       Esc: Back                          │
└─────────────────────────────────────────────────────────┘
```

The exact presentation will initially depend on what the upstream engine supports.

We should not promise a completely custom nested boot interface until we've established whether we can achieve it through supported configuration alone.

A custom boot interface can come later if it is worth maintaining.

---

# 8. USB storage layout

The USB drive should be self-contained and human-readable.

```text
BOOTLOOM/
│
├── ISO/
│   ├── Windows/
│   │   ├── Windows-11.iso
│   │   └── Windows-10.iso
│   ├── Linux/
│   │   ├── Ubuntu.iso
│   │   └── Fedora.iso
│   ├── Recovery/
│   │   ├── SystemRescue.iso
│   │   └── GParted.iso
│   └── Other/
│
├── Bootloom/
│   ├── device.json
│   ├── manifest.json
│   ├── settings.json
│   │
│   ├── profiles/
│   │   ├── windows/
│   │   ├── linux/
│   │   └── generic/
│   │
│   ├── templates/
│   │   ├── windows/
│   │   └── linux/
│   │
│   ├── generated/
│   │   ├── windows/
│   │   └── linux/
│   │
│   ├── persistence/
│   │   ├── ubuntu/
│   │   └── fedora/
│   │
│   ├── themes/
│   ├── backups/
│   ├── checksums/
│   └── portable/
│       └── Bootloom.exe
│
├── ventoy/
│   └── ventoy.json
│
└── Documents/
```

The engine's own boot partition would remain managed according to its supported layout.

### Important design decision

**The portable configuration should remain the source of truth.**

The local SQLite database is an index and cache, not a requirement for the USB to continue functioning.

If you move the USB to another computer, Bootloom should rediscover:

- Images.
- Profiles.
- Associations.
- Persistence containers.
- Boot menu settings.
- Device configuration.
- Verification status, subject to revalidation.

No dependency on the original computer.

---

# 9. ISO library manager

## 9.1. Supported formats

| Format | Planned treatment |
|---|---|
| ISO | Primary supported format |
| IMG | Raw or engine-supported image |
| WIM | Windows image inspection and supported workflows |
| ESD | Windows image inspection |
| VHD | Engine-dependent |
| VHDX | Engine-dependent |
| EFI | Supported boot engine workflows |
| ZIP | Import and inspection of supported content |
| XZ | Compressed image import |
| GZ | Compressed image import |

Displaying a format in the library does not imply that every boot engine can boot it.

## 9.2. Automatic metadata detection

Bootloom should inspect the actual image contents instead of relying exclusively on filenames.

Example:

```text
Image:     26100.1.240331-1435.iso

Detected:
──────────────────────────────────────────
Family          Microsoft Windows
Architecture    x86_64
Build           26100
Editions        Home, Pro, Education
Language        English
UEFI            Detected
Legacy BIOS     Detected
Size            6.72 GiB
Integrity       Not yet verified
Profiles        3 compatible
```

Metadata detection should include:

- Filesystem identification.
- ISO9660.
- UDF.
- Boot catalog.
- Boot architecture.
- OS family.
- Distribution.
- Release.
- Available Windows editions.
- Language information.
- Embedded image metadata.
- Available boot methods.
- Image size.
- File integrity.
- Known compatibility issues.

## 9.3. Content identity

Images should not be identified exclusively by path.

```text
Image ID
   │
   ├── Content hash
   ├── File size
   ├── Detected metadata
   └── Known paths
```

If you rename:

```text
Win11.iso
```

to:

```text
Windows 11 Professional English.iso
```

Bootloom should preserve its profile associations when it can establish that the content is unchanged.

If you replace the file with a newer release, Bootloom should recognize that it is a different image and offer to migrate compatible profiles.

## 9.4. Library operations

- Drag and drop.
- Multi-select.
- Batch import.
- Batch verification.
- Duplicate detection.
- Rename.
- Move.
- Copy.
- Categorize.
- Search.
- Custom tags.
- Favorites.
- Sorting.
- Filter by OS family.
- Filter by architecture.
- Filter by verification status.
- Filter by profile availability.
- Open containing directory.
- Display image properties.
- Compare image metadata.

---

# 10. Download manager

Bootloom should be capable of preparing an entire USB without requiring the user to manually visit ten different websites.

## 10.1. Initial catalog

### Windows

- Official Windows download sources where available.
- Official download page handoff where direct retrieval isn't supported.
- Architecture and language selection where provided.
- Published integrity information where available.

### Linux

- Ubuntu.
- Debian.
- Fedora.
- Linux Mint.
- Arch Linux.
- openSUSE.
- Pop!_OS.
- Zorin OS.
- Rocky Linux.
- AlmaLinux.
- Manjaro.
- EndeavourOS.
- Other distributions through catalog manifests.

### Recovery

- SystemRescue.
- GParted Live.
- Clonezilla.
- Rescuezilla.
- Memtest86+.
- Other freely redistributable or officially downloadable environments.

## 10.2. Download features

- Official-source preference.
- Pause and resume where supported.
- Download queue.
- Parallel downloads.
- Configurable bandwidth limits.
- Automatic checksum comparison.
- Publisher signature verification where supported.
- Temporary files.
- Download history.
- Download directly to USB.
- Download to local library.
- Mirror selection.
- Retry after interruption.
- Available disk space validation.
- Notification when a newer release is available.

## 10.3. Source trust

Bootloom must distinguish between:

```text
✓ Publisher signature verified
✓ Matches publisher-provided checksum
✓ Matches previously recorded local checksum
— No trusted checksum available
× Verification failed
```

Calculating a SHA-256 hash ourselves does not establish that an ISO is authentic. It only establishes a content identifier unless compared against a trusted reference.

---

# 11. Disk safety architecture

This is the component I would develop and test before writing a single partition to a real USB.

A mistake here can destroy years of someone's data.

## 11.1. Device identification

Never trust a drive letter alone.

Each operation should associate the target with a combination of:

- Physical device identifier.
- Operating system device path.
- Device model.
- Serial number, where available.
- Capacity.
- Bus type.
- Partition identifiers.
- Volume identifiers.
- Current device connection.
- Current disk layout.

Drive letters are presentation information, not authoritative device identity.

## 11.2. Device classification

| Device type | Default policy |
|---|---|
| USB flash drive | Allowed after confirmation |
| External USB SSD | Allowed after confirmation |
| External USB HDD | Additional warning |
| SD card | Allowed after confirmation |
| Internal SSD | Blocked by default |
| Internal HDD | Blocked by default |
| Active system disk | Blocked |
| Active boot disk | Blocked |
| Disk containing running executable | Destructive actions blocked until resolved |
| Ambiguous or changed device | Blocked pending reselection |

## 11.3. Operation planning

Every action should first produce an operation plan.

```text
User selection
      │
      ▼
Device discovery
      │
      ▼
Operation planning
      │
      ▼
Safety validation
      │
      ▼
User confirmation
      │
      ▼
Required elevation
      │
      ▼
Device identity revalidation
      │
      ▼
Execution
      │
      ▼
Verification
      │
      ▼
Completion report
```

## 11.4. Operation preview

Before any destructive action:

```text
┌──────────────────────────────────────────────────────────────────┐
│  Review operation                                               │
├──────────────────────────────────────────────────────────────────┤
│                                                                  │
│  Target                                                          │
│  Kingston DataTraveler                                           │
│  Disk 3 · 128 GB · USB                                           │
│  Serial ending: 82F4                                             │
│                                                                  │
│  The following changes will be made:                             │
│                                                                  │
│  − Remove 2 existing partitions                                  │
│  − Remove existing filesystem                                    │
│  + Create GPT partition layout                                   │
│  + Create exFAT data partition                                   │
│  + Install multiboot engine                                      │
│                                                                  │
│  WARNING: All existing data on this device will be lost.          │
│                                                                  │
│  ☐ I understand that this will erase the selected device.         │
│                                                                  │
│                               [ Cancel ]  [ Erase and Install ]   │
└──────────────────────────────────────────────────────────────────┘
```

## 11.5. Risk levels

| Level | Example |
|---|---|
| 0 — Read-only | Inspect image metadata |
| 1 — Additive | Copy new ISO |
| 2 — Modification | Update existing profile |
| 3 — Significant | Update boot engine |
| 4 — Destructive | Format or repartition |
| 5 — Prohibited | Active system disk destruction |

The visual appearance and confirmation requirements change with the risk level.

## 11.6. Interrupted operations

Each significant operation maintains a journal.

```text
Operation created
Device validated
Configuration backed up
Copy started
Copy completed
Verification started
Verification completed
Configuration committed
Operation completed
```

On restart:

```text
An interrupted operation was found.

Windows 11.iso
Copied: 4.2 / 6.7 GiB

[ Resume where supported ] [ Discard partial file ] [ Details ]
```

Where rollback is not technically possible, such as destructive repartitioning, Bootloom must not pretend otherwise.

A backup of partition metadata is not a backup of the user's files.

---

# 12. Performance engineering

This is one of the defining requirements.

## 12.1. Performance budgets

These are engineering targets, not measured results.

Reference hardware: contemporary four-core or better x64 computer, 16 GB RAM, SSD system disk, Windows 11, release build.

| Metric | Target |
|---|---:|
| Warm startup | < 300ms |
| Cold startup | < 1 second |
| Idle CPU | < 0.5% average |
| Idle application memory | < 80 MiB target |
| Normal working memory | < 150 MiB target |
| Initial portable executable | < 30 MiB before engines |
| UI interaction response | < 50ms |
| UI frame during active interaction | < 16.7ms preferred |
| Idle rendering | Event-driven |
| Device refresh UI blocking | 0ms synchronous disk waits |
| Large copy throughput | ≥ 90% of reference sequential copy |
| Sequential raw writing | ≥ 90% of reference write throughput |
| Library search, 10,000 indexed entries | < 50ms |
| Configuration deployment | < 1 second excluding device flush |
| Cancellation acknowledgement | < 250ms, when safely interruptible |

Renderer-dependent memory and startup budgets should be revisited after initial profiling.

## 12.2. I/O pipeline

We don't load entire ISO files into memory.

```text
      Source ISO
          │
          ▼
   ┌─────────────┐
   │ Read worker │
   └──────┬──────┘
          │
          ▼
   ┌─────────────┐
   │ Bounded     │
   │ buffer pool │
   └──────┬──────┘
          │
     ┌────┴─────┐
     ▼          ▼
  Integrity   Writer
  processing  worker
                │
                ▼
          Destination
                │
                ▼
          Flush / verify
```

Important characteristics:

- Bounded memory allocation.
- Reusable buffers.
- Sequential I/O where appropriate.
- Adaptive chunk sizes.
- Proper alignment for raw device operations.
- Backpressure.
- No unlimited task spawning.
- No unnecessary intermediate copies.
- No repeated allocation per block.
- Progress events throttled separately from disk throughput.
- Destination verification available after completion.
- Explicit reporting of flush results.

## 12.3. Adaptive I/O

Initial benchmarking candidates:

| Device | Candidate buffer sizes |
|---|---|
| USB 2.0 flash drive | 256 KiB–1 MiB |
| USB 3.x flash drive | 1–4 MiB |
| External SSD | 1–8 MiB |
| Local NVMe | 1–16 MiB |

We would benchmark rather than assume that the largest buffer is the fastest.

## 12.4. USB write strategy

A lot of applications make this mistake:

```text
ISO A ──┐
ISO B ──┼──► Same USB flash drive
ISO C ──┘
```

Multiple simultaneous writes to the same inexpensive flash device can significantly reduce throughput.

Bootloom should default to:

```text
USB Device 1: ISO A → ISO B → ISO C
USB Device 2: ISO D → ISO E
Local SSD:    Independent processing
```

- One active heavy writer per target by default.
- Concurrent writes to independent devices when beneficial.
- Parallel CPU processing where useful.
- Conservative concurrency for slow removable storage.
- Separate scheduling of network downloads.

## 12.5. Honest progress reporting

```text
Writing Windows 11.iso

█████████████████████████████████░░░░░░░░░░░░  72.4%

Written          4.86 / 6.71 GiB
Current speed    124.6 MB/s
Average speed    107.8 MB/s
Remaining        ~18 seconds
Elapsed          46 seconds
Stage            Writing

                    [ Pause ] [ Cancel ]
```

At the end:

```text
Writing          Completed
Flushing         Completed
Verification     Completed
Result           Verified successfully
```

The application must not jump to 100% while the operating system still has significant pending writes.

---

# 13. Architecture

## 13.1. High-level architecture

```text
┌─────────────────────────────────────────────────────────────────────┐
│                         BOOTLOOM                                    │
│                                                                     │
│     Native GUI              CLI               Portable mode         │
└─────────┬────────────────────┬─────────────────────┬────────────────┘
          └────────────────────┼─────────────────────┘
                               │
┌──────────────────────────────▼──────────────────────────────────────┐
│                      APPLICATION CORE                               │
│                                                                     │
│       State      Commands      Events      Operation Queue          │
└──────────────────────────────┬──────────────────────────────────────┘
                               │
      ┌───────────┬────────────┼───────────┬───────────────┐
      ▼           ▼            ▼           ▼               ▼
  ┌────────┐ ┌──────────┐ ┌─────────┐ ┌──────────┐  ┌────────────┐
  │ Images │ │ Profiles │ │ Devices │ │Download  │  │Persistence │
  │        │ │          │ │         │ │Manager   │  │            │
  └────────┘ └────┬─────┘ └────┬────┘ └──────────┘  └────────────┘
                  │            │
                  ▼            ▼
          ┌─────────────────────────────┐
          │     Operation Planner       │
          └─────────────┬───────────────┘
                        │
          ┌─────────────▼───────────────┐
          │       Safety Policy         │
          └─────────────┬───────────────┘
                        │
          ┌─────────────▼───────────────┐
          │       Engine Registry       │
          └─────────────┬───────────────┘
                        │
          ┌─────────────┼───────────────┐
          ▼             ▼               ▼
      ┌────────┐   ┌──────────┐   ┌───────────┐
      │Ventoy  │   │Rufus     │   │Native Rust│
      │Adapter │   │Adapter   │   │Engine     │
      └────┬───┘   └────┬─────┘   └─────┬─────┘
           └────────────┼───────────────┘
                        │
          ┌─────────────▼───────────────┐
          │  Restricted Disk Executor   │
          └─────────────┬───────────────┘
                        │
             ┌──────────┴──────────┐
             ▼                     ▼
         Windows                Linux
```

## 13.2. Privilege separation

Bootloom should normally run as a standard user.

An elevated helper should be invoked only for operations requiring privileged access.

```text
Bootloom.exe
    │
    ├── GUI
    ├── ISO management
    ├── Downloads
    ├── Profiles
    ├── Configuration
    └── Operation planner

Bootloom.Agent.exe
    │
    ├── Authorized device operations
    ├── Filesystem creation
    ├── Partition management
    ├── Engine installation
    └── Device verification
```

The helper should:

- Accept only a defined set of typed operations.
- Independently validate the requested target.
- Reject arbitrary command execution.
- Revalidate device identity.
- Use authenticated local communication.
- Exit after completing its task.
- Avoid persistent administrator-level services.

## 13.3. Engineering rules

- No disk operations in UI rendering functions.
- No application business logic inside GUI widgets.
- No direct access from the UI to raw storage.
- No silent format fallback.
- No panics for expected runtime errors.
- No unchecked user-provided paths.
- No reliance on global mutable state.
- Unsafe Rust restricted to reviewed platform integration boundaries.
- All configuration formats versioned.
- Every destructive operation requires an explicit plan.
- Every engine provides a capability manifest.

---

# 14. Repository structure

```text
bootloom/
├── Cargo.toml
├── Cargo.lock
├── rust-toolchain.toml
├── rustfmt.toml
├── clippy.toml
├── deny.toml
├── LICENSE
├── README.md
├── SECURITY.md
├── CONTRIBUTING.md
├── CHANGELOG.md
│
├── apps/
│   ├── desktop/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── main.rs
│   │       ├── app.rs
│   │       ├── state.rs
│   │       ├── theme.rs
│   │       ├── navigation.rs
│   │       ├── components/
│   │       └── views/
│   │
│   ├── cli/
│   │   └── src/
│   │       └── main.rs
│   │
│   └── agent/
│       └── src/
│           └── main.rs
│
├── crates/
│   ├── bootloom-core/
│   ├── bootloom-model/
│   ├── bootloom-config/
│   ├── bootloom-events/
│   ├── bootloom-errors/
│   ├── bootloom-operations/
│   ├── bootloom-safety/
│   ├── bootloom-devices/
│   ├── bootloom-storage/
│   ├── bootloom-filesystems/
│   ├── bootloom-images/
│   ├── bootloom-iso9660/
│   ├── bootloom-udf/
│   ├── bootloom-profiles/
│   ├── bootloom-profile-windows/
│   ├── bootloom-profile-linux/
│   ├── bootloom-persistence/
│   ├── bootloom-integrity/
│   ├── bootloom-downloads/
│   ├── bootloom-catalog/
│   ├── bootloom-library/
│   ├── bootloom-engine/
│   ├── bootloom-engine-ventoy/
│   ├── bootloom-engine-rufus/
│   ├── bootloom-engine-native/
│   ├── bootloom-platform-windows/
│   ├── bootloom-platform-linux/
│   ├── bootloom-ipc/
│   ├── bootloom-journal/
│   ├── bootloom-diagnostics/
│   └── bootloom-vm/
│
├── assets/
│   ├── brand/
│   ├── fonts/
│   ├── icons/
│   ├── themes/
│   └── translations/
│
├── engines/
│   ├── manifests/
│   ├── licenses/
│   └── patches/
│
├── schemas/
│   ├── profile-v1.json
│   ├── device-v1.json
│   ├── catalog-v1.json
│   └── manifest-v1.json
│
├── templates/
│   ├── windows/
│   ├── ubuntu/
│   ├── debian/
│   └── fedora/
│
├── tests/
│   ├── fixtures/
│   ├── virtual-disks/
│   ├── integration/
│   ├── compatibility/
│   ├── hardware/
│   └── snapshots/
│
├── benchmarks/
├── packaging/
├── xtask/
│
├── docs/
│   ├── specification/
│   ├── architecture/
│   ├── decisions/
│   ├── user-guide/
│   ├── compatibility/
│   └── developer-guide/
│
└── .github/
    ├── workflows/
    └── ISSUE_TEMPLATE/
```

This is the target architecture, not the number of crates I'd create on day one. We should start with approximately eight to twelve cohesive crates and split them as responsibilities grow.

Overengineering an empty repository would defeat the performance-first philosophy.

---

# 15. Engine integration strategy

This is where we need to make a significant technical decision.

**Bootloom should be written in Rust. That doesn't mean we should rewrite every mature bootloader and filesystem implementation in Rust.**

We can own the application, configuration compiler, safety architecture, scheduling, UI, and native functionality while integrating upstream projects where appropriate.

## 15.1. Ventoy

Initial approach:

- Integrate supported upstream releases.
- Keep upstream source and binaries identifiable.
- Generate compatible configuration.
- Preserve existing user customization.
- Detect installed engine version.
- Track version-specific capabilities.
- Test upgrades on disposable media.
- Avoid maintaining a permanent fork initially.

We should conduct an explicit review of bundled components and upstream release provenance before shipping them.

## 15.2. Rufus

Rufus is more difficult to integrate directly because it isn't a conventional library with a stable public automation API.

Three possible approaches:

| Approach | Advantage | Disadvantage |
|---|---|---|
| Launch existing application | Quick initial interoperability | Poor integration |
| Maintain a source-level adapter | Reuse mature functionality | Upstream maintenance burden |
| Implement selected functionality in Rust | Full control and consistent design | More engineering and testing |

My recommendation is a hybrid.

### Implement in Rust where reasonable

- Device management.
- ISO indexing.
- Configuration.
- Profiles.
- Checksums.
- Downloads.
- Conventional file copying.
- Image metadata.
- Operation scheduling.
- Verification.
- Raw image handling after safety validation.

### Evaluate reusing existing mature functionality

- Complex Windows installation media preparation.
- Windows-specific image handling.
- Unusual filesystem compatibility.
- Existing boot compatibility mechanisms.
- Portable Windows environment preparation.

We should audit Rufus's current source structure before committing to a permanent integration architecture.

## 15.3. Native engine abstraction

Conceptual Rust interface:

```rust
pub trait BootEngine: Send + Sync {
    fn id(&self) -> EngineId;

    fn version(&self) -> EngineVersion;

    fn capabilities(&self) -> EngineCapabilities;

    fn inspect(
        &self,
        device: &DeviceSnapshot,
    ) -> Result<EngineState, EngineError>;

    fn plan(
        &self,
        request: &OperationRequest,
    ) -> Result<OperationPlan, EngineError>;

    fn validate(
        &self,
        plan: &OperationPlan,
    ) -> Result<ValidationReport, EngineError>;
}
```

Planning and executing are separate responsibilities.

An engine proposes changes. The safety layer and executor decide whether those changes are authorized and applicable.

---

# 16. Integrated boot testing

This is one of those features that could make Bootloom indispensable to technicians.

Instead of restarting your computer every time you change something:

```text
Select USB → Boot Test → Start
```

## 16.1. Boot test interface

```text
┌───────────────────────────────────────────────────────────────────────┐
│ Boot Test                                                             │
├───────────────────────────────────────────────────────────────────────┤
│                                                                       │
│ Source              [ Kingston DataTraveler 128 GB               ▼ ] │
│                                                                       │
│ Firmware            ◉ UEFI    ○ Legacy BIOS                          │
│                                                                       │
│ Architecture        [ x86_64                                     ▼ ] │
│ Memory              [ 4096 MiB                                   ▼ ] │
│ CPU cores           [ 2                                          ▼ ] │
│                                                                       │
│ ☑ Protect source media from modifications                             │
│ ☑ Use temporary virtual destination disk                              │
│ ☐ Enable networking                                                   │
│                                                                       │
│ ┌───────────────────────────────────────────────────────────────────┐ │
│ │                                                                   │ │
│ │                    Virtual machine display                        │ │
│ │                                                                   │ │
│ └───────────────────────────────────────────────────────────────────┘ │
│                                                                       │
│          [ Start ] [ Stop ] [ Restart ] [ Fullscreen ] [ Logs ]       │
└───────────────────────────────────────────────────────────────────────┘
```

## 16.2. Implementation

- QEMU integration.
- Optional component download.
- UEFI firmware through appropriate OVMF builds.
- Legacy BIOS testing.
- Protected source disk.
- Temporary copy-on-write overlays.
- Disposable virtual installation destination.
- Network disabled by default.
- Hardware virtualization where available.
- Session logs.
- Screenshot capture.

A successful virtual boot is useful evidence, but it cannot guarantee compatibility with every physical motherboard.

---

# 17. Boot menu customization

The initial implementation should work with supported engine theming features.

## Theme editor

- Background color.
- Background image.
- Font.
- Font size.
- Menu position.
- Menu dimensions.
- Selected entry color.
- Unselected entry color.
- Text alignment.
- Countdown timer.
- Default boot entry.
- Category icons.
- Resolution selection.
- Menu visibility settings.
- Preview.
- Import/export.

Example:

```text
┌───────────────────────────────────────────────────────────┐
│                                                           │
│                   ━┿❯ BOOTLOOM                           │
│                                                           │
│       ┌───────────────────────────────────────────┐       │
│       │                                           │       │
│       │  > Windows 11                             │       │
│       │    Windows 10                             │       │
│       │    Ubuntu                                 │       │
│       │    Fedora                                 │       │
│       │    SystemRescue                           │       │
│       │    Clonezilla                             │       │
│       │                                           │       │
│       └───────────────────────────────────────────┘       │
│                                                           │
│        Enter: Select       Esc: Back       F1: Help       │
│                                                           │
└───────────────────────────────────────────────────────────┘
```

Built-in themes:

- Carbon.
- Frost.
- Terminal.
- Minimal.
- High Contrast.
- Classic.

The visual preview should identify when it's an approximation rather than the actual firmware-rendered output.

---

# 18. CLI

The graphical interface must not be the only way to use Bootloom.

Every reasonable noninteractive function should eventually be available through a CLI using the same core logic and safety policies.

Examples:

```bash
bootloom devices
```

```bash
bootloom device inspect --device 3
```

```bash
bootloom library scan "D:\ISO"
```

```bash
bootloom images inspect "Windows11.iso"
```

```bash
bootloom images verify "Ubuntu.iso"
```

```bash
bootloom profiles list
```

```bash
bootloom profiles validate personal.json
```

```bash
bootloom profiles export personal
```

```bash
bootloom device plan --device 3 --mode multiboot
```

```bash
bootloom doctor
```

Machine-readable output:

```bash
bootloom devices --json
```

Example:

```json
{
  "devices": [
    {
      "id": "device-3",
      "model": "Kingston DataTraveler",
      "capacity_bytes": 128000000000,
      "bus": "usb",
      "removable": true,
      "system_disk": false,
      "eligible": true
    }
  ]
}
```

The CLI must not provide an alternate route around the application's disk safety protections.

---

# 19. Settings

## General

- Language.
- Theme.
- Accent color.
- Compact mode.
- Default startup page.
- Remember window size.
- Remember last selected device, without automatically authorizing it.
- Portable mode.
- Notification preferences.
- Reduced motion.

## Performance

- Automatic I/O tuning.
- Maximum concurrent downloads.
- Maximum concurrent device operations.
- Integrity verification preference.
- CPU processing limits.
- Memory usage limit.
- Progress graph sampling.
- Background indexing preferences.

## Storage

- Default ISO directory.
- Default download directory.
- Temporary directory.
- Local cache limit.
- Configuration backup retention.
- Portable application placement.
- Default USB directory structure.

## Verification

- SHA-256 verification.
- Verify after copy.
- Verify after write.
- Publisher checksum preference.
- Signature verification where supported.
- Recheck previous verification when content changes.

## Engines

- Installed engine versions.
- Available engine versions.
- Engine compatibility.
- Release channels.
- Update preferences.
- Engine component licenses.
- Offline engine management.

## Advanced

- Diagnostic logging.
- Export diagnostic report.
- Reset configuration.
- Rebuild local database.
- Validate portable configuration.
- Experimental feature flags.

---

# 20. Security and reliability requirements

Even though it's a local storage application, Bootloom will routinely process files obtained from the internet.

That's a significant engineering responsibility.

## Requirements

- Treat all ISO contents as untrusted data.
- Never automatically execute programs from an imported ISO.
- Validate extracted paths.
- Bound memory usage during image parsing.
- Limit temporary storage allocation.
- Validate imported configuration schemas.
- Validate image size before allocation.
- Avoid storing credentials in profiles.
- Redact sensitive information from logs.
- Verify update authenticity using established libraries.
- Verify engine components against trusted release metadata.
- Restrict privileged operations to authorized device actions.
- Maintain a dependency inventory.
- Produce a software bill of materials.
- Publish component licenses.
- Provide signed releases when distribution infrastructure is ready.

## Update policy

Bootloom itself and the underlying engines should have independent versioning.

```text
Bootloom application      1.2.0
Multiboot engine          Installed version
Profile schema            1
Download catalog          2026.01
Windows adapter           1.3
Linux adapter             1.1
```

An engine update must not silently modify the user's USB.

Updates should always display expected changes and compatibility information.

---

# 21. Testing strategy

The project should be developed with virtual storage support from the beginning.

## 21.1. Virtual disk backend

```text
                   Storage abstraction
                           │
            ┌──────────────┼──────────────┐
            ▼              ▼              ▼
       Memory disk      File disk     Physical disk
            │              │              │
       Unit tests    Integration tests   Hardware tests
```

This allows us to implement and test most of the application without risking real hardware.

## 21.2. Functional tests

- Device enumeration.
- Device identity changes.
- Configuration serialization.
- Profile inheritance.
- Profile compatibility.
- Windows XML generation.
- Ventoy configuration generation.
- Existing configuration preservation.
- Invalid configuration reporting.
- ISO metadata inspection.
- Checksum verification.
- Download interruption.
- Duplicate detection.
- Operation cancellation.
- Insufficient storage.
- Read-only volumes.
- Disk removal.
- Permission denial.
- Restart after interrupted operation.

## 21.3. Hardware test matrix

### Storage devices

- 8 GB USB flash drive.
- 16 GB USB flash drive.
- 32 GB USB flash drive.
- 64 GB USB flash drive.
- 128 GB USB flash drive.
- 256 GB USB flash drive.
- External SATA SSD.
- External NVMe SSD.
- External HDD.
- SD card reader.
- USB hub connection.

### Computers

- Older Legacy BIOS desktop.
- Early UEFI computer.
- Modern Intel desktop.
- Modern AMD desktop.
- Intel laptop.
- AMD laptop.
- USB 2.0-only computer.
- USB 3.x computer.
- Secure Boot-enabled machines.
- Different firmware vendors.

### Operating systems initially targeted for validation

- Windows 10.
- Windows 11.
- Ubuntu LTS.
- Debian Stable.
- Fedora.
- Linux Mint.
- Arch Linux.
- SystemRescue.
- GParted Live.
- Clonezilla.

Actual supported versions would be published in a compatibility matrix based on successful testing.

## 21.4. Performance benchmarks

Every performance-critical release should measure:

- Application startup.
- Idle CPU.
- Idle memory.
- ISO inspection.
- SHA-256 throughput.
- Directory scanning.
- Configuration generation.
- Sequential copying.
- Sustained writing after flash cache depletion.
- Raw image writing.
- Write verification.
- Boot engine installation time.

We should compare Bootloom against:

- Operating system file copy.
- Rufus for comparable single-image operations.
- Ventoy's installation tools.
- Previous Bootloom releases.

Release notes should be able to say *what actually improved*, rather than simply claiming "performance optimizations."

---

# 22. Implementation roadmap

I would not attempt to build all of this in a single enormous AI-generated codebase.

We build a working product at each milestone.

## Phase 0 — Research and technical validation

**Target: 1–2 weeks**

- [ ] Verify project name availability.
- [ ] Review Ventoy repository.
- [ ] Review Rufus repository.
- [ ] Review GPL compatibility and bundled components.
- [ ] Establish engine integration feasibility.
- [ ] Test egui rendering backends.
- [ ] Benchmark native application startup.
- [ ] Validate Windows device enumeration.
- [ ] Validate Windows XML generation approach.
- [ ] Validate Ventoy multiple-template configuration.
- [ ] Validate multiple persistence configurations.
- [ ] Establish supported initial Windows releases.
- [ ] Create architecture decision records.

**Exit criteria:** We know that the primary per-ISO concept works for at least one Windows image and one Linux image using existing engine functionality.

---

## Phase 1 — Foundation

### Version 0.1.0

**Target: 2–3 weeks**

- [ ] Rust workspace.
- [ ] Native desktop application.
- [ ] Visual identity integration.
- [ ] Dark, light, and system themes.
- [ ] Navigation.
- [ ] Application settings.
- [ ] Event system.
- [ ] Error handling.
- [ ] Logging.
- [ ] Operation queue.
- [ ] Device discovery.
- [ ] Device classification.
- [ ] Partition visualization.
- [ ] Read-only safety policy.
- [ ] Virtual disk backend.
- [ ] Initial CLI.
- [ ] Automated builds.

**Deliverable:** A portable, read-only USB information and ISO inspection utility.

No destructive physical disk operations yet.

---

## Phase 2 — Image management

### Version 0.2.0

**Target: 2–3 weeks**

- [ ] ISO library.
- [ ] File import.
- [ ] Drag and drop.
- [ ] ISO metadata detection.
- [ ] OS family detection.
- [ ] Hashing.
- [ ] Integrity verification.
- [ ] Duplicate detection.
- [ ] Local database.
- [ ] File transfer engine.
- [ ] Progress reporting.
- [ ] Cancellation.
- [ ] Interrupted transfer handling.
- [ ] Performance benchmarks.

**Deliverable:** A functional ISO library manager capable of efficiently managing files on an existing conventional USB filesystem.

---

## Phase 3 — Ventoy management

### Version 0.3.0

**Target: 2–4 weeks**

- [ ] Detect existing Ventoy USB.
- [ ] Detect installed release.
- [ ] Import existing configuration.
- [ ] Preserve unknown supported configuration sections.
- [ ] Manage ISO directories.
- [ ] Generate configuration.
- [ ] Backup existing configuration.
- [ ] Restore previous configuration.
- [ ] Basic boot menu options.
- [ ] Compatibility reporting.
- [ ] Portable device manifest.

**Deliverable:** A useful native Ventoy management application.

At this point, people could already start using Bootloom without replacing their existing multiboot installation.

---

## Phase 4 — Profiles

### Version 0.4.0

**Target: 3–5 weeks**

- [ ] Engine-independent profile model.
- [ ] Profile schema.
- [ ] Windows profile editor.
- [ ] Reusable templates.
- [ ] Per-ISO associations.
- [ ] Profile inheritance.
- [ ] Account preferences.
- [ ] Regional preferences.
- [ ] Supported privacy preferences.
- [ ] Edition selection.
- [ ] Windows answer-file generation.
- [ ] Configuration preview.
- [ ] Profile comparison.
- [ ] Multiple installation templates.
- [ ] Profile imports and exports.
- [ ] Compatibility validation.
- [ ] Boot-time template selection validation.

**Deliverable:** One Windows ISO with multiple working installation configurations.

This is the first major public demonstration milestone.

---

## Phase 5 — Linux and persistence

### Version 0.5.0

**Target: 3–5 weeks**

- [ ] Distribution adapter system.
- [ ] Ubuntu adapter.
- [ ] Debian adapter.
- [ ] Fedora adapter.
- [ ] Persistence compatibility database.
- [ ] Persistence creation.
- [ ] Persistence association.
- [ ] Multiple persistence containers.
- [ ] Backup.
- [ ] Restore.
- [ ] Profile-specific compatibility checks.

**Deliverable:** Supported Linux images with independent persistent environments and installation profiles.

---

## Phase 6 — Device provisioning

### Version 0.6.0

**Target: 3–6 weeks**

- [ ] Elevated helper.
- [ ] Operation planning.
- [ ] Device identity validation.
- [ ] Disk safety checks.
- [ ] Destructive action previews.
- [ ] Engine installation.
- [ ] Engine updates.
- [ ] Configuration backup.
- [ ] Operation journaling.
- [ ] Restore conventional USB functionality.
- [ ] Physical device testing.

**Deliverable:** Bootloom can prepare a new multiboot USB from an empty or explicitly selected device.

---

## Phase 7 — Single boot

### Version 0.7.0

**Target: 5–10 weeks**

- [ ] Selected Rufus integration or native equivalents.
- [ ] Partition layout selection.
- [ ] Filesystem selection.
- [ ] ISO mode.
- [ ] Raw image mode.
- [ ] Compatible Windows media preparation.
- [ ] Existing profile reuse.
- [ ] Large installation image handling.
- [ ] Write verification.
- [ ] Advanced formatting options.
- [ ] Physical boot compatibility testing.

**Deliverable:** A traditional single-boot media creation workflow alongside the multiboot functionality.

---

## Phase 8 — Downloads and convenience

### Version 0.8.0

**Target: 3–5 weeks**

- [ ] Download catalog.
- [ ] Linux distribution sources.
- [ ] Official Windows source support where available.
- [ ] Recovery environment sources.
- [ ] Parallel downloads.
- [ ] Pause and resume.
- [ ] Checksum verification.
- [ ] Catalog updates.
- [ ] Image update notifications.
- [ ] Profile migration between compatible image releases.

**Deliverable:** A user can download, verify, customize, and deploy supported images from a single application.

---

## Phase 9 — Advanced features

### Version 0.9.0

**Target: 4–8 weeks**

- [ ] Boot testing.
- [ ] QEMU integration.
- [ ] Boot menu visual editor.
- [ ] USB tools.
- [ ] Disk benchmarks.
- [ ] Diagnostic reports.
- [ ] Additional hardware support.
- [ ] Portable workspace research.
- [ ] Localization infrastructure.
- [ ] Accessibility improvements.

**Deliverable:** Feature-complete beta for the agreed 1.0 scope.

---

## Phase 10 — Stabilization

### Version 1.0.0

**Target: 6–12+ weeks**

- [ ] Hardware compatibility testing.
- [ ] Independent safety review.
- [ ] Dependency review.
- [ ] License compliance.
- [ ] Documentation.
- [ ] Release signing.
- [ ] Reproducible build work.
- [ ] Performance regression checks.
- [ ] Accessibility testing.
- [ ] Crash recovery testing.
- [ ] Configuration migration testing.
- [ ] Public compatibility matrix.
- [ ] Stable release.

**Deliverable:** Production-quality Bootloom 1.0.

---

# 23. Feature priority matrix

| Feature | MVP | 1.0 | Future |
|---|:---:|:---:|:---:|
| Native Rust GUI | ✓ | ✓ | |
| USB detection | ✓ | ✓ | |
| Disk safety | ✓ | ✓ | |
| ISO library | ✓ | ✓ | |
| Existing Ventoy management | ✓ | ✓ | |
| Windows profiles | ✓ | ✓ | |
| Multiple profiles per ISO | ✓ | ✓ | |
| Profile templates | ✓ | ✓ | |
| Checksum verification | ✓ | ✓ | |
| Portable configuration | ✓ | ✓ | |
| Linux profiles | | ✓ | |
| Multiple persistence environments | | ✓ | |
| Multiboot installation | | ✓ | |
| Multiboot updates | | ✓ | |
| Single boot mode | | ✓ | |
| Raw image writing | | ✓ | |
| Download manager | | ✓ | |
| Boot testing | | ✓ | |
| Theme editor | | ✓ | |
| USB tools | | ✓ | |
| CLI | Basic | ✓ | |
| Windows ARM64 | | | ✓ |
| Native Linux application | | | ✓ |
| Portable Windows workspace | | Conditional | ✓ |
| Advanced driver integration | | | ✓ |
| Multi-device deployment | | | ✓ |
| Custom bootloader | | | Research |
| Public profile catalog | | | ✓ |
| External plugin system | | | ✓ |

---

# 24. Development estimates

For the complete specification, I would revise the initial estimates upward because this is now considerably more than a combination of two existing utilities.

| Milestone | One experienced developer with AI assistance |
|---|---|
| Visual prototype | 2–5 days |
| Read-only native application | 2–4 weeks |
| Useful Ventoy manager | 5–10 weeks |
| Working per-ISO customization MVP | 8–16 weeks |
| Multiboot provisioning | 4–6 months |
| Integrated single-boot functionality | 6–9 months |
| Mature public beta | 8–12 months |
| Reliable production release | 10–18+ months |

Some work can overlap, particularly UI, configuration, documentation, and testing.

These estimates assume sustained full-time development, hardware access, and successful upstream integration. They are not a claim that an AI agent can autonomously deliver production-quality disk management software on a fixed schedule.

## Approximate codebase size

Very preliminary planning estimates, excluding upstream dependencies:

| Component | Estimated Rust LOC |
|---|---:|
| Desktop interface | 12,000–25,000 |
| Core application | 5,000–12,000 |
| Device management | 5,000–15,000 |
| Storage operations | 5,000–15,000 |
| Safety architecture | 3,000–8,000 |
| Profile system | 8,000–20,000 |
| ISO inspection | 5,000–15,000 |
| Ventoy integration | 3,000–10,000 |
| Single-boot integration | 8,000–25,000 |
| Download manager | 3,000–8,000 |
| Persistence management | 3,000–10,000 |
| Virtual machine integration | 2,000–6,000 |
| CLI | 2,000–5,000 |
| Tests | 20,000–60,000 |
| **Potential total** | **84,000–234,000** |

Code quantity isn't a goal. Reusing reliable libraries and removing unnecessary complexity is preferable.

---

# 25. GPL and open-source strategy

The project should be genuinely open source, not technically open source while hiding important components.

## Proposed policy

- Publish the source code.
- Publish build instructions.
- Include upstream copyright notices.
- Identify modifications to upstream code.
- Provide corresponding source as required.
- Maintain an inventory of bundled components.
- Publish checksums for releases.
- Document engine versions.
- Document known limitations.
- Avoid redistributing operating system images without permission.
- Use independent Bootloom branding.
- Avoid implying endorsement from Ventoy or Rufus.

I would target **GPL-3.0-only** initially, subject to an actual license audit of the selected upstream code and dependencies.

Separating a component into a different executable does not automatically remove licensing obligations.

---

# 26. AI-assisted development strategy

Since this would be an AI-assisted project, we should structure the repository so that another AI session can pick it up without needing to understand every previous conversation.

```text
docs/
├── PROJECT.md
├── ROADMAP.md
├── SPECIFICATION.md
├── ARCHITECTURE.md
├── PERFORMANCE.md
├── SAFETY.md
├── TESTING.md
├── BRAND.md
├── CURRENT_STATE.md
├── KNOWN_LIMITATIONS.md
├── NEXT_TASKS.md
└── decisions/
    ├── 0001-native-rust-gui.md
    ├── 0002-privilege-separation.md
    ├── 0003-profile-compiler.md
    ├── 0004-engine-abstraction.md
    ├── 0005-portable-metadata.md
    └── 0006-storage-safety.md
```

And at repository root:

```text
AGENTS.md
```

Containing the engineering rules that every coding agent must follow.

### Mandatory agent rules

```text
1. Read CURRENT_STATE.md before modifying the project.

2. Read the relevant architecture decision records.

3. Never introduce destructive physical disk operations
   without an existing reviewed safety plan.

4. Develop storage functionality against virtual disks first.

5. Do not introduce unsafe Rust without justification.

6. Do not add dependencies without documenting their purpose.

7. Do not place business logic inside GUI rendering code.

8. Do not change configuration schemas without migration support.

9. Do not claim a hardware feature works without testing it.

10. Run formatting, linting, and relevant tests before completion.

11. Update documentation after meaningful architectural changes.

12. Never remove a failing test merely to obtain a passing build.

13. Do not replace working functionality with mock implementations.

14. Clearly distinguish implemented, experimental, and planned features.

15. Measure performance before claiming an optimization.
```

This is particularly important. Large AI-assisted projects tend to deteriorate when successive sessions independently reinterpret the architecture.

The repository must maintain its own memory.

---

# 27. What I would build first

Even with this entire specification, I would resist starting with USB formatting or a Rufus rewrite.

I'd begin with the part that makes Bootloom unique.

## Bootloom 0.1 — Read-only foundation

```text
┌───────────────────────────────────────────────────────────────┐
│                     BOOTLOOM 0.1                              │
├───────────────────────────────────────────────────────────────┤
│                                                               │
│   ✓ Native Rust application                                   │
│   ✓ Custom visual identity                                    │
│   ✓ USB device discovery                                      │
│   ✓ Existing Ventoy detection                                 │
│   ✓ ISO detection                                             │
│   ✓ ISO metadata                                              │
│   ✓ Windows installation profile editor                       │
│   ✓ Profile import/export                                     │
│   ✓ Generated configuration preview                           │
│   ✓ Virtual USB testing                                       │
│                                                               │
│   No physical repartitioning                                  │
│   No destructive write operations                             │
│                                                               │
└───────────────────────────────────────────────────────────────┘
```

The profile editor could initially be an experimental preview while full profile deployment remains scheduled for 0.4.

Then prove the whole concept with a simple, measurable acceptance test:

> Take an existing Ventoy USB containing a single Windows installation ISO. Open Bootloom, create three different installation profiles, deploy the supported configuration, boot the USB, and successfully select between those profiles without duplicating or modifying the original ISO.

If we accomplish that reliably, we already have something worth releasing.

---

# 28. The final vision

Imagine being a technician with a 512 GB external SSD.

```text
Bootloom — Technician Edition
──────────────────────────────────────────

Windows 11
   ├── Standard
   ├── Personal
   ├── Office
   ├── Development
   └── Workstation

Windows 10
   ├── Standard
   └── Legacy hardware

Ubuntu
   ├── Live
   ├── Persistent development environment
   └── Installation profile

Fedora
   ├── Live
   └── Persistent environment

Recovery
   ├── Clonezilla
   ├── SystemRescue
   ├── GParted
   ├── Rescuezilla
   └── Memtest86+

Storage
   ├── Drivers
   ├── Documentation
   ├── Installation resources
   └── Backups

Bootloom.exe
```

You plug it into another computer, launch the portable application, update your images, change a profile, verify the storage, test the boot menu, and eject it.

No reinstalling Bootloom.

No manually editing XML.

No manually editing JSON.

No maintaining five copies of the same Windows ISO.

No reformatting the whole drive every time you want to add a new operating system.

---

**Ventoy solved the problem of having multiple bootable images on one drive. Rufus solved the problem of creating highly configurable installation media. Bootloom should solve the problem of managing entire installation environments.**

That distinction is what makes this a worthwhile independent project rather than just another graphical frontend.

And I'd keep the name and tagline exactly like this:

# ━┿❯ Bootloom
### One drive. Every setup.
