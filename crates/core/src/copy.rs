use crate::{open_regular, reference, Error};
use sha2::{Digest, Sha256};
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Seek, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;

const CHUNK: usize = 4 * 1024 * 1024;

fn stream(
    mut from: File,
    mut to: Option<&mut File>,
    cancel: &AtomicBool,
    mut step: impl FnMut(u64),
) -> Result<String, Error> {
    std::thread::scope(|scope| {
        let mut hash = Sha256::new();
        let (send, receive) = mpsc::sync_channel::<Vec<u8>>(2);
        let writer = to.take().map(|file| {
            scope.spawn(move || receive.iter().try_for_each(|chunk| file.write_all(&chunk)))
        });
        let read = loop {
            if cancel.load(Ordering::Relaxed) {
                break Err(Error::Cancelled);
            }
            let mut chunk = vec![0; CHUNK];
            let n = match from.read(&mut chunk) {
                Ok(0) => break Ok(()),
                Ok(n) => n,
                Err(e) => break Err(e.into()),
            };
            chunk.truncate(n);
            hash.update(&chunk);
            if writer.is_some() && send.send(chunk).is_err() {
                break Ok(());
            }
            step(n as u64);
        };
        drop(send);
        if let Some(writer) = writer {
            writer
                .join()
                .map_err(|_| Error::Io(std::io::Error::other("writer stopped")))??;
        }
        read.map(|()| format!("{:x}", hash.finalize()))
    })
}

pub fn copy_verified(
    source: &Path,
    folder: &Path,
    expected: Option<&str>,
    verify: bool,
    cancel: &AtomicBool,
    mut progress: impl FnMut(u64, u64),
) -> Result<PathBuf, Error> {
    let expected = expected.map(reference).transpose()?;
    let input = open_regular(source)?;
    let length = input.metadata()?.len();
    let total = length.saturating_mul(if verify { 2 } else { 1 });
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
        if cfg!(windows) {
            output.set_len(length)?;
        }
        let written = stream(input, Some(&mut output), cancel, &mut step)?;
        if expected.is_some_and(|value| value != written) {
            return Err(Error::Mismatch);
        }
        let end = output.stream_position()?;
        output.set_len(end)?;
        output.sync_all()?;
        if verify && stream(File::open(&partial)?, None, cancel, &mut step)? != written {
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
