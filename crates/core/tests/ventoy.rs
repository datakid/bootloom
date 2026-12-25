use bootloom_core::ventoy::{scan, set_alias};
use std::fs;

#[test]
fn renames_with_backup_and_keeps_unknown_settings() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    fs::create_dir_all(root.join("ISO")).unwrap();
    fs::create_dir_all(root.join("ventoy")).unwrap();
    fs::write(root.join("ISO/a.iso"), b"x").unwrap();
    let old = r#"{"zz_future":{"b":1,"a":2},"menu_alias":[{"image":"/gone.iso","alias":"G"}]}"#;
    fs::write(root.join("ventoy/ventoy.json"), old).unwrap();
    set_alias(root, "/ISO/a.iso", "Alpha").unwrap();
    let drive = scan(root).unwrap();
    assert_eq!(drive.images[0].alias.as_deref(), Some("Alpha"));
    assert_eq!(drive.sections, ["zz_future", "menu_alias"]);
    assert!(drive.warnings.iter().any(|w| w.contains("/gone.iso")));
    assert_eq!(
        fs::read_to_string(root.join("ventoy/ventoy.json.bak-1")).unwrap(),
        old
    );
}

#[test]
fn refuses_to_touch_a_broken_config() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    fs::create_dir_all(root.join("ventoy")).unwrap();
    fs::write(root.join("a.iso"), b"x").unwrap();
    fs::write(root.join("ventoy/ventoy.json"), "{broken").unwrap();
    assert!(set_alias(root, "/a.iso", "A").is_err());
    assert_eq!(
        fs::read_to_string(root.join("ventoy/ventoy.json")).unwrap(),
        "{broken"
    );
    assert_eq!(scan(root).unwrap().warnings.len(), 1);
}
