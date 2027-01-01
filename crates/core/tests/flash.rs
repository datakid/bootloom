use bootloom_core::flash::{
    refusals, Identity, Image, Medium, Plan, Stage, Stop, Target, LIFETIME,
};
use sha2::{Digest, Sha256};
use std::io::{self, Cursor, Read, Seek, SeekFrom, Write};
use std::sync::atomic::AtomicBool;
use std::time::Duration;

#[derive(Default)]
struct Disk {
    data: Cursor<Vec<u8>>,
    fail_after: Option<u64>,
    flip: bool,
    fail_commit: bool,
    writes: usize,
}

impl Read for Disk {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        self.data.read(out)
    }
}

impl Seek for Disk {
    fn seek(&mut self, to: SeekFrom) -> io::Result<u64> {
        self.data.seek(to)
    }
}

impl Write for Disk {
    fn write(&mut self, input: &[u8]) -> io::Result<usize> {
        if self
            .fail_after
            .is_some_and(|limit| self.data.position() >= limit)
        {
            return Err(io::Error::other("removed"));
        }
        self.writes += 1;
        self.data.write(&input[..input.len().min(1 << 20)])
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl Medium for Disk {
    fn commit(&mut self) -> io::Result<()> {
        if self.flip {
            self.data.get_mut()[100] ^= 1;
        }
        if self.fail_commit {
            return Err(io::Error::other("flush failed"));
        }
        Ok(())
    }
}

fn source() -> Vec<u8> {
    (0..5 * 1024 * 1024 + 700u32)
        .map(|i| (i % 251) as u8)
        .collect()
}

fn image() -> Image {
    Image {
        bytes: source().len() as u64,
        sha256: format!("{:x}", Sha256::digest(source())),
        bootable: true,
    }
}

fn target() -> Target {
    Target {
        identity: Identity {
            bus: "usb".into(),
            vendor: "Acme".into(),
            product: "Stick".into(),
            serial: Some("123".into()),
            bytes: 16 << 30,
        },
        removable: Some(true),
        protected: Some(false),
        read_only: Some(false),
        holds_source: Some(false),
    }
}

fn run(disk: &mut Disk, input: Vec<u8>, cancelled: bool) -> (Result<(), Stop>, Vec<Stage>) {
    let now = target();
    let all = [now.identity.clone()];
    let plan = Plan::new(&now, &all, image()).unwrap();
    let typed = plan.confirmation();
    let mut stages = Vec::new();
    let result = plan.execute(
        Duration::ZERO,
        &typed,
        &now,
        &all,
        &mut input.as_slice(),
        disk,
        &AtomicBool::new(cancelled),
        |s| {
            stages.push(s);
            Ok(())
        },
    );
    (result, stages)
}

#[test]
fn writes_pads_and_verifies() {
    let mut disk = Disk::default();
    let (result, stages) = run(&mut disk, source(), false);
    result.unwrap();
    assert_eq!(stages, [Stage::Started, Stage::Written, Stage::Verified]);
    let written = disk.data.into_inner();
    assert_eq!(written.len() % 4096, 0);
    assert_eq!(&written[..source().len()], source());
}

#[test]
fn every_failure_marks_the_disk_incomplete() {
    let mut longer = source();
    longer.push(0);
    let mut changed = source();
    changed[9] ^= 1;
    let cases = [
        (
            Disk {
                fail_after: Some(2 << 20),
                ..Disk::default()
            },
            source(),
            false,
        ),
        (
            Disk {
                fail_commit: true,
                ..Disk::default()
            },
            source(),
            false,
        ),
        (
            Disk {
                flip: true,
                ..Disk::default()
            },
            source(),
            false,
        ),
        (Disk::default(), source()[..1000].to_vec(), false),
        (Disk::default(), longer, false),
        (Disk::default(), changed, false),
        (Disk::default(), source(), true),
    ];
    for (mut disk, input, cancelled) in cases {
        let (result, stages) = run(&mut disk, input, cancelled);
        assert!(result.is_err());
        assert_eq!(stages.last(), Some(&Stage::Incomplete));
        assert!(!stages.contains(&Stage::Verified));
    }
}

#[test]
fn refuses_when_a_fact_is_wrong_or_unknown() {
    let good = target();
    let all = [good.identity.clone()];
    assert!(refusals(&good, &all, &image()).is_empty());
    let changes: [fn(&mut Target); 8] = [
        |t| t.identity.bus = "nvme".into(),
        |t| t.removable = None,
        |t| t.protected = None,
        |t| t.protected = Some(true),
        |t| t.read_only = None,
        |t| t.holds_source = Some(true),
        |t| t.identity.serial = Some("  ".into()),
        |t| t.identity.bytes = 10,
    ];
    for change in changes {
        let mut bad = target();
        change(&mut bad);
        assert!(!refusals(&bad, std::slice::from_ref(&bad.identity), &image()).is_empty());
    }
    let twins = [good.identity.clone(), good.identity.clone()];
    assert!(!refusals(&good, &twins, &image()).is_empty());
    assert!(!refusals(&good, &[], &image()).is_empty());
}

#[test]
fn nothing_is_written_after_a_swap_expiry_typo_or_journal_failure() {
    let old = target();
    let mut swapped = target();
    swapped.identity.serial = Some("999".into());
    for (age, typed, now, journal_ok) in [
        (Duration::ZERO, None, &swapped, true),
        (LIFETIME + Duration::from_secs(1), None, &old, true),
        (Duration::ZERO, Some("E:"), &old, true),
        (Duration::ZERO, None, &old, false),
    ] {
        let plan = Plan::new(&old, std::slice::from_ref(&old.identity), image()).unwrap();
        let typed = typed.map_or_else(|| plan.confirmation(), String::from);
        let mut disk = Disk::default();
        let result = plan.execute(
            age,
            &typed,
            now,
            std::slice::from_ref(&now.identity),
            &mut source().as_slice(),
            &mut disk,
            &AtomicBool::new(false),
            |_| {
                if journal_ok {
                    Ok(())
                } else {
                    Err(io::Error::other("journal"))
                }
            },
        );
        assert!(result.is_err());
        assert_eq!(disk.writes, 0);
    }
}
