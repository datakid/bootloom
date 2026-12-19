use std::process::Command;

fn cli() -> Command {
    Command::new(env!("CARGO_BIN_EXE_bootloom-cli"))
}

#[test]
fn inspect_contract() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml");
    let result = cli().args(["inspect", path]).output().unwrap();
    assert!(result.status.success());
    let report: serde_json::Value = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(report["schema"], 1);
    let hash = report["data"]["sha256"].as_str().unwrap();
    assert_eq!(hash.len(), 64);
    for (digest, code) in [(hash, 0), (&"0".repeat(64), 3), ("bad", 1)] {
        let result = cli()
            .args(["inspect", path, "--sha256", digest])
            .output()
            .unwrap();
        assert_eq!(result.status.code(), Some(code));
        if code == 1 {
            assert!(result.stdout.is_empty());
            assert!(!result.stderr.is_empty());
        }
    }
}

#[test]
fn no_provisioning_command() {
    for verb in ["write", "format", "erase", "install"] {
        let result = cli().arg(verb).output().unwrap();
        assert_eq!(result.status.code(), Some(2));
    }
}
