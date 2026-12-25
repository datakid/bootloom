use crate::{open_regular, Error};
use serde::Serialize;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct Partition {
    pub slot: usize,
    pub type_id: u8,
    pub first_sector: u64,
    pub sectors: u64,
    pub active: bool,
}

pub struct VirtualDisk<R> {
    source: R,
    sectors: u64,
}

impl VirtualDisk<std::fs::File> {
    pub fn open(path: &Path) -> Result<Self, Error> {
        Self::new(open_regular(path)?)
    }
}

impl<R: Read + Seek> VirtualDisk<R> {
    pub fn new(mut source: R) -> Result<Self, Error> {
        let bytes = source.seek(SeekFrom::End(0))?;
        if bytes < 512 || !bytes.is_multiple_of(512) {
            return Err(Error::Layout("expected whole 512-byte sectors"));
        }
        Ok(Self {
            source,
            sectors: bytes / 512,
        })
    }

    pub fn sector(&mut self, lba: u64) -> Result<[u8; 512], Error> {
        if lba >= self.sectors {
            return Err(Error::Layout("sector outside disk"));
        }
        let mut data = [0; 512];
        self.source.seek(SeekFrom::Start(lba * 512))?;
        self.source.read_exact(&mut data)?;
        Ok(data)
    }

    pub fn mbr(&mut self) -> Result<Vec<Partition>, Error> {
        let sector = self.sector(0)?;
        if sector[510..] != [0x55, 0xaa] {
            return Err(Error::Layout("missing MBR signature"));
        }
        let mut parts = Vec::new();
        for (index, row) in sector[446..510].chunks_exact(16).enumerate() {
            if row.iter().all(|b| *b == 0) {
                continue;
            }
            if matches!(row[4], 0xee | 0x05 | 0x0f | 0x85) {
                return Err(Error::Layout("GPT and extended layouts not supported"));
            }
            let first_sector = u32::from_le_bytes([row[8], row[9], row[10], row[11]]) as u64;
            let sectors = u32::from_le_bytes([row[12], row[13], row[14], row[15]]) as u64;
            if row[4] == 0
                || !matches!(row[0], 0 | 128)
                || first_sector == 0
                || sectors == 0
                || first_sector + sectors > self.sectors
            {
                return Err(Error::Layout("invalid primary partition"));
            }
            parts.push(Partition {
                slot: index + 1,
                type_id: row[4],
                first_sector,
                sectors,
                active: row[0] == 128,
            });
        }
        parts.sort_by_key(|p| p.first_sector);
        if parts
            .windows(2)
            .any(|p| p[0].first_sector + p[0].sectors > p[1].first_sector)
        {
            return Err(Error::Layout("overlapping partitions"));
        }
        Ok(parts)
    }
}
