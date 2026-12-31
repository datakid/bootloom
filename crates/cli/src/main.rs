use bootloom_core::{
    copy::copy_verified, devices, disk::VirtualDisk, inspect, profile, ventoy, Error,
};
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
    Answer {
        profiles: PathBuf,
        name: String,
    },
    Attach {
        profiles: PathBuf,
        name: String,
        drive: PathBuf,
        image: String,
    },
    Detach {
        drive: PathBuf,
        image: String,
        template: String,
    },
    Copy {
        path: PathBuf,
        folder: PathBuf,
        #[arg(long)]
        sha256: Option<String>,
        #[arg(long)]
        no_verify: bool,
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
        Action::Answer { profiles, name } => {
            let set = profile::Set::load(&profiles)?;
            serde_json::to_value(profile::answer(&set.resolve(&name)?)?)?
        }
        Action::Attach {
            profiles,
            name,
            drive,
            image,
        } => {
            let set = profile::Set::load(&profiles)?;
            serde_json::to_value(profile::attach(&drive, &image, &set.resolve(&name)?)?)?
        }
        Action::Detach {
            drive,
            image,
            template,
        } => {
            ventoy::set_template(&drive, &image, &template, false)?;
            serde_json::to_value(ventoy::scan(&drive)?)?
        }
        Action::Copy {
            path,
            folder,
            sha256,
            no_verify,
        } => serde_json::to_value(copy_verified(
            &path,
            &folder,
            sha256.as_deref(),
            !no_verify,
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
