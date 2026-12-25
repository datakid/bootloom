use bootloom_core::{copy::copy_verified, devices, disk::VirtualDisk, inspect, ventoy, Error};
use clap::{Parser, Subcommand};
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::atomic::AtomicBool;

#[derive(Parser)]
#[command(
    version,
    about = "Inspect boot images and copy them to a drive, verified"
)]
struct Cli {
    #[command(subcommand)]
    command: Action,
}

#[derive(Subcommand)]
enum Action {
    Devices,
    Inspect {
        path: PathBuf,
        #[arg(long)]
        sha256: Option<String>,
    },
    Mbr {
        path: PathBuf,
    },
    Drive {
        root: PathBuf,
    },
    Alias {
        root: PathBuf,
        image: String,
        name: Option<String>,
    },
    Copy {
        path: PathBuf,
        folder: PathBuf,
        #[arg(long)]
        sha256: Option<String>,
    },
}

fn run() -> Result<ExitCode, Error> {
    let mut status = ExitCode::SUCCESS;
    let data = match Cli::parse().command {
        Action::Devices => serde_json::to_value(devices::discover()?)?,
        Action::Mbr { path } => serde_json::to_value(VirtualDisk::open(&path)?.mbr()?)?,
        Action::Drive { root } => serde_json::to_value(ventoy::scan(&root)?)?,
        Action::Alias { root, image, name } => {
            ventoy::set_alias(&root, &image, name.as_deref().unwrap_or(""))?;
            serde_json::to_value(ventoy::scan(&root)?)?
        }
        Action::Copy {
            path,
            folder,
            sha256,
        } => serde_json::to_value(copy_verified(
            &path,
            &folder,
            sha256.as_deref(),
            &AtomicBool::new(false),
            |_, _| {},
        )?)?,
        Action::Inspect { path, sha256 } => {
            let report = inspect(&path, sha256.as_deref(), &AtomicBool::new(false), |_, _| {})?;
            if report.matches_reference == Some(false) {
                status = ExitCode::from(3);
            }
            serde_json::to_value(report)?
        }
    };
    println!("{}", serde_json::json!({"schema": 1, "data": data}));
    Ok(status)
}

fn main() -> ExitCode {
    run().unwrap_or_else(|error| {
        eprintln!("{error}");
        ExitCode::FAILURE
    })
}
