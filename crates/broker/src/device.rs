use bootloom_core::flash::{Identity, Target};
use std::collections::HashSet;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

pub struct System {
    pub sys: PathBuf,
    pub proc: PathBuf,
}

fn text(path: PathBuf) -> Option<String> {
    fs::read_to_string(path).ok().map(|v| v.trim().to_owned())
}

fn parts(disk: &Path) -> io::Result<Vec<PathBuf>> {
    let mut found = vec![disk.to_owned()];
    for entry in fs::read_dir(disk)? {
        let path = entry?.path();
        if path.join("partition").is_file() {
            found.push(path);
        }
    }
    Ok(found)
}

fn identity(disk: &Path) -> Option<Identity> {
    let bytes = text(disk.join("size"))?
        .parse::<u64>()
        .ok()?
        .checked_mul(512)?;
    let usb = disk.ancestors().find(|dir| dir.join("idVendor").is_file());
    let field = |name: &str| usb.and_then(|dir| text(dir.join(name)));
    Some(Identity {
        bus: if usb.is_some() { "usb" } else { "other" }.into(),
        vendor: field("manufacturer")
            .or_else(|| field("idVendor"))
            .unwrap_or_default(),
        product: field("product")
            .or_else(|| field("idProduct"))
            .unwrap_or_default(),
        serial: field("serial"),
        bytes,
    })
}

impl System {
    fn disk(&self, number: &str) -> io::Result<PathBuf> {
        let disk = fs::canonicalize(self.sys.join("dev/block").join(number))?;
        if disk.join("partition").exists() {
            return Err(io::Error::other("this is a partition; name the whole disk"));
        }
        Ok(disk)
    }

    fn used(&self, disk: &Path) -> Option<bool> {
        let parts = parts(disk).ok()?;
        let mut numbers = HashSet::new();
        let mut names = HashSet::new();
        for part in &parts {
            numbers.insert(text(part.join("dev"))?);
            names.insert(part.file_name()?.to_str()?.to_owned());
            if fs::read_dir(part.join("holders")).ok()?.next().is_some() {
                return Some(true);
            }
        }
        let ours = |source: &str| {
            source.starts_with("/dev/") && {
                let real = fs::canonicalize(source).unwrap_or_else(|_| source.into());
                real.file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(|n| names.contains(n))
            }
        };
        let mounts = fs::read_to_string(self.proc.join("self/mountinfo")).ok()?;
        let swaps = fs::read_to_string(self.proc.join("swaps")).ok()?;
        let mounted = mounts.lines().any(|line| {
            let number = line.split_whitespace().nth(2);
            let source = line
                .split_once(" - ")
                .and_then(|(_, rest)| rest.split_whitespace().nth(1));
            number.is_some_and(|n| numbers.contains(n)) || source.is_some_and(ours)
        });
        let swapping = swaps
            .lines()
            .skip(1)
            .any(|line| line.split_whitespace().next().is_some_and(ours));
        Some(mounted || swapping)
    }

    fn holds(&self, disk: &Path, source: &str) -> Option<bool> {
        let numbers: Option<Vec<_>> = parts(disk)
            .ok()?
            .iter()
            .map(|p| text(p.join("dev")))
            .collect();
        if source.starts_with("0:") {
            let mounts = fs::read_to_string(self.proc.join("self/mountinfo")).ok()?;
            let line = mounts
                .lines()
                .find(|l| l.split_whitespace().nth(2) == Some(source))?;
            let kind = line.split_once(" - ")?.1.split_whitespace().next()?;
            return ["tmpfs", "ramfs", "rootfs"]
                .contains(&kind)
                .then_some(false);
        }
        Some(numbers?.iter().any(|n| n == source))
    }

    pub fn target(&self, number: &str, source: &str) -> io::Result<Target> {
        let disk = self.disk(number)?;
        Ok(Target {
            identity: identity(&disk)
                .ok_or_else(|| io::Error::other("cannot identify the disk"))?,
            removable: text(disk.join("removable")).map(|v| v == "1"),
            read_only: text(disk.join("ro")).map(|v| v != "0"),
            protected: self.used(&disk),
            holds_source: self.holds(&disk, source),
        })
    }

