use sha2::{Digest, Sha256};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

const CHUNK: usize = 4 * 1024 * 1024;
const SECTOR: usize = 4096;
pub const LIFETIME: Duration = Duration::from_secs(300);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Identity {
    pub bus: String,
    pub vendor: String,
    pub product: String,
    pub serial: Option<String>,
    pub bytes: u64,
}

#[derive(Debug, Clone)]
pub struct Target {
    pub identity: Identity,
    pub removable: Option<bool>,
    pub protected: Option<bool>,
    pub read_only: Option<bool>,
    pub holds_source: Option<bool>,
}

#[derive(Debug, Clone)]
pub struct Image {
    pub bytes: u64,
    pub sha256: String,
    pub bootable: bool,
}

#[derive(Debug, Clone)]
pub struct Plan {
    image: Image,
    identity: Identity,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    Started,
    Written,
    Verified,
    Incomplete,
}

#[derive(Debug, thiserror::Error)]
pub enum Stop {
    #[error("Refused: {}", .0.join("; "))]
    Refused(Vec<&'static str>),
    #[error("The plan is older than five minutes; make a new one")]
    Expired,
    #[error("Cancelled; the disk is incomplete")]
    Cancelled,
    #[error("The disk does not match the image; it is unusable until written again")]
    Mismatch,
    #[error("The image changed after the plan was made")]
    SourceChanged,
    #[error("Write failed; the disk is incomplete: {0}")]
    Io(#[from] io::Error),
}

pub trait Medium: Read + Write + Seek {
    fn commit(&mut self) -> io::Result<()>;
}

pub fn refusals(target: &Target, all: &[Identity], image: &Image) -> Vec<&'static str> {
    let id = &target.identity;
    let serial = id.serial.as_deref().map(str::trim).unwrap_or("");
    [
        (!id.bus.eq_ignore_ascii_case("usb"), "not connected by USB"),
        (target.removable != Some(true), "not known to be removable"),
        (
            target.protected != Some(false),
            "may hold the system, boot, swap or this program",
        ),
        (target.read_only != Some(false), "may be read-only"),
        (
            target.holds_source != Some(false),
            "may hold the image itself",
        ),
        (serial.is_empty(), "has no serial number"),
        (
            all.iter().filter(|other| *other == id).count() != 1,
            "cannot be told apart from another disk, or is gone",
        ),
        (id.bytes < image.bytes, "is smaller than the image"),
        (image.bytes == 0, "the image is empty"),
        (
            !image.bootable,
            "the image has no MBR or GPT boot structure",
        ),
    ]
    .into_iter()
    .filter_map(|(bad, reason)| bad.then_some(reason))
    .collect()
}

impl Plan {
    pub fn new(target: &Target, all: &[Identity], image: Image) -> Result<Self, Stop> {
        let reasons = refusals(target, all, &image);
        if !reasons.is_empty() {
            return Err(Stop::Refused(reasons));
        }
        Ok(Self {
            identity: target.identity.clone(),
            image,
        })
    }

    pub fn confirmation(&self) -> String {
        format!("{} {}", self.identity.product.trim(), self.identity.bytes)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn execute(
        self,
        age: Duration,
        typed: &str,
        now: &Target,
        all: &[Identity],
        source: &mut impl Read,
        disk: &mut impl Medium,
        cancel: &AtomicBool,
        mut journal: impl FnMut(Stage) -> io::Result<()>,
    ) -> Result<(), Stop> {
        if age > LIFETIME {
            return Err(Stop::Expired);
        }
        let mut reasons = refusals(now, all, &self.image);
        if now.identity != self.identity {
            reasons.push("is not the disk in the plan");
        }
        if typed != self.confirmation() {
            reasons.push("the confirmation text does not match");
        }
        if !reasons.is_empty() {
            return Err(Stop::Refused(reasons));
        }
        journal(Stage::Started)?;
        let result = self
            .write(source, disk, cancel)
            .and_then(|()| Ok(journal(Stage::Written)?))
            .and_then(|()| self.read_back(disk, cancel))
            .and_then(|()| Ok(journal(Stage::Verified)?));
        if result.is_err() {
            let _ = journal(Stage::Incomplete);
        }
        result
    }

    fn write(
        &self,
        source: &mut impl Read,
        disk: &mut impl Medium,
        cancel: &AtomicBool,
    ) -> Result<(), Stop> {
        let mut hash = Sha256::new();
        let mut buffer = vec![0; CHUNK];
        let mut left = self.image.bytes;
        disk.seek(SeekFrom::Start(0))?;
        while left > 0 {
            if cancel.load(Ordering::Relaxed) {
                return Err(Stop::Cancelled);
            }
            let n = left.min(CHUNK as u64) as usize;
            source
                .read_exact(&mut buffer[..n])
                .map_err(|_| Stop::SourceChanged)?;
            hash.update(&buffer[..n]);
            let padded = n.next_multiple_of(SECTOR);
            buffer[n..padded].fill(0);
            disk.write_all(&buffer[..padded])?;
            left -= n as u64;
        }
        if source.read(&mut buffer[..1])? != 0
            || format!("{:x}", hash.finalize()) != self.image.sha256
        {
            return Err(Stop::SourceChanged);
        }
        disk.commit()?;
        Ok(())
    }

    fn read_back(&self, disk: &mut impl Medium, cancel: &AtomicBool) -> Result<(), Stop> {
        let mut hash = Sha256::new();
        let mut buffer = vec![0; CHUNK];
        let mut left = self.image.bytes;
        disk.seek(SeekFrom::Start(0))?;
        while left > 0 {
            if cancel.load(Ordering::Relaxed) {
                return Err(Stop::Cancelled);
            }
            let n = left.min(CHUNK as u64) as usize;
            disk.read_exact(&mut buffer[..n.next_multiple_of(SECTOR)])?;
            hash.update(&buffer[..n]);
            left -= n as u64;
        }
        if format!("{:x}", hash.finalize()) != self.image.sha256 {
            return Err(Stop::Mismatch);
        }
        Ok(())
    }
}
