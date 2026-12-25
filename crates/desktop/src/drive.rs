use bootloom_core::ventoy::{self, Drive};
use eframe::egui;
use std::path::PathBuf;

#[derive(Default)]
pub struct Panel {
    root: Option<PathBuf>,
    drive: Option<Drive>,
    error: Option<String>,
}

impl Panel {
    fn load(&mut self) {
        self.drive = None;
        self.error = None;
        if let Some(root) = &self.root {
            match ventoy::scan(root) {
                Ok(drive) => self.drive = Some(drive),
                Err(e) => self.error = Some(e.to_string()),
            }
        }
    }

    pub fn show(&mut self, ui: &mut egui::Ui) {
        ui.label("Open the root folder of a Ventoy drive to see its menu and rename entries.");
        ui.horizontal(|ui| {
            if ui.button("Open drive…").clicked() {
                if let Some(root) = rfd::FileDialog::new().pick_folder() {
                    self.root = Some(root);
                    self.load();
                }
            }
            if self.root.is_some() && ui.button("Rescan").clicked() {
                self.load();
            }
        });
        if let Some(error) = &self.error {
            ui.colored_label(ui.visuals().error_fg_color, error);
        }
        let (Some(root), Some(drive)) = (&self.root, &mut self.drive) else {
            return;
        };
        ui.small(root.to_string_lossy());
        for warning in &drive.warnings {
            ui.colored_label(ui.visuals().warn_fg_color, warning);
        }
        if !drive.sections.is_empty() {
            ui.small(format!("ventoy.json: {}", drive.sections.join(", ")));
        }
        if drive.images.is_empty() {
            ui.label("No images found.");
        }
        let mut save = None;
        for image in &mut drive.images {
            ui.group(|ui| {
                ui.set_min_width(ui.available_width());
                ui.strong(&image.path);
                ui.small(format!("{} bytes", image.bytes));
                ui.horizontal(|ui| {
                    let mut alias = image.alias.clone().unwrap_or_default();
                    let edit = egui::TextEdit::singleline(&mut alias)
                        .hint_text("Menu name")
                        .desired_width(310.0);
                    if ui.add(edit).changed() {
                        image.alias = Some(alias.clone());
                    }
                    if ui.button("Save name").clicked() {
                        save = Some((image.path.clone(), alias));
                    }
                });
            });
        }
        if let Some((image, alias)) = save {
            let result = ventoy::set_alias(root, &image, &alias);
            self.load();
            if let Err(e) = result {
                self.error = Some(e.to_string());
            }
        }
    }
}
