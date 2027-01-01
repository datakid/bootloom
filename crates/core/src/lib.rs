pub mod copy;
pub mod devices;
pub mod disk;
pub mod flash;
pub mod library;
pub mod profile;
pub mod ventoy;

use serde::Serialize;
use sha2::{Digest, Sha256};
use std::fs::{self, File};
use std::io::{self, Read};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error("I/O: {0}")]
    Io(#[from] io::Error),
    #[error("Library: {0}")]
    Database(#[from] rusqlite::Error),
    #[error("Library was made by a newer Bootloom (schema {0})")]
    Schema(i64),
    #[error("ventoy.json: {0}")]
    Config(String),
    #[error("Profile: {0}")]
    Profile(String),
    #[error("Select a nonempty regular file, not a link or device")]
    InvalidFile,
    #[error("Expected exactly 64 hexadecimal SHA-256 digits")]
    InvalidDigest,
    #[error("Source changed during inspection; discard result and retry")]
    Changed,
    #[error("An unfinished copy is there: {0}. Delete it and try again")]
    Partial(String),
    #[error("A file with this name is already there; nothing was overwritten")]
    Exists,
    #[error("SHA-256 mismatch; the copy was discarded")]
    Mismatch,
    #[error("Inspection cancelled")]
    Cancelled,
    #[error("Invalid inventory response: {0}")]
    Inventory(#[from] serde_json::Error),
    #[error("Device inventory unavailable: {0}")]
    Provider(String),
    #[error("Invalid disk layout: {0}")]
    Layout(&'static str),
}

#[derive(Debug, Default, Serialize, PartialEq, Eq, Clone)]
pub struct Report {
    pub bytes: u64,
    pub sha256: String,
    pub matches_reference: Option<bool>,
    pub iso_volume: Option<String>,
    pub el_torito_header: bool,
    pub udf_marker: bool,
    pub mbr_signature: bool,
    pub gpt_signature: bool,
}

pub(crate) fn write_new(file: &std::path::Path, data: &[u8]) -> Result<(), Error> {
    use std::io::Write;
    let mut output = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(file)?;
    let result = output.write_all(data).and_then(|()| output.sync_all());
    if result.is_err() {
        drop(output);
        let _ = std::fs::remove_file(file);
    }
    result.map_err(Into::into)
}

pub fn reference(input: &str) -> Result<String, Error> {
    let text = input.trim();
    if text.len() != 64 || !text.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(Error::InvalidDigest);
    }
    Ok(text.to_ascii_lowercase())
}

fn open_regular(path: &Path) -> Result<File, Error> {
    #[cfg(windows)]
    if let Some(std::path::Component::Prefix(prefix)) = path.components().next() {
        use std::path::Prefix;
        if !matches!(prefix.kind(), Prefix::Disk(_) | Prefix::VerbatimDisk(_)) {
            return Err(Error::InvalidFile);
        }
    }
    let meta = fs::symlink_metadata(path)?;
    if !meta.is_file() || meta.len() == 0 {
        return Err(Error::InvalidFile);
    }
    let file = File::open(path)?;
    let opened = file.metadata()?;
    if !opened.is_file() || opened.len() != meta.len() {
        return Err(Error::InvalidFile);
    }
    Ok(file)
}

pub fn markers(header: &[u8], report: &mut Report) {
    report.mbr_signature = header.get(510..512) == Some(&[0x55, 0xaa]);
    report.gpt_signature = [512, 4096]
        .iter()
        .any(|&i| header.get(i..i + 8) == Some(b"EFI PART"));
    for sector in header.chunks_exact(2048).skip(16) {
        let id = &sector[1..6];
        if id == b"NSR02" || id == b"NSR03" {
            report.udf_marker = true;
        }
        if id != b"CD001" || sector[6] != 1 {
            continue;
        }
        if sector[0] == 1 && report.iso_volume.is_none() {
            let label: String = sector[40..72]
                .iter()
                .map(|&b| if b.is_ascii_graphic() { b as char } else { ' ' })
                .collect();
            report.iso_volume = Some(label.trim().to_owned());
        }
        if sector[0] == 0 && sector[7..].starts_with(b"EL TORITO SPECIFICATION") {
            report.el_torito_header = true;
        }
    }
}

pub fn inspect(
    path: &Path,
    expected: Option<&str>,
    cancel: &AtomicBool,
    mut progress: impl FnMut(u64, u64),
) -> Result<Report, Error> {
    let expected = expected.map(reference).transpose()?;
    let mut file = open_regular(path)?;
    let before = file.metadata()?;
    let total = before.len();
    let mut done = 0;
    let mut hash = Sha256::new();
    let mut buffer = vec![0; 1024 * 1024];
    let mut header = Vec::new();
    progress(0, total);
    while done < total {
        if cancel.load(Ordering::Relaxed) {
            return Err(Error::Cancelled);
        }
        let size = (total - done).min(buffer.len() as u64) as usize;
        let n = file.read(&mut buffer[..size])?;
        if n == 0 {
            return Err(Error::Changed);
        }
        let keep = n.min(128 * 1024 - header.len());
        header.extend_from_slice(&buffer[..keep]);
        hash.update(&buffer[..n]);
        done += n as u64;
        progress(done, total);
    }
    if cancel.load(Ordering::Relaxed) {
        return Err(Error::Cancelled);
    }
    let after = file.metadata()?;
    if after.len() != total || before.modified()? != after.modified()? {
        return Err(Error::Changed);
    }
    let sha256 = format!("{:x}", hash.finalize());
    let mut report = Report {
        bytes: total,
        matches_reference: expected.map(|value| value == sha256),
        sha256,
        iso_volume: None,
        el_torito_header: false,
        udf_marker: false,
        mbr_signature: false,
        gpt_signature: false,
    };
    markers(&header, &mut report);
    Ok(report)
}
