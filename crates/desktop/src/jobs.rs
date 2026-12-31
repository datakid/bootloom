use bootloom_core::{copy::copy_verified, devices, inspect, Error, Report};
use eframe::egui;
use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{mpsc, Arc};
use std::time::Instant;

pub struct Job {
    pub path: PathBuf,
    pub expected: Option<String>,
    pub folder: Option<PathBuf>,
}

impl Job {
    pub fn name(&self) -> String {
        self.path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned()
    }
}

#[derive(Default)]
struct State {
    cancel: AtomicBool,
    done: AtomicU64,
    total: AtomicU64,
}

struct Active {
    started: Instant,
    copying: bool,
    name: String,
    state: Arc<State>,
    result: mpsc::Receiver<Result<Option<Report>, Error>>,
    path: PathBuf,
}

#[derive(Default)]
pub struct Jobs {
    pub pending: VecDeque<Job>,
    pub history: VecDeque<(PathBuf, Report)>,
    pub fresh: Vec<(PathBuf, Report)>,
    pub devices: Vec<devices::Device>,
    pub inventory_error: Option<String>,
    pub events: VecDeque<String>,
    pub skip_verify: bool,
    scan: Option<mpsc::Receiver<Result<Vec<devices::Device>, Error>>>,
    active: Option<Active>,
}

impl Jobs {
    pub fn log(&mut self, message: String) {
        self.events.push_front(message);
        self.events.truncate(100);
    }

    pub fn refresh(&mut self, ctx: &egui::Context) {
        if self.scan.is_some() {
            return;
        }
        let (tx, rx) = mpsc::channel();
        self.scan = Some(rx);
        self.inventory_error = None;
        self.devices.clear();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(devices::discover());
            ctx.request_repaint();
        });
    }

    pub fn scanning(&self) -> bool {
        self.scan.is_some()
    }

    pub fn enqueue(&mut self, job: Job) {
        if self.pending.len() >= 64 {
            self.log("Queue full. Skipped remaining input.".into());
        } else {
            self.pending.push_back(job);
        }
    }

    pub fn speed(&self) -> Option<String> {
        let a = self.active.as_ref()?;
        let done = a.state.done.load(Ordering::Relaxed);
        let total = a.state.total.load(Ordering::Relaxed);
        let seconds = a.started.elapsed().as_secs_f64();
        if done == 0 || seconds < 1.0 {
            return None;
        }
        let rate = done as f64 / seconds;
        let left = (total.saturating_sub(done) as f64 / rate) as u64;
        let phase = match (a.copying, self.skip_verify) {
            (false, _) => "Checking",
            (true, false) if done > total / 2 => "Verifying",
            (true, _) => "Copying",
        };
        Some(format!(
            "{phase} · {:.1} MB/s average · {} min {} s left",
            rate / 1e6,
            left / 60,
            left % 60
        ))
    }

    pub fn progress(&self) -> Option<(&str, f32)> {
        self.active.as_ref().map(|a| {
            let done = a.state.done.load(Ordering::Relaxed);
            let total = a.state.total.load(Ordering::Relaxed).max(1);
            (a.name.as_str(), done as f32 / total as f32)
        })
    }

    pub fn cancel(&self) {
        if let Some(active) = &self.active {
            active.state.cancel.store(true, Ordering::Relaxed);
        }
    }

    pub fn poll(&mut self, ctx: &egui::Context) {
        if let Some(rx) = &self.scan {
            if let Some(result) = receive(rx) {
                self.scan = None;
                match result {
                    Ok(rows) => {
                        self.log(format!("Inventory: {} disks", rows.len()));
                        self.devices = rows;
                    }
                    Err(e) => {
                        self.log(e.to_string());
                        self.inventory_error = Some(e.to_string());
                    }
                }
            }
        }
        if let Some(active) = &self.active {
            if let Some(result) = receive(&active.result) {
                let name = active.name.clone();
                let path = active.path.clone();
                self.active = None;
                match result {
                    Ok(Some(report)) => {
                        self.log(format!("Inspected {name}"));
                        self.fresh.push((path.clone(), report.clone()));
                        self.history.push_front((path, report));
                        self.history.truncate(100);
                    }
                    Ok(None) => self.log(format!("Copied and verified {name}")),
                    Err(e) => self.log(format!("{name}: {e}")),
                }
            }
        }
        if self.active.is_none() {
            if let Some(job) = self.pending.pop_front() {
                let (tx, rx) = mpsc::channel();
                let verify = !self.skip_verify;
                let state = Arc::new(State::default());
                self.active = Some(Active {
                    name: job.name(),
                    result: rx,
                    started: Instant::now(),
                    copying: job.folder.is_some(),
                    path: job.path.clone(),
                    state: state.clone(),
                });
                std::thread::spawn(move || {
                    let progress = |n, t| {
                        state.total.store(t, Ordering::Relaxed);
                        state.done.store(n, Ordering::Relaxed);
                    };
                    let expected = job.expected.as_deref();
                    let result = match &job.folder {
                        Some(to) => {
                            copy_verified(&job.path, to, expected, verify, &state.cancel, progress)
                                .map(|_| None)
                        }
                        None => inspect(&job.path, expected, &state.cancel, progress).map(Some),
                    };
                    let _ = tx.send(result);
                });
            }
        }
        if self.active.is_some() || self.scanning() {
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
        }
    }
}

#[cfg(test)]
mod tests;

fn receive<T>(rx: &mpsc::Receiver<Result<T, Error>>) -> Option<Result<T, Error>> {
    match rx.try_recv() {
        Ok(result) => Some(result),
        Err(mpsc::TryRecvError::Empty) => None,
        Err(mpsc::TryRecvError::Disconnected) => {
            Some(Err(Error::Provider("Worker stopped".into())))
        }
    }
}
