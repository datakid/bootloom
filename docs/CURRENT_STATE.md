# Current state · 0.1.0-alpha.1 source

**Verification: not run.** Authoring environment has file tools but no Rust toolchain, native window system or physical device test lab. No Cargo.lock was fabricated. First owner: complete G0 in [PLAN.md](PLAN.md). Do not call this a passing build or mark Phase 1 done yet.

## Implemented in source

- `crates/core/src/lib.rs`: regular file checks, cancellable bounded-memory SHA-256 stream with progress, optional reference comparison, modification checks and header hints.
- `crates/core/src/devices.rs`, `inventory.ps1`: OS inventories → shared serde tree → system-first classification. Linux needs modern lsblk. Windows uses read-only Storage queries. No invented sample devices or fallback inventory.
- `crates/core/src/disk.rs`: read/seek backend, bounded sectors and basic primary MBR parsing, shared by memory fixtures and flat files.
- `crates/desktop/src/main.rs`, `jobs.rs`: egui/wgpu, upstream PNG, prototype palette, device size strips, image picker and drop queue, progress, cancellation, duplicate digests, theme persistence and session events. Framework fonts, not the prototype's font stack.
- `crates/cli/src/main.rs`: schema-1 JSON contract. `crates/*/tests`: generated fixtures and subprocess tests. `.github/workflows/native.yml`: independent source and native build jobs, no publishing.

## Experimental and open

Provider compatibility, rendering, scaling, accessibility, performance and cancellation latency need evidence. Inventory commands have no built-in timeout or output cap yet. A stale snapshot is possible until Refresh. Inventory errors may be generic. Missing transport is not evidence a disk is internal. Child rows are not always partitions. Windows inventory does not resolve filesystem types. No hostile-path guarantee. No GPT validation. GUI history uses basenames; identical names need stronger differentiation. No persisted catalog or migration. Never infer physical write eligibility.

## Context

Prototype baseline: https://github.com/datakid/bootloom/tree/84edd4781f64b069c1c9f71b22c1225492739d61 . Its browser storage (`bl.*`), profile demos and simulated operations remain separate. This tree contains only native sources and documentation, including the original design text. No public deployment or release URL.
