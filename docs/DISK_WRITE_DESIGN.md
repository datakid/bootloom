# Disk writing: design for review

Status: the owner approved starting this work on 2026-12-30. No independent design review has happened. Physical writing is not implemented and stays disabled. Stage 1 is in `crates/core/src/flash.rs` with tests in `crates/core/tests/flash.rs`; nothing in the app or CLI calls it, and nothing implements its `Medium` trait for a device.

Stage 2 has begun in `crates/broker` (Linux): it reads disk facts from `/sys` and `/proc`, applies the refusal rules to the opened device, and refuses to write anything except a QEMU virtual disk inside a QEMU machine. It is not shipped in downloads. Still to do: a virtual-machine write and boot test, unmounting, the narrow plan-only interface, and Windows.

## First operation

Write one verified hybrid ISO to one removable USB disk, then read it back. No partitioning, formatting or bootloader editing. Ventoy installation is a later, separate operation.

## Stages

| Stage | Target | Exit |
|---|---|---|
| 1 | image files only | plan and write engine with fault-injection tests |
| 2 | disposable virtual disks in CI | broker, identity and refusal tests; the written disk boots |
| 3 | sacrificial hardware | only after independent review and a second owner approval |

## Parts

- **Plan** (unprivileged, dry run): source digest and size, target identity and size, bytes to be destroyed. Saved with a random plan ID that expires.
- **Broker** (the only privileged process): accepts one plan, no paths or commands. Opens the target itself, locks and unmounts it, and checks identity on the opened handle.
- **Writer:** streams the image, flushes, reads back, compares. A journal records started, written and verified.

## Refusal rules

Refuse if any of these is true or cannot be determined:

- not removable USB; holds the system, boot, swap or running program, directly or through a parent volume
- identity (bus, vendor, product, serial, size) differs from the plan
- two disks share that identity, or there is no serial number
- target smaller than the image, read-only, or the source lives on the target
- image has no MBR or GPT boot structure, or its digest changed

## Confirmation

The person types the disk's model and size. Disk numbers and drive letters are never accepted as authorisation.

## Failure and recovery

After removal, power loss or a short write the disk is reported as incomplete and unusable until written again. Nothing is resumed. Recovery is repartitioning the stick with the operating system's own tool.

## Required tests before stage 3

Target swap, two identical disks, stale plan, removal mid-write, power loss (killed broker), partial and failed writes, full source, every refusal rule.

## Questions for the reviewer

1. Is a serial number requirement enough where cheap sticks reuse serials?
2. Windows: named pipe with elevation per operation, or an installed service?
3. Is clearing a stale backup GPT at the end of the disk needed, and safe?
