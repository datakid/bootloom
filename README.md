# Bootloom

**One drive. Every setup.**

Native Rust desktop and command-line tools for inspecting storage and image files without modifying them. This is the first read-only implementation, not a bootable USB creator. **Source handoff, not a verified release.** No browser runtime, JavaScript build, web server, account, telemetry or elevated launch required.

## Start here

Use a fresh native branch. If replacing the prototype, retain its commit and assets in Git history; do not delete anyone's browser data. Copy the entire source tree including `.github`, `assets`, `docs` and the root manifests. Nothing in this handoff pushes to datakid/bootloom automatically.

Install current stable Rust via rustup. Windows x64: MSVC toolchain, Visual Studio C++ Build Tools and Windows SDK. Inventory uses Windows PowerShell and the Storage module. Linux x64: recent util-linux with `lsblk --json` and `MOUNTPOINTS`, a graphical session, GPU driver, desktop portal for picking files and the development packages in [.github/workflows/native.yml](.github/workflows/native.yml). The CLI can run without a graphical session. Initial dependency download needs network access; the tools themselves do not require a service.

First checkout **only if Cargo.lock is missing**:

```sh
rustup component add rustfmt clippy
cargo generate-lockfile
cargo fmt --all
```

Review and commit the generated lockfile and rustfmt changes. Alternatively the first GitHub Actions run prepares `source-bootstrap/bootstrap.patch` (artifact `source-bootstrap`, download and unzip, inspect and apply with `git apply bootstrap.patch` on that same revision). The source gate intentionally fails until those changes are committed. Do not regenerate an existing lockfile as a build workaround.

```sh
cargo test --locked --workspace
cargo run --locked -p bootloom
cargo run --locked -p bootloom-cli -- devices
cargo run --locked -p bootloom-cli -- inspect ./installer.iso
cargo run --locked -p bootloom-cli -- inspect ./installer.iso --sha256 YOUR_64_HEX_DIGITS
cargo run --locked -p bootloom-cli -- mbr ./disk.img
cargo build --locked --workspace --release
```

Replace example paths and the reference with real values. Release executables land in `target/release/`: `bootloom` and `bootloom-cli` (`.exe` on Windows). Run as a normal user. Assemblies are not signed or packaged.

## Using the desktop

**Devices** takes a snapshot on startup and on Refresh. The strip compares reported child sizes, not physical offsets. System detection is conservative in intent but incomplete; a USB label never implies a safe target. **Image library** accepts dropped or selected files. Paste an optional SHA-256 before selecting one file. The worker reads one file at a time. Search by name or digest, copy the result, cancel the active read, or clear pending work. **Activity** shows the latest 100 events. **Settings** changes the theme.

Reports and activity are memory-only, capped at 100 each. Theme (`theme.v1`) and framework preferences use eframe's per-user storage. No ISO is copied or mounted. CLI JSON on stdout uses `{"schema":1,"data":...}`. Exit 0 = completed, 1 = operational error, 2 = usage error, 3 = digest mismatch with report. Inventory contains machine-local mount paths; redact before sharing.

**Limits:** Only use trusted local paths. A matching hash needs a trustworthy independent reference. ISO, UDF, El Torito, GPT and 55 AA hints are not validation of bootability. `mbr` is for flat, 512-byte-sector images with primary partitions only. No raw-device writer, persistent image catalog, Ventoy changes, unattended installation, boot testing or hardware certification.

## Continue development

Read [current state](docs/CURRENT_STATE.md), [native decision](docs/decisions/0002-native.md), [plan and definition of done](docs/PLAN.md) and the [original proposal](docs/Bootloom.md), in that order. The proposal describes ambitions, not tested capabilities or an adopted license. See [AGENTS.md](AGENTS.md) before changing code.
