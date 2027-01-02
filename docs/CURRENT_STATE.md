# Current state · 0.5.0-alpha.8 source

Build, clippy and tests run in CI on Windows and Linux. The desktop window has not been exercised by hand, and no physical drive or boot test has been done.

Added in 0.2: `crates/core/src/copy.rs`, a no-overwrite verified copy to a user-chosen folder, and `library.rs` (SQLite schema 1) with `crates/desktop/src/saved.rs` for the opt-in library. `scripts/test-full-disk.sh` covers a full drive and leftover partial files in CI. Open from the 0.2 milestone: real unplug test, concurrency measurement. G1 evidence is not collected.

0.3 (partial): `ventoy.rs` scans a mounted drive and edits `menu_alias` only. Open: version detection, compatibility matrix, real sanitized fixtures, interrupted-update recovery on virtual volumes, upstream license review.

0.4 (partial): `profile.rs` has schema 1 profiles, inheritance, validation, a Windows answer file with a reviewed fixture, and Ventoy attach/detach, exposed in the CLI. The desktop has an editor and Drive page attach/detach. Open: schema migrations (only one version exists), offline VM installation evidence.

0.5 (partial): profile schema 2 adds Debian, Ubuntu and Fedora targets. CI (`linux-install`) installs Debian 13, Ubuntu 26.04 and Fedora 45 with a `de` profile, checks the results, and checks that unmodified files leave a blank disk untouched. A `ventoy` job boots a virtual Ventoy stick prepared by the CLI (Debian; legacy BIOS and UEFI). Not covered: Secure Boot, desktop editions, real hardware.

## Implemented in source

- `crates/core/src/lib.rs`: regular file checks, cancellable bounded-memory SHA-256 stream with progress, optional reference comparison, modification checks and header hints.
- `crates/core/src/devices.rs`, `inventory.ps1`: OS inventories → shared serde tree → system-first classification. Linux needs modern lsblk. Windows uses read-only Storage queries. No invented sample devices or fallback inventory.
- `crates/core/src/disk.rs`: read/seek backend, bounded sectors and basic primary MBR parsing, shared by memory fixtures and flat files.
- `crates/desktop/src/main.rs`, `jobs.rs`: egui/wgpu, upstream PNG, prototype palette, device size strips, image picker and drop queue, progress, cancellation, duplicate digests, theme persistence and session events. Framework fonts, not the prototype's font stack.
- `crates/cli/src/main.rs`: schema-1 JSON contract. `crates/*/tests`: generated fixtures and subprocess tests. `.github/workflows/native.yml`: Windows and Linux builds, prerelease on version tags.

## Experimental and open

Provider compatibility, rendering, scaling, accessibility, performance and cancellation latency need evidence. Inventory commands have no built-in timeout or output cap yet. A stale snapshot is possible until Refresh. Inventory errors may be generic. Missing transport is not evidence a disk is internal. Child rows are not always partitions. Windows inventory does not resolve filesystem types. No hostile-path guarantee. No GPT validation. GUI history uses basenames; identical names need stronger differentiation. No persisted catalog or migration. Never infer physical write eligibility.

## Context

Prototype baseline: https://github.com/datakid/bootloom/tree/84edd4781f64b069c1c9f71b22c1225492739d61 . Its browser storage (`bl.*`), profile demos and simulated operations remain separate. This tree contains only native sources and documentation, including the original design text. No public deployment or release URL.

`windows-setup` installs Windows 11 IoT Enterprise LTSC 2024 (evaluation) from a virtual Ventoy stick and checks profile values and an untouched populated disk.

`windows-app` clicks through the desktop app on a Windows runner without a graphics card: add an image, attach a profile, save a new profile.

The disk inventory stops after 30 s. `fuzz` ran four parser targets (image markers, MBR, inventory, profiles) for five minutes each with no crash; it also runs weekly. CI builds a CycloneDX dependency list for Windows and Linux.

Measured on GitHub runners with a 2 GiB file of zeros, one run, so indicative only:

| | inspect | verified copy |
|---|---|---|
| Linux | 2.2 s | 9.0 s |
| Windows | 1.5 s | 34.2 s |

Linux inspect peak memory was about 4 MB. On Windows, a plain 2 GiB copy with flush took 14.3 s against 25.8 s for the verified copy, so writing accounts for about half and read-back for most of the rest. Timings varied widely between runs (Linux copy 9 to 17 s).

`reproduce` built twice on one runner and got identical app and CLI files on Windows and Linux; builds on different machines or paths are not compared. Downloads include `THIRD-PARTY-NOTICES.txt`; some packages publish no license file, so their text is still missing.

License: GPL-3.0-only. Disk writing: owner approved starting on 2026-12-30; design written, not independently reviewed, nothing implemented.

Copy speed: the owner found a USB copy far too slow. alpha.8 reserves the file size on Windows, writes 4 MiB chunks alongside hashing and makes read-back optional. Not yet measured on a USB stick.
Disk writing stage 1: refusal rules, five-minute plan, typed confirmation, padded write and read-back with fault tests, in memory only.
Disk writing stage 2 (partial): Linux device facts and refusals in `crates/broker`; writes are limited to QEMU virtual hardware. Not yet run in a virtual machine.
