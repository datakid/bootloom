use crate::{open_regular, reference, Error};
use sha2::{Digest, Sha256};
use std::fs::{self, File};
use std::io::{Read, Write};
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

#[cfg(not(windows))]
fn transfer(
    _source: &Path,
    input: File,
    partial: &Path,
    _hash: bool,
    cancel: &AtomicBool,
    step: &mut dyn FnMut(u64),
) -> Result<Option<String>, Error> {
    let mut output = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(partial)?;
    let written = stream(input, Some(&mut output), cancel, step)?;
    output.sync_all()?;
    Ok(Some(written))
}

#[cfg(windows)]
fn transfer(
    source: &Path,
    input: File,
    partial: &Path,
    hash: bool,
    cancel: &AtomicBool,
    step: &mut dyn FnMut(u64),
) -> Result<Option<String>, Error> {
    let stop = AtomicBool::new(false);
    std::thread::scope(|scope| {
        let stop = &stop;
        let hasher = hash.then(|| scope.spawn(move || stream(input, None, stop, |_| {})));
        let copied = native::copy(source, partial, cancel, step);
        if copied.is_err() {
            stop.store(true, Ordering::Relaxed);
        }
        let digest = hasher.map(|thread| {
            thread
                .join()
                .map_err(|_| Error::Io(std::io::Error::other("hashing stopped")))?
        });
        copied?;
        let mut permissions = fs::metadata(partial)?.permissions();
        if permissions.readonly() {
            permissions.set_readonly(false);
            fs::set_permissions(partial, permissions)?;
        }
        fs::OpenOptions::new()
            .write(true)
            .open(partial)?
            .sync_all()?;
        digest.transpose()
    })
}

#[cfg(windows)]
mod native {
    use crate::Error;
    use std::ffi::c_void;
    use std::os::windows::ffi::OsStrExt;
    use std::path::Path;
    use std::sync::atomic::{AtomicBool, Ordering};

    type Routine =
        unsafe extern "system" fn(i64, i64, i64, i64, u32, u32, isize, isize, *mut c_void) -> u32;

    #[link(name = "kernel32")]
    extern "system" {
        fn CopyFileExW(
            from: *const u16,
            to: *const u16,
            routine: Option<Routine>,
            data: *mut c_void,
            cancel: *mut i32,
            flags: u32,
        ) -> i32;
    }

    struct State<'a> {
        cancel: &'a AtomicBool,
        step: &'a mut dyn FnMut(u64),
        done: u64,
    }

    unsafe extern "system" fn report(
        total: i64,
        moved: i64,
        _: i64,
        _: i64,
        _: u32,
        _: u32,
        _: isize,
        _: isize,
        data: *mut c_void,
    ) -> u32 {
        let state = &mut *data.cast::<State>();
        let now = moved.min(total).max(0) as u64;
        if now > state.done {
            (state.step)(now - state.done);
            state.done = now;
        }
        u32::from(state.cancel.load(Ordering::Relaxed))
    }

    fn wide(path: &Path) -> Vec<u16> {
        path.as_os_str().encode_wide().chain([0]).collect()
    }

    pub fn copy(
        from: &Path,
        to: &Path,
        cancel: &AtomicBool,
        step: &mut dyn FnMut(u64),
    ) -> Result<(), Error> {
        if cancel.load(Ordering::Relaxed) {
            return Err(Error::Cancelled);
        }
        let from = wide(&from.canonicalize()?);
        let to = wide(to);
        let mut state = State {
            cancel,
            step,
            done: 0,
        };
        let mut stop = 0;
        let ok = unsafe {
            CopyFileExW(
                from.as_ptr(),
                to.as_ptr(),
                Some(report),
                (&mut state as *mut State).cast(),
                &mut stop,
                1,
            )
        };
        if ok != 0 {
            Ok(())
        } else if cancel.load(Ordering::Relaxed) {
            Err(Error::Cancelled)
        } else {
            Err(std::io::Error::last_os_error().into())
        }
    }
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
    let total = input
        .metadata()?
        .len()
        .saturating_mul(if verify { 2 } else { 1 });
    let name = source.file_name().ok_or(Error::InvalidFile)?;
    let folder = folder.canonicalize()?;
    let target = folder.join(name);
    if target.symlink_metadata().is_ok() {
        return Err(Error::Exists);
    }
    let mut partial = name.to_owned();
    partial.push(".bootloom-part");
    let partial = folder.join(partial);
    if partial.symlink_metadata().is_ok() {
        return Err(Error::Partial(partial.display().to_string()));
    }
    let mut done = 0;
    let mut step = |n| {
        done += n;
        progress(done, total);
    };
    let result = (|| {
        let hash = verify || expected.is_some();
        let written = transfer(source, input, &partial, hash, cancel, &mut step)?;
        if expected.is_some() && expected != written {
            return Err(Error::Mismatch);
        }
        if verify && Some(stream(File::open(&partial)?, None, cancel, &mut step)?) != written {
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
