use crate::{open_regular, reference, Error};
use sha2::{Digest, Sha256};
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

fn stream(
    mut from: File,
    mut to: Option<&mut File>,
    cancel: &AtomicBool,
    mut step: impl FnMut(u64),
) -> Result<String, Error> {
    let mut hash = Sha256::new();
    let mut buffer = vec![0; 1024 * 1024];
    loop {
        if cancel.load(Ordering::Relaxed) {
            return Err(Error::Cancelled);
        }
        let n = from.read(&mut buffer)?;
        if n == 0 {
            return Ok(format!("{:x}", hash.finalize()));
        }
        hash.update(&buffer[..n]);
        if let Some(file) = to.as_mut() {
            file.write_all(&buffer[..n])?;
        }
        step(n as u64);
    }
}

pub fn copy_verified(
    source: &Path,
    folder: &Path,
    expected: Option<&str>,
    cancel: &AtomicBool,
    mut progress: impl FnMut(u64, u64),
) -> Result<PathBuf, Error> {
    let expected = expected.map(reference).transpose()?;
    let input = open_regular(source)?;
    let total = input.metadata()?.len().saturating_mul(2);
    let name = source.file_name().ok_or(Error::InvalidFile)?;
    let target = folder.join(name);
    if target.symlink_metadata().is_ok() {
        return Err(Error::Exists);
    }
    let mut partial = name.to_owned();
    partial.push(".bootloom-part");
    let partial = folder.join(partial);
    let mut output = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&partial)
        .map_err(|e| match e.kind() {
            std::io::ErrorKind::AlreadyExists => Error::Partial(partial.display().to_string()),
            _ => e.into(),
        })?;
    let mut done = 0;
    let mut step = |n| {
        done += n;
        progress(done, total);
    };
    let result = (|| {
        let written = stream(input, Some(&mut output), cancel, &mut step)?;
        if expected.is_some_and(|value| value != written) {
            return Err(Error::Mismatch);
        }
        output.sync_all()?;
        if stream(File::open(&partial)?, None, cancel, &mut step)? != written {
            return Err(Error::Mismatch);
        }
        if target.symlink_metadata().is_ok() {
            return Err(Error::Exists);
        }
        fs::rename(&partial, &target)?;
        Ok(target.clone())
    })();
    if result.is_err() {
        let _ = fs::remove_file(&partial);
    }
    result
}
