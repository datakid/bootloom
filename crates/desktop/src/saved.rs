use crate::jobs::Job;
use bootloom_core::library::{Entry, Library};
use bootloom_core::Report;
use eframe::egui;
use std::path::{Path, PathBuf};

#[derive(Default)]
pub struct Saved {
    library: Option<Library>,
    entries: Vec<Entry>,
    wanted: bool,
    error: Option<String>,
}

fn open() -> Result<Library, String> {
    let dir = eframe::storage_dir("Bootloom").ok_or("No data folder available")?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Library::open(&dir.join("library.db")).map_err(|e| e.to_string())
}

impl Saved {
    pub fn on(&self) -> bool {
        self.wanted
    }

    pub fn set(&mut self, on: bool, history: &[(PathBuf, Report)]) {
        self.wanted = on;
        self.error = None;
        self.library = None;
        self.entries.clear();
        if on {
            match open() {
                Ok(library) => self.library = Some(library),
                Err(e) => self.error = Some(e),
            }
            for (path, report) in history.iter().rev() {
                self.add(path, report);
            }
            self.reload();
        }
    }

    pub fn add(&mut self, path: &Path, report: &Report) {
        if let Some(library) = &mut self.library {
            if let Err(e) = library.add(path, report) {
                self.error = Some(e.to_string());
            }
            self.reload();
        }
    }

    fn reload(&mut self) {
        if let Some(library) = &self.library {
            match library.list() {
                Ok(entries) => self.entries = entries,
                Err(e) => self.error = Some(e.to_string()),
            }
        }
    }

    pub fn show(&mut self, ui: &mut egui::Ui, query: &str) -> Option<Job> {
        if !self.wanted {
            ui.small("To keep images between sessions, turn it on in Settings.");
            return None;
        }
        ui.horizontal(|ui| {
            ui.heading("Saved");
            if ui.button("Rescan paths").clicked() {
                self.reload();
            }
        });
        if let Some(error) = &self.error {
            ui.colored_label(ui.visuals().error_fg_color, error);
        }
        let (mut job, mut forget) = (None, None);
        for entry in &self.entries {
            let label = entry.label.as_deref().unwrap_or("");
            let text = format!("{label} {}", entry.sha256);
            let found = text.to_lowercase().contains(query)
                || entry
                    .locations
                    .iter()
                    .any(|l| l.path.to_string_lossy().to_lowercase().contains(query));
            if !found {
                continue;
            }
            ui.group(|ui| {
                ui.set_min_width(ui.available_width());
                ui.strong(format!("{label}  {} bytes", entry.bytes));
                ui.monospace(&entry.sha256);
                for location in &entry.locations {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(location.path.to_string_lossy());
                        if !location.present {
                            ui.colored_label(ui.visuals().warn_fg_color, "missing or changed");
                        } else if ui.button("Verify").clicked() {
                            job = Some(Job {
                                path: location.path.clone(),
                                expected: Some(entry.sha256.clone()),
                                folder: None,
                            });
                        }
                    });
                }
                if ui.button("Forget").clicked() {
                    forget = Some(entry.sha256.clone());
                }
            });
        }
        if let (Some(sha256), Some(library)) = (forget, &mut self.library) {
            if let Err(e) = library.forget(&sha256) {
                self.error = Some(e.to_string());
            }
            self.reload();
        }
        job
    }
}
