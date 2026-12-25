use bootloom_core::profile::{self, Set};
use bootloom_core::ventoy::{self, Drive};
use eframe::egui;
use std::collections::HashMap;
use std::path::PathBuf;

#[derive(Default)]
pub struct Panel {
    root: Option<PathBuf>,
    drive: Option<Drive>,
    error: Option<String>,
    typed: String,
    chosen: HashMap<String, String>,
}

enum Action {
    Name(String, String),
    Attach(String, String),
    Detach(String, String),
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

    pub fn show(&mut self, ui: &mut egui::Ui, profiles: &Set) {
        ui.label("Open the root folder of a Ventoy drive to see its menu, rename entries and attach setup profiles.");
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
        ui.horizontal(|ui| {
            let edit = egui::TextEdit::singleline(&mut self.typed)
                .hint_text("or type the drive folder")
                .desired_width(420.0);
            let entered =
                ui.add(edit).lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            if (ui.button("Open path").clicked() || entered) && !self.typed.trim().is_empty() {
                self.root = Some(PathBuf::from(self.typed.trim()));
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
        let mut action = None;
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
                        action = Some(Action::Name(image.path.clone(), alias));
                    }
                });
                for template in &image.templates {
                    ui.horizontal_wrapped(|ui| {
                        ui.monospace(template);
                        if ui.button("Detach").clicked() {
                            action = Some(Action::Detach(image.path.clone(), template.clone()));
                        }
                    });
                }
                let lower = image.path.to_ascii_lowercase();
                if !lower.ends_with(".iso") && !lower.ends_with(".wim") {
                    return;
                }
                ui.horizontal(|ui| {
                    let chosen = self.chosen.entry(image.path.clone()).or_default();
                    egui::ComboBox::from_id_salt(&image.path)
                        .selected_text(if chosen.is_empty() {
                            "Setup profile"
                        } else {
                            chosen.as_str()
                        })
                        .show_ui(ui, |ui| {
                            for p in &profiles.profiles {
                                let kind = profiles.resolve(&p.name).map(|r| r.kind().to_owned());
                                let label = format!("{} ({})", p.name, kind.unwrap_or_default());
                                ui.selectable_value(chosen, p.name.clone(), label);
                            }
                        });
                    if ui
                        .add_enabled(!chosen.is_empty(), egui::Button::new("Attach"))
                        .clicked()
                    {
                        action = Some(Action::Attach(image.path.clone(), chosen.clone()));
                    }
                });
            });
        }
        if let Some(action) = action {
            let result = match action {
                Action::Name(image, alias) => ventoy::set_alias(root, &image, &alias),
                Action::Detach(image, template) => {
                    ventoy::set_template(root, &image, &template, false)
                }
                Action::Attach(image, name) => profiles
                    .resolve(&name)
                    .and_then(|p| profile::attach(root, &image, &p).map(|_| ())),
            };
            self.load();
            if let Err(e) = result {
                self.error = Some(e.to_string());
            }
        }
    }
}
