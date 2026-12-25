use bootloom_core::{inspect, library::Library, Error};
use std::sync::atomic::AtomicBool;

#[test]
fn persists_locations_and_reports_missing_ones() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("library.db");
    let (a, b) = (dir.path().join("a.iso"), dir.path().join("b.iso"));
    std::fs::write(&a, b"data").unwrap();
    std::fs::write(&b, b"data").unwrap();
    let report = inspect(&a, None, &AtomicBool::new(false), |_, _| {}).unwrap();
    let mut library = Library::open(&file).unwrap();
    library.add(&a, &report).unwrap();
    library.add(&b, &report).unwrap();
    drop(library);
    std::fs::remove_file(&b).unwrap();
    let mut library = Library::open(&file).unwrap();
    let entries = library.list().unwrap();
    assert_eq!(entries.len(), 1);
    let present: Vec<_> = entries[0].locations.iter().map(|l| l.present).collect();
    assert_eq!(present, [true, false]);
    library.forget(&report.sha256).unwrap();
    assert!(library.list().unwrap().is_empty());
}

#[test]
fn leaves_corrupt_and_newer_databases_alone() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("library.db");
    std::fs::write(&file, [7; 200]).unwrap();
    assert!(Library::open(&file).is_err());
    assert_eq!(std::fs::read(&file).unwrap(), [7; 200]);
    let newer = dir.path().join("newer.db");
    rusqlite::Connection::open(&newer)
        .unwrap()
        .execute_batch("PRAGMA user_version = 9;")
        .unwrap();
    assert!(matches!(Library::open(&newer), Err(Error::Schema(9))));
}
