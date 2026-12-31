use bootloom_core::{copy::copy_verified, Error};
use std::sync::atomic::AtomicBool;

#[test]
fn copies_once_and_never_overwrites_or_leaves_partials() {
    let from = tempfile::tempdir().unwrap();
    let to = tempfile::tempdir().unwrap();
    let source = from.path().join("a.iso");
    std::fs::write(&source, b"data").unwrap();
    let go = AtomicBool::new(false);
    let wrong = "0".repeat(64);
    assert!(matches!(
        copy_verified(&source, to.path(), Some(&wrong), true, &go, |_, _| {}),
        Err(Error::Mismatch)
    ));
    assert_eq!(std::fs::read_dir(to.path()).unwrap().count(), 0);
    let made = copy_verified(&source, to.path(), None, true, &go, |_, _| {}).unwrap();
    assert_eq!(std::fs::read(made).unwrap(), b"data");
    assert!(matches!(
        copy_verified(&source, to.path(), None, true, &go, |_, _| {}),
        Err(Error::Exists)
    ));
}

#[test]
fn copies_large_files_with_and_without_verification() {
    let from = tempfile::tempdir().unwrap();
    let source = from.path().join("big.iso");
    let data: Vec<u8> = (0..9 * 1024 * 1024 + 7u32)
        .map(|i| (i % 251) as u8)
        .collect();
    std::fs::write(&source, &data).unwrap();
    for verify in [true, false] {
        let to = tempfile::tempdir().unwrap();
        let mut last = (0, 0);
        let go = AtomicBool::new(false);
        let made =
            copy_verified(&source, to.path(), None, verify, &go, |d, t| last = (d, t)).unwrap();
        assert_eq!(std::fs::read(made).unwrap(), data);
        assert_eq!(last.0, last.1);
        assert_eq!(last.1, data.len() as u64 * if verify { 2 } else { 1 });
    }
}
