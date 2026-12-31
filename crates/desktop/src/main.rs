#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

mod drive;
mod jobs;
mod profiles;
mod saved;

use bootloom_core::{devices::Node, reference};
use eframe::egui::{self, Color32, RichText, ThemePreference};
use jobs::{Job, Jobs};

const ICON: &[u8] = include_bytes!("../../../assets/brand/png/256.png");
const MINT: Color32 = Color32::from_rgb(56, 217, 197);
const IRIS: Color32 = Color32::from_rgb(140, 158, 255);
const PAGES: [&str; 6] = [
    "Devices",
    "Image library",
    "Drive",
    "Profiles",
    "Activity",
    "Settings",
];

fn main() -> eframe::Result {
    let icon = eframe::icon_data::from_png_bytes(ICON).expect("embedded Bootloom icon");
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_icon(icon)
            .with_inner_size([1100.0, 720.0])
            .with_min_inner_size([760.0, 500.0]),
        ..Default::default()
    };
    let result = eframe::run_native(
        "Bootloom",
        options,
        Box::new(|cc| Ok(Box::new(App::new(cc)))),
    );
    if let Err(error) = &result {
        rfd::MessageDialog::new()
            .set_level(rfd::MessageLevel::Error)
            .set_title("Bootloom could not start")
            .set_description(format!(
                "{error}\n\nThe command line tool, bootloom-cli, still works."
            ))
            .show();
    }
    result
}

