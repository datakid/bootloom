#[cfg(target_os = "linux")]
mod device;
#[cfg(target_os = "linux")]
mod run;

fn main() -> std::process::ExitCode {
    #[cfg(target_os = "linux")]
    return run::run();
    #[cfg(not(target_os = "linux"))]
    {
        eprintln!("Disk writing is not implemented on this system");
        std::process::ExitCode::FAILURE
    }
}
