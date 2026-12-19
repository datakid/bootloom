use bootloom_core::{inspect, reference, Error};
use std::io::Write;
use std::sync::atomic::{AtomicBool, Ordering};
use tempfile::NamedTempFile;

const ABC: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";

fn fixture(bytes: &[u8]) -> NamedTempFile {
    let mut file = NamedTempFile::new().unwrap();
    file.write_all(bytes).unwrap();
    file.flush().unwrap();
    file
}

#[test]
fn digest_states_are_distinct_and_input_is_unchanged() {
    let file = fixture(b"abc");
    let cancel = AtomicBool::new(false);
    let uppercase = ABC.to_uppercase();
    let wrong = "0".repeat(64);
    for (input, expected) in [
        (None, None),
        (Some(uppercase.as_str()), Some(true)),
        (Some(wrong.as_str()), Some(false)),
    ] {
        let result = inspect(file.path(), input, &cancel, |_, _| {}).unwrap();
        assert_eq!(result.sha256, ABC);
        assert_eq!(result.matches_reference, expected);
        assert_eq!(result.iso_volume, None);
    }
    assert_eq!(std::fs::read(file.path()).unwrap(), b"abc");
}

#[test]
fn reject_malformed_references() {
    for text in ["", "abc", &"f".repeat(65), &"z".repeat(64), &"ø".repeat(32)] {
        assert!(matches!(reference(text), Err(Error::InvalidDigest)));
    }
}

#[test]
fn detects_hybrid_headers_and_sanitizes_label() {
    let mut data = vec![0; 20 * 2048];
    data[510..512].copy_from_slice(&[85, 170]);
    data[512..520].copy_from_slice(b"EFI PART");
    let start = 16 * 2048;
    data[start..start + 7].copy_from_slice(b"\x01CD001\x01");
    data[start + 40..start + 45].copy_from_slice(b"AB\nCD");
    let boot = start + 2048;
    data[boot..boot + 30].copy_from_slice(b"\x00CD001\x01EL TORITO SPECIFICATION");
    data[boot + 2049..boot + 2054].copy_from_slice(b"NSR03");
    let file = fixture(&data);
    let r = inspect(file.path(), None, &AtomicBool::new(false), |_, _| {}).unwrap();
    assert_eq!(r.iso_volume.as_deref(), Some("AB CD"));
    assert!(r.udf_marker && r.el_torito_header && r.mbr_signature && r.gpt_signature);
}

#[test]
fn cancelled_stream_has_no_success_report() {
    let file = fixture(&vec![1; 2_000_000]);
    let cancel = AtomicBool::new(false);
    let mut seen = Vec::new();
    let outcome = inspect(file.path(), None, &cancel, |done, total| {
        assert_eq!(total, 2_000_000);
        seen.push(done);
        if done > 0 {
            cancel.store(true, Ordering::Relaxed);
        }
    });
    assert!(matches!(outcome, Err(Error::Cancelled)));
    assert_eq!(seen, [0, 1_048_576]);
}

#[test]
fn detects_growth_without_chasing_new_data() {
    let mut file = fixture(b"abc");
    let path = file.path().to_owned();
    let out = inspect(&path, None, &AtomicBool::new(false), |n, _| {
        if n == 0 {
            file.write_all(b"d").unwrap();
        }
    });
    assert!(matches!(out, Err(Error::Changed)));
}

#[test]
fn rejects_empty_files_and_directories() {
    let dir = tempfile::tempdir().unwrap();
    let file = fixture(&[]);
    for path in [dir.path(), file.path()] {
        let result = inspect(path, None, &AtomicBool::new(false), |_, _| {});
        assert!(matches!(result, Err(Error::InvalidFile)));
    }
}

#[cfg(unix)]
#[test]
fn rejects_symbolic_links() {
    let dir = tempfile::tempdir().unwrap();
    let link = dir.path().join("image.iso");
    let file = fixture(b"abc");
    std::os::unix::fs::symlink(file.path(), &link).unwrap();
    let result = inspect(&link, None, &AtomicBool::new(false), |_, _| {});
    assert!(matches!(result, Err(Error::InvalidFile)));
}
