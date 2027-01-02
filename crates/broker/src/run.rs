use crate::device::System;
use bootloom_core::flash::{Image, Medium, Plan};
use rustix::fs::{fadvise, fstat, major, minor, stat, Advice, OFlags};
use std::error::Error;
use std::fs::{File, OpenOptions};
use std::io::{self, BufRead, Read, Seek, SeekFrom, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;
use std::process::ExitCode;
use std::sync::atomic::AtomicBool;
use std::time::Instant;

struct Disk(File);

impl Read for Disk {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        self.0.read(out)
    }
}

impl Write for Disk {
    fn write(&mut self, data: &[u8]) -> io::Result<usize> {
        self.0.write(data)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.0.flush()
    }
}

impl Seek for Disk {
    fn seek(&mut self, to: SeekFrom) -> io::Result<u64> {
        self.0.seek(to)
    }
}

impl Medium for Disk {
    fn commit(&mut self) -> io::Result<()> {
        self.0.sync_all()?;
        fadvise(&self.0, 0, None, Advice::DontNeed)?;
        Ok(())
    }
}

fn number(device: u64) -> String {
    format!("{}:{}", major(device), minor(device))
}

fn virtual_hardware(machine: &str, disk_vendor: &str) -> bool {
    machine.trim() == "QEMU" && disk_vendor == "QEMU"
}

fn flash(source: &Path, device: &Path, dry: bool) -> Result<(), Box<dyn Error>> {
    let report = bootloom_core::inspect(source, None, &AtomicBool::new(false), |_, _| {})?;
    let image = Image {
        bytes: report.bytes,
        sha256: report.sha256,
        bootable: report.mbr_signature || report.gpt_signature,
    };
    let system = System {
        sys: "/sys".into(),
        proc: "/proc".into(),
    };
    let source_number = number(stat(source)?.st_dev);
    let planned = system.target(&number(stat(device)?.st_rdev), &source_number)?;
    let made = Instant::now();
    let plan = Plan::new(&planned, &system.all()?, image)?;
    let identity = &planned.identity;
    println!(
        "Everything on this disk will be destroyed: {} {} serial {} ({} bytes)",
        identity.vendor,
        identity.product,
        identity.serial.as_deref().unwrap_or(""),
        identity.bytes
    );
    if dry {
        println!("Dry run; nothing was written");
        return Ok(());
    }
    let machine = std::fs::read_to_string("/sys/class/dmi/id/sys_vendor").unwrap_or_default();
    if !virtual_hardware(&machine, &identity.vendor) {
        return Err("Writing real hardware is closed until the design review; only QEMU virtual disks are allowed".into());
    }
    println!("Type \"{}\" to continue:", plan.confirmation());
    let mut typed = String::new();
    io::stdin().lock().read_line(&mut typed)?;
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .custom_flags(OFlags::EXCL.bits() as i32)
        .open(device)?;
    let now = system.target(&number(fstat(&file)?.st_rdev), &source_number)?;
    plan.execute(
        made.elapsed(),
        typed.trim_end_matches(['\r', '\n']),
        &now,
        &system.all()?,
        &mut File::open(source)?,
        &mut Disk(file),
        &AtomicBool::new(false),
        |stage| writeln!(io::stderr(), "{stage:?}"),
    )?;
    Ok(())
}

pub fn run() -> ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let dry = args.first().is_some_and(|a| a == "--dry-run");
    let rest = &args[usize::from(dry)..];
    let [source, device] = rest else {
        eprintln!("usage: bootloom-broker [--dry-run] <image> <disk>");
        return ExitCode::from(2);
    };
    match flash(Path::new(source), Path::new(device), dry) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_virtual_disk_in_a_virtual_machine_can_be_written() {
        assert!(virtual_hardware("QEMU\n", "QEMU"));
        assert!(!virtual_hardware("Dell Inc.\n", "QEMU"));
        assert!(!virtual_hardware("QEMU\n", "SanDisk"));
        assert!(!virtual_hardware("", ""));
    }
}
