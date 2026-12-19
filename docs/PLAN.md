# Bootloom engineering plan and definition of done

Use the original [Bootloom.md](Bootloom.md) as requirements input. This file controls implementation order. Each gate requires evidence from the exact commit; none is signed off at handoff. Stop at the first failing gate. Fix the cause or narrow the advertised capability, never remove a failing assertion.

## G0 — Make this checkout reproducible (next agent)

1. Work on a native branch. Record `rustc -Vv`, `cargo -V`, OS and revision. Bootstrap as in README. Review dependencies and commit Cargo.lock and formatting separately from behavior changes. Verify the upstream PNG decodes at 256×256. Check normal-user discovery on Windows x64 and Ubuntu x64. Fix compiler errors and clippy diagnostics rather than adding blanket allowances.
2. Run the following from a clean checkout on both platforms:

```sh
cargo fmt --all -- --check
cargo check --locked --workspace --all-targets
cargo test --locked --workspace
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo build --locked --workspace --release
git diff --exit-code
```

3. Require `source`, `build (windows-latest)` and `build (ubuntu-latest)` from Native gates in repository branch protection. Confirm both executable files exist in each artifact and the inventory smoke step succeeded without leaking host paths. Archive logs, not user device names. No releases from bootstrap jobs. G0 passes only on a green rerun with a committed lockfile and no unreviewed diff.

## G1 — Read-only alpha exit

| Area | Evidence required before sign-off |
|---|---|
| File inspection | Known SHA-256 vectors, malformed and mismatched references, exact final chunk and multiple chunks, truncated headers, non-ASCII names, interrupted reads, mutation and cancellation. Compare a real ISO to `Get-FileHash` or `sha256sum`. Input bytes identical before/after. |
| Inventory | Capture sanitized real fixtures on both OSes: none attached, USB SSD, system disk, nested OS volume, unavailable provider and unplug during scan. Compare rows and sizes to Disk Management or lsblk. Add subprocess deadline, bounded output, error and retry tests. Missing data must never become an invented disk. |
| Virtual media | Existing bounds, overlap and unsupported-layout tests pass. Add short-read and malformed-table property tests; fuzz untrusted parsers with a bounded memory budget. Reject unsupported formats explicitly. GPT requires separate CRC, range and redundancy fixtures. |
| Desktop | Launch as non-admin, verify logo, keyboard navigation, theme restart, 100/150/200% DPI, dark/light/system, multi-drop, duplicate names, wrong digest, queue limit, cancel then next job, provider failure, close during hash. Confirm no stuck progress or stale success. Add deterministic queue state tests before closing this gate. |
| Safety | Review all I/O and subprocess call sites. Trace a complete run in an isolated lab; no write handles to input media, no elevation, no network requirement. Only explicit UI preferences and normal OS/framework state may persist. Redact private names from evidence. |
| Performance | Record release build startup, idle CPU, RSS, throughput and cancellation latency on named hardware. Compare 1 and 8 GiB inputs to check memory stays bounded; initial budget: <32 MiB incremental peak RSS between runs, cancellation within 1 second on responsive local storage. Document exceptions, do not invent numbers. |

G1 definition: G0 plus every row evidenced on both platforms, safety reviewer approval, no open data-loss, crash, false-verification or UI-blocking defects. Until then this is source for development, not a user download.

## After G1 — one independently useful milestone per change set

1. **0.2 · Library.** Versioned SQLite metadata outside source media, digest identity separate from locations, revalidation of stale paths, move/relink and missing-volume states, opt-in persistence. Test restart, rollback from failed migration, duplicate locations and corrupted DB recovery. Transfers only to scratch directories first: temp sibling, digest readback, atomic commit, no silent overwrite, cancellation/disk-full/unplug recovery. Measure before changing concurrency.
2. **0.3 · Existing Ventoy.** Read-only detector and compatibility matrix first. Preserve unknown JSON, refuse unsupported versions. Round-trip real sanitized fixtures, prove backup/restore and interrupted update recovery on disposable virtual volumes. Review upstream licenses and distribution rights. No bootloader installation implied.
3. **0.4 · Profiles.** Versioned engine-neutral model, schema migrations, validation, template inheritance cycle checks, per-image associations, no credentials in metadata. Golden XML fixtures and offline VM installation evidence for multiple profiles sharing one ISO. Never promote browser demo XML to production.
4. **0.5 onward.** Linux profiles and persistence, VM boot harness, engine adapters, provisioning, single-image workflows, catalog and packaging in separate reviewed increments. Track BIOS/UEFI, architecture and Secure Boot results separately. No compatibility claim without a recorded test. Follow remaining proposal milestones only after safety and license review.

## Physical-write gate — closed

No physical mutation in this branch. Any future proposal requires an independent design review, least-privilege broker, explicit capability negotiation, stable device identity bound to an opened handle, complete system/boot ancestry exclusion, immediate revalidation, fail-closed ambiguity handling, dry-run diff, unmistakable confirmation, journal and documented recovery. Prove target swap, identical drives, stale identity, removal, power loss and partial writes on disposable virtual media. Require separate human approval for a sacrificial hardware lab. GUI checks and disk numbers are never authorization. No real hardware writes in ordinary CI.

## Definition of done for every PR

- Name requirement, non-goals, touched trust boundaries and failure behavior. Add a regression test that would fail on the previous behavior. Preserve existing tests and data. No inert UI controls or simulated success.
- G0 clean on both OSes; applicable milestone checks attached. Document new dependencies, license effects, schema version and rollback, accessibility, resource changes and residual risks. No secrets or user paths in fixtures.
- Update README, CURRENT_STATE and relevant decisions. Record evidence as `commit | OS | toolchain | command/scenario | expected | actual | artifact | reviewer`. An unchecked item is not done.
- Before distribution: independent safety and dependency audit, chosen license and notices, SBOM, checksums, signing, reproducibility report, support matrix and tested recovery documentation. CI artifacts are not releases.
