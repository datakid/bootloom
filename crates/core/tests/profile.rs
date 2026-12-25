use bootloom_core::profile::{answer, attach, Set};
use bootloom_core::ventoy::{scan, set_template};
use std::{fs, path::Path};

fn example() -> Set {
    Set::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/profiles.json")).unwrap()
}

#[test]
fn answer_matches_the_reviewed_fixture() {
    let xml = answer(&example().resolve("cairo-lab").unwrap()).unwrap();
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
    let mut changed = profile.clone();
    changed.time_zone = Some("GMT Standard Time".into());
    attach(root, "/win.iso", &changed).unwrap();
    let script = root.join(path.trim_start_matches('/'));
    assert!(fs::read_to_string(&script).unwrap().contains("GMT"));
    assert!(script.with_extension("xml.bak-1").is_file());
    set_template(root, "/win.iso", &path, false).unwrap();
    let text = fs::read_to_string(root.join("ventoy/ventoy.json")).unwrap();
    assert!(!text.contains(&path) && text.contains("mine.xml"));
}

#[test]
fn saves_renames_and_protects_parents() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("profiles.json");
    let mut set = example();
    assert!(set.remove("base").is_err());
    assert!(set.rename("base", "Cairo-Lab").is_err());
    set.rename("base", "common").unwrap();
    set.save(&file).unwrap();
    set.save(&file).unwrap();
    assert_eq!(Set::load(&file).unwrap(), set);
    set.profiles[0].computer_name = Some("<bad>".into());
    assert!(set.save(&file).is_err());
    assert_ne!(Set::load(&file).unwrap(), set);
}

#[test]
fn linux_answers_leave_disks_and_accounts_to_the_installer() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("p.json");
    for (target, start) in [
        ("debian", "#_preseed"),
        ("ubuntu", "#cloud-config"),
        ("fedora", "graphical"),
    ] {
        fs::write(&file, format!(r#"{{"schema":2,"profiles":[{{"name":"a","target":"{target}","locale":"en-US","keyboard":"no","time_zone":"Africa/Cairo"}}]}}"#)).unwrap();
        let text = answer(&Set::load(&file).unwrap().resolve("a").unwrap()).unwrap();
        assert!(text.starts_with(start) && text.contains("en_US.UTF-8"));
        for word in ["partman", "clearpart", "autopart", "storage", "password"] {
            assert!(!text.contains(word), "{target} {word}");
        }
        assert_eq!(target == "ubuntu", text.contains("- \"*\""));
    }
    fs::write(&file, r#"{"schema":2,"profiles":[{"name":"w","target":"windows"},{"name":"d","target":"debian","extends":"w"}]}"#).unwrap();
    assert!(Set::load(&file).is_err());
}
