use crate::{Error, Report};
use rusqlite::{params, Connection};
use std::path::{Path, PathBuf};
use std::time::Duration;

const SCHEMA: i64 = 1;

pub struct Location {
    pub path: PathBuf,
    pub present: bool,
}

pub struct Entry {
    pub sha256: String,
    pub bytes: u64,
    pub label: Option<String>,
    pub locations: Vec<Location>,
}

pub struct Library(Connection);

impl Library {
    pub fn open(file: &Path) -> Result<Self, Error> {
        let mut db = Connection::open(file)?;
        db.busy_timeout(Duration::from_secs(2))?;
        db.execute_batch("PRAGMA foreign_keys = ON;")?;
        let version: i64 = db.query_row("PRAGMA user_version", [], |r| r.get(0))?;
        if version > SCHEMA {
            return Err(Error::Schema(version));
        }
        if version == 0 {
            let tx = db.transaction()?;
            tx.execute_batch(
                "CREATE TABLE image (sha256 TEXT PRIMARY KEY, bytes INTEGER NOT NULL, label TEXT);
                 CREATE TABLE location (path TEXT PRIMARY KEY,
                     sha256 TEXT NOT NULL REFERENCES image ON DELETE CASCADE);
                 PRAGMA user_version = 1;",
            )?;
            tx.commit()?;
        }
        Ok(Self(db))
    }

    pub fn add(&mut self, path: &Path, report: &Report) -> Result<(), Error> {
        let path = path.to_str().ok_or(Error::InvalidFile)?;
        let tx = self.0.transaction()?;
        tx.execute(
            "INSERT OR IGNORE INTO image VALUES (?1, ?2, ?3)",
            params![report.sha256, report.bytes as i64, report.iso_volume],
        )?;
        tx.execute(
            "INSERT OR REPLACE INTO location VALUES (?1, ?2)",
            params![path, report.sha256],
        )?;
        tx.commit()?;
        Ok(())
    }

    pub fn list(&self) -> Result<Vec<Entry>, Error> {
        let mut images = self
            .0
            .prepare("SELECT sha256, bytes, label FROM image ORDER BY label, sha256")?;
        let mut paths = self
            .0
            .prepare("SELECT path FROM location WHERE sha256 = ?1 ORDER BY path")?;
        let rows = images.query_map([], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?, r.get(2)?))
        })?;
        let mut entries = Vec::new();
        for row in rows {
            let (sha256, bytes, label) = row?;
            let bytes = bytes as u64;
            let locations = paths
                .query_map([&sha256], |r| r.get::<_, String>(0))?
                .map(|path| {
                    let path = PathBuf::from(path?);
                    let present = path
                        .symlink_metadata()
                        .is_ok_and(|m| m.is_file() && m.len() == bytes);
                    Ok(Location { path, present })
                })
                .collect::<Result<_, Error>>()?;
            entries.push(Entry {
                sha256,
                bytes,
                label,
                locations,
            });
        }
        Ok(entries)
    }

    pub fn forget(&mut self, sha256: &str) -> Result<(), Error> {
        self.0
            .execute("DELETE FROM image WHERE sha256 = ?1", [sha256])?;
        Ok(())
    }
}
