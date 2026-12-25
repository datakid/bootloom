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
        copy_verified(&source, to.path(), Some(&wrong), &go, |_, _| {}),
        Err(Error::Mismatch)
    ));
    assert_eq!(std::fs::read_dir(to.path()).unwrap().count(), 0);
    let made = copy_verified(&source, to.path(), None, &go, |_, _| {}).unwrap();
    assert_eq!(std::fs::read(made).unwrap(), b"data");
    assert!(matches!(
        copy_verified(&source, to.path(), None, &go, |_, _| {}),
        Err(Error::Exists)
    ));
}