    pub fn all(&self) -> io::Result<Vec<Identity>> {
        let mut found = Vec::new();
        for entry in fs::read_dir(self.sys.join("block"))? {
            if let Some(id) = identity(&fs::canonicalize(entry?.path())?) {
                found.push(id);
            }
        }
        Ok(found)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::symlink;

    fn fake(usb: bool, mounts: &str, holder: bool) -> (tempfile::TempDir, System) {
        let root = tempfile::tempdir().unwrap();
        let put = |path: &str, value: &str| {
            let path = root.path().join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, value).unwrap();
        };
        let disk = "sys/devices/port/block/sdz";
        if usb {
            put("sys/devices/port/idVendor", "1234");
            put("sys/devices/port/serial", "ABC");
            put("sys/devices/port/product", "Stick");
        }
        for (file, value) in [
            ("size", "2048"),
            ("removable", "1"),
            ("ro", "0"),
            ("dev", "8:16"),
        ] {
            put(&format!("{disk}/{file}"), value);
        }
        put(&format!("{disk}/sdz1/dev"), "8:17");
        put(&format!("{disk}/sdz1/partition"), "1");
        fs::create_dir_all(root.path().join(disk).join("holders")).unwrap();
        fs::create_dir_all(root.path().join(disk).join("sdz1/holders")).unwrap();
        if holder {
            put(&format!("{disk}/sdz1/holders/dm-0"), "");
        }
        put("proc/self/mountinfo", mounts);
        put("proc/swaps", "Filename Type\n");
        fs::create_dir_all(root.path().join("sys/dev/block")).unwrap();
        fs::create_dir_all(root.path().join("sys/block")).unwrap();
        let path = root.path().join(disk);
        symlink(&path, root.path().join("sys/dev/block/8:16")).unwrap();
        symlink(path.join("sdz1"), root.path().join("sys/dev/block/8:17")).unwrap();
        symlink(&path, root.path().join("sys/block/sdz")).unwrap();
        let system = System {
            sys: root.path().join("sys"),
            proc: root.path().join("proc"),
        };
        (root, system)
    }

    #[test]
    fn reads_an_idle_usb_stick() {
        let (_root, system) = fake(true, "1 0 259:1 / / rw - ext4 /dev/root rw\n", false);
        let t = system.target("8:16", "259:1").unwrap();
        assert_eq!(
            (t.identity.bus.as_str(), t.identity.bytes),
            ("usb", 1 << 20)
        );
        assert_eq!(t.identity.serial.as_deref(), Some("ABC"));
        assert_eq!((t.removable, t.protected), (Some(true), Some(false)));
        assert_eq!((t.read_only, t.holds_source), (Some(false), Some(false)));
        assert_eq!(system.all().unwrap(), [t.identity]);
    }

    #[test]
    fn notices_use_by_number_by_name_and_by_holder() {
        for (mounts, holder) in [
            ("2 1 8:17 / /mnt rw - vfat /dev/x rw\n", false),
            ("2 1 0:40 / /mnt rw - btrfs /dev/sdz1 rw\n", false),
            ("", true),
        ] {
            let (_root, system) = fake(true, mounts, holder);
            assert_eq!(
                system.target("8:16", "259:1").unwrap().protected,
                Some(true)
            );
        }
    }

    #[test]
    fn is_unsure_or_negative_when_it_should_be() {
        let mounts = "3 1 0:5 / /t rw - tmpfs tmpfs rw\n4 1 0:6 / /o rw - overlay overlay rw\n";
        let (_root, system) = fake(false, mounts, false);
        assert_eq!(
            system.target("8:16", "0:5").unwrap().holds_source,
            Some(false)
        );
        assert_eq!(system.target("8:16", "0:6").unwrap().holds_source, None);
        assert_eq!(
            system.target("8:16", "8:17").unwrap().holds_source,
            Some(true)
        );
        assert_eq!(system.target("8:16", "0:5").unwrap().identity.bus, "other");
        assert!(system.target("8:17", "0:5").is_err());
    }
}
