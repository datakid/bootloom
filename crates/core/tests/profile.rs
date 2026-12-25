use bootloom_core::profile::{attach, windows_answer, Set};
use bootloom_core::ventoy::{scan, set_template};
use std::{fs, path::Path};

fn example() -> Set {
    Set::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/profiles.json")).unwrap()
}

#[test]
fn answer_matches_the_reviewed_fixture() {
    let xml = windows_answer(&example().resolve("cairo-lab").unwrap()).unwrap();
    assert_eq!(
        xml,
        include_str!("fixtures/cairo-lab.xml").replace("\r\n", "\n")
    );
    assert!(!xml.contains("DiskConfiguration") && !xml.contains("Password"));
}

#[test]
fn rejects_cycles_secrets_and_bad_values() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("p.json");
    for profiles in [
        r#"[{"name":"a","extends":"b"},{"name":"b","extends":"a"}]"#,
        r#"[{"name":"a","password":"x"}]"#,
        r#"[{"name":"a","computer_name":"<x>"}]"#,
        r#"[{"name":"../a"}]"#,
        r#"[{"name":"a","extends":"missing"}]"#,
    ] {
        fs::write(&file, format!(r#"{{"schema":1,"profiles":{profiles}}}"#)).unwrap();
        assert!(Set::load(&file).is_err(), "{profiles}");
    }
}

#[test]
fn attaches_beside_existing_templates_and_detaches() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    fs::create_dir_all(root.join("ventoy")).unwrap();
    fs::write(root.join("win.iso"), b"x").unwrap();
    fs::write(root.join("ventoy/mine.xml"), b"x").unwrap();
    let old =
        r#"{"auto_install":[{"image":"/win.iso","template":"/ventoy/mine.xml","timeout":5}]}"#;
    fs::write(root.join("ventoy/ventoy.json"), old).unwrap();
    let profile = example().resolve("base").unwrap();
    let path = attach(root, "/win.iso", &profile).unwrap();
    attach(root, "/win.iso", &profile).unwrap();
    let text = fs::read_to_string(root.join("ventoy/ventoy.json")).unwrap();
    assert_eq!(text.matches(&path).count(), 1);
    assert!(text.contains("mine.xml") && text.contains("timeout"));
    assert!(scan(root).unwrap().warnings.is_empty());
    set_template(root, "/win.iso", &path, false).unwrap();
    let text = fs::read_to_string(root.join("ventoy/ventoy.json")).unwrap();
    assert!(!text.contains(&path) && text.contains("mine.xml"));
}