struct App {
    jobs: Jobs,
    saved: saved::Saved,
    drive: drive::Panel,
    profiles: profiles::Editor,
    logo: egui::TextureHandle,
    page: usize,
    theme: ThemePreference,
    digest: String,
    filter: String,
    notice: String,
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let ctx = &cc.egui_ctx;
        let rgba = image::load_from_memory(ICON)
            .expect("embedded logo")
            .into_rgba8();
        let logo = ctx.load_texture(
            "bootloom",
            egui::ColorImage::from_rgba_unmultiplied([256, 256], &rgba),
            Default::default(),
        );
        let saved = cc.storage.and_then(|s| s.get_string("theme.v1"));
        let theme = match saved.as_deref() {
            Some("Light") => ThemePreference::Light,
            Some("System") => ThemePreference::System,
            _ => ThemePreference::Dark,
        };
        ctx.set_theme(theme);
        let mut jobs = Jobs::default();
        jobs.refresh(ctx);
        let remember = cc.storage.and_then(|s| s.get_string("remember.v1"));
        let mut saved = saved::Saved::default();
        saved.set(remember.as_deref() == Some("true"), &[]);
        Self {
            jobs,
            saved,
            drive: Default::default(),
            profiles: profiles::Editor::load(),
            logo,
            page: 0,
            theme,
            digest: String::new(),
            filter: String::new(),
            notice: String::new(),
        }
    }

    fn add(&mut self, paths: Vec<std::path::PathBuf>) {
        self.page = 1;
        self.notice.clear();
        let expected = if self.digest.trim().is_empty() {
            None
        } else if paths.len() != 1 {
            self.notice = "With a reference, select one file at a time.".into();
            return;
        } else {
            match reference(&self.digest) {
                Ok(value) => Some(value),
                Err(e) => {
                    self.notice = e.to_string();
                    return;
                }
            }
        };
        for path in paths {
            if self.jobs.pending.len() >= 64 {
                self.notice = "Queue full. Remaining files skipped.".into();
                break;
            }
            self.jobs.enqueue(Job {
                path,
                expected: expected.clone(),
                folder: None,
            });
            self.digest.clear();
        }
    }

    fn devices(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            if ui
                .add_enabled(!self.jobs.scanning(), egui::Button::new("Refresh"))
                .clicked()
            {
                self.jobs.refresh(ui.ctx());
            }
            ui.label("Snapshot only. Classification is not permission to write.");
        });
        if self.jobs.scanning() {
            ui.spinner();
        } else if let Some(reason) = &self.jobs.inventory_error {
            ui.colored_label(ui.visuals().error_fg_color, reason);
        } else if self.jobs.devices.is_empty() {
            ui.label("No disks reported by the operating system.");
        }
        for device in &self.jobs.devices {
            let disk = &device.disk;
            ui.group(|ui| {
                ui.set_min_width(ui.available_width());
                ui.heading(format!(
                    "{}    {}",
                    disk.name,
                    disk.model.as_deref().unwrap_or("")
                ));
                ui.label(format!(
                    "{:?}    /    {}    /    {}    /    {} partitions",
                    device.class,
                    disk.tran.as_deref().unwrap_or("Unknown transport"),
                    size(disk.size),
                    disk.children.len()
                ));
                let (rect, _) = ui.allocate_exact_size(
                    egui::vec2(ui.available_width(), 10.0),
                    egui::Sense::hover(),
                );
                ui.painter()
                    .rect_filled(rect, 3.0, ui.visuals().faint_bg_color);
                let mut x = rect.left();
                for (i, p) in disk.children.iter().enumerate() {
                    let width = rect.width() * (p.size as f64 / disk.size.max(1) as f64) as f32;
                    let end = (x + width).min(rect.right());
                    if end > x {
                        let segment = egui::Rect::from_x_y_ranges(x..=end, rect.y_range());
                        ui.painter().rect_filled(
                            segment,
                            2.0,
                            if i % 2 == 0 { MINT } else { IRIS },
                        );
                    }
                    x = end;
                    partition(ui, p);
                }
                ui.small("Relative sizes, not offsets or free space");
            });
        }
    }

    fn images(&mut self, ui: &mut egui::Ui) {
        ui.label("Drop local images here or browse. Copy verified images to a Ventoy drive to boot them.");
        ui.horizontal(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut self.digest)
                    .hint_text("Optional reference SHA-256")
                    .desired_width(310.0),
            );
            let button =
                egui::Button::new(RichText::new("+  Add image").strong().color(Color32::BLACK))
                    .fill(MINT);
            if ui.add(button).clicked() {
                if let Some(paths) = rfd::FileDialog::new().pick_files() {
                    self.add(paths);
                }
            }
        });
        if !self.notice.is_empty() {
            ui.colored_label(ui.visuals().error_fg_color, &self.notice);
        }
        let idle = self.jobs.progress().is_none();
        let mut verify = !self.jobs.skip_verify;
        if ui
            .add_enabled(idle, egui::Checkbox::new(&mut verify, "Verify after copy"))
            .on_hover_text("Reads the copy back and compares it. Takes longer.")
            .changed()
        {
            self.jobs.skip_verify = !verify;
        }
        if let Some((name, fraction)) = self.jobs.progress() {
            ui.label(name);
            ui.add(egui::ProgressBar::new(fraction).show_percentage());
            if let Some(speed) = self.jobs.speed() {
                ui.label(speed);
            }
            if ui.button("Cancel current").clicked() {
                self.jobs.cancel();
            }
        }
        if !self.jobs.pending.is_empty()
            && ui
                .button(format!("Clear queue ({})", self.jobs.pending.len()))
                .clicked()
        {
            self.jobs.pending.clear();
        }
        if let Some(last) = self.jobs.events.front() {
            ui.small(last);
        }
        ui.separator();
        ui.add(egui::TextEdit::singleline(&mut self.filter).hint_text("Search name or digest"));
        ui.small("Session history • Header signatures do not establish bootability or publisher authenticity.");
        let query = self.filter.to_lowercase();
        let mut copy = None;
        for (path, report) in &self.jobs.history {
            let name = path.file_name().unwrap_or_default().to_string_lossy();
            if !name.to_lowercase().contains(&query) && !report.sha256.contains(&query) {
                continue;
            }
            ui.group(|ui| {
                ui.set_min_width(ui.available_width());
                ui.heading(&*name);
                ui.label(format!(
                    "{}    /    {} bytes",
                    size(report.bytes),
                    report.bytes
                ));
                match report.matches_reference {
                    Some(false) => {
                        ui.colored_label(ui.visuals().error_fg_color, "SHA-256 mismatch")
                    }
                    Some(true) => ui.strong("SHA-256 matches supplied reference"),
                    None => ui.label("SHA-256 • No reference supplied"),
                };
                ui.monospace(&report.sha256);
                if ui.button("Copy digest").clicked() {
                    ui.ctx().copy_text(report.sha256.clone());
                }
                if report.matches_reference != Some(false) && ui.button("Copy to drive…").clicked()
                {
                    if let Some(to) = rfd::FileDialog::new().pick_folder() {
                        copy = Some(Job {
                            path: path.clone(),
                            expected: Some(report.sha256.clone()),
                            folder: Some(to),
                        });
                    }
                }
                if let Some(label) = &report.iso_volume {
                    ui.label(format!("ISO 9660 • {label}"));
                }
                for (present, label) in [
                    (report.udf_marker, "UDF"),
                    (report.el_torito_header, "El Torito"),
                    (report.gpt_signature, "GPT"),
                    (report.mbr_signature, "55 AA"),
                ] {
                    if present {
                        ui.label(format!("{label} signature"));
                    }
                }
                if self
                    .jobs
                    .history
                    .iter()
                    .filter(|(_, r)| r.sha256 == report.sha256)
                    .count()
                    > 1
                {
                    ui.strong("Duplicate digest in session");
                }
            });
        }
        ui.separator();
        if let Some(job) = self.saved.show(ui, &query) {
            self.jobs.enqueue(job);
        }
        if let Some(job) = copy {
            self.jobs.enqueue(job);
        }
    }
}

