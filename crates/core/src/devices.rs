use crate::Error;
use serde::{Deserialize, Serialize};
use std::process::Command;

#[derive(Debug, Deserialize, Serialize)]
pub struct Node {
    pub name: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub size: u64,
    pub model: Option<String>,
    pub tran: Option<String>,
    pub rm: Option<bool>,
    pub ro: Option<bool>,
    pub fstype: Option<String>,
    pub mountpoints: Option<Vec<Option<String>>>,
    #[serde(default)]
    pub children: Vec<Node>,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub enum Classification {
    System,
    Usb,
    Removable,
    Other,
}

#[derive(Debug, Serialize)]
pub struct Device {
    pub class: Classification,
    pub disk: Node,
}

impl Node {
    fn system(&self) -> bool {
        self.mountpoints.iter().flatten().flatten().any(|m| {
            matches!(
                m.as_str(),
                "/" | "/boot" | "/boot/efi" | "[SYSTEM]" | "[SWAP]"
            )
        }) || self.children.iter().any(Node::system)
    }

    fn classify(&self) -> Classification {
        if self.system() {
            Classification::System
        } else if self
            .tran
            .as_deref()
            .is_some_and(|s| s.eq_ignore_ascii_case("usb"))
        {
            Classification::Usb
        } else if self.rm == Some(true) {
            Classification::Removable
        } else {
            Classification::Other
        }
    }
}

pub fn parse_inventory(bytes: &[u8]) -> Result<Vec<Device>, Error> {
    #[derive(Deserialize)]
    struct Inventory {
        blockdevices: Vec<Node>,
    }
    let inventory: Inventory = serde_json::from_slice(bytes)?;
    Ok(inventory
        .blockdevices
        .into_iter()
        .filter(|disk| disk.kind == "disk")
        .map(|disk| Device {
            class: disk.classify(),
            disk,
        })
        .collect())
}

#[cfg(target_os = "linux")]
fn provider() -> Result<Command, Error> {
    let mut cmd = Command::new("/usr/bin/lsblk");
    cmd.args([
        "--bytes",
        "--json",
        "--tree",
        "--output",
        "NAME,TYPE,SIZE,MODEL,TRAN,RM,RO,FSTYPE,MOUNTPOINTS",
    ]);
    Ok(cmd)
}

#[cfg(windows)]
fn provider() -> Result<Command, Error> {
    use std::os::windows::process::CommandExt;
    let root =
        std::env::var_os("SystemRoot").ok_or_else(|| Error::Provider("No SystemRoot".into()))?;
    let mut cmd = Command::new(
        std::path::PathBuf::from(root).join(r"System32\WindowsPowerShell\v1.0\powershell.exe"),
    );
    cmd.creation_flags(0x08000000);
    cmd.args([
        "-NoLogo",
        "-NonInteractive",
        "-NoProfile",
        "-Command",
        include_str!("inventory.ps1"),
    ]);
    Ok(cmd)
}

#[cfg(not(any(windows, target_os = "linux")))]
fn provider() -> Result<Command, Error> {
    Err(Error::Provider("Unsupported platform".into()))
}

pub fn discover() -> Result<Vec<Device>, Error> {
    let output = provider()?.output()?;
    if !output.status.success() {
        return Err(Error::Provider(output.status.to_string()));
    }
    parse_inventory(&output.stdout)
}