fn partition(ui: &mut egui::Ui, p: &Node) {
    let mounts: Vec<_> = p.mountpoints.iter().flatten().flatten().cloned().collect();
    ui.monospace(format!(
        "{}    {}    {}    {}",
        p.name,
        size(p.size),
        p.fstype.as_deref().unwrap_or(""),
        mounts.join(", ")
    ));
}

fn size(bytes: u64) -> String {
    format!("{:.2} GiB", bytes as f64 / 1073741824.0)
}

impl eframe::App for App {
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        storage.set_string("theme.v1", format!("{:?}", self.theme));
        storage.set_string("remember.v1", self.saved.on().to_string());
    }

    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        self.jobs.poll(ctx);
        if ctx.input(|i| i.viewport().close_requested()) && self.profiles.dirty() {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.page = 3;
            self.profiles.error = Some("Save or revert your profiles before closing.".into());
        }
        for (path, report) in std::mem::take(&mut self.jobs.fresh) {
            self.saved.add(&path, &report);
        }
        let dropped: Vec<_> = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .filter_map(|f| f.path.clone())
                .collect()
        });
        if !dropped.is_empty() {
            self.add(dropped);
        }
        let dark = ctx.style().visuals.dark_mode;
        ctx.style_mut(|s| {
            s.spacing.item_spacing = egui::vec2(10.0, 12.0);
            s.spacing.button_padding = egui::vec2(14.0, 8.0);
            if dark {
                s.visuals.panel_fill = Color32::from_rgb(16, 21, 29);
                s.visuals.window_fill = Color32::from_rgb(20, 27, 36);
                s.visuals.selection.bg_fill = Color32::from_rgb(28, 66, 68);
                s.visuals.hyperlink_color = MINT;
            }
        });
        egui::SidePanel::left("sidebar")
            .exact_width(196.0)
            .resizable(false)
            .show(ctx, |ui| {
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    ui.image((self.logo.id(), egui::vec2(40.0, 40.0)));
                    ui.label(RichText::new("Bootloom").size(23.0).strong());
                });
                ui.small("One drive. Every setup.");
                ui.separator();
                for (i, page) in PAGES.iter().enumerate() {
                    ui.selectable_value(&mut self.page, i, *page);
                }
                ui.separator();
                ui.colored_label(
                    if dark { MINT } else { Color32::DARK_GREEN },
                    "NO RAW WRITES",
                );
                ui.small(env!("CARGO_PKG_VERSION"));
                if self.jobs.progress().is_some() {
                    ui.label("Working…");
                }
            });
        let mut panel = egui::Frame::central_panel(&ctx.style()).inner_margin(24);
        if dark {
            panel.fill = Color32::from_rgb(13, 17, 23);
        }
        egui::CentralPanel::default().frame(panel).show(ctx, |ui| {
            ui.label(RichText::new(PAGES[self.page]).size(28.0).strong());
            egui::ScrollArea::vertical()
                .id_salt(self.page)
                .show(ui, |ui| match self.page {
                    0 => self.devices(ui),
                    1 => self.images(ui),
                    2 => self.drive.show(ui, &self.profiles.saved),
                    3 => self.profiles.show(ui),
                    4 => {
                        for event in &self.jobs.events {
                            ui.label(event);
                        }
                    }
                    _ => {
                        ui.heading("Appearance");
                        for (theme, label) in [
                            (ThemePreference::Dark, "Dark"),
                            (ThemePreference::Light, "Light"),
                            (ThemePreference::System, "System"),
                        ] {
                            if ui.radio_value(&mut self.theme, theme, label).changed() {
                                ctx.set_theme(theme);
                            }
                        }
                        ui.heading("Library");
                        let mut remember = self.saved.on();
                        if ui
                            .checkbox(&mut remember, "Remember images between sessions")
                            .changed()
                        {
                            self.saved.set(remember, self.jobs.history.make_contiguous());
                        }
                        ui.label("Saves file paths, sizes and digests on this computer. Turning it off keeps what is already saved.");
                    }
                });
        });
        if !self.jobs.pending.is_empty() {
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
        }
    }
}
