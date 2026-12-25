use bootloom_core::profile::{answer, Profile, Set};
use eframe::egui;
use std::path::PathBuf;

#[derive(Default)]
pub struct Editor {
    file: Option<PathBuf>,
    pub saved: Set,
    draft: Set,
    selected: usize,
    name: String,
    pub error: Option<String>,
}

impl Editor {
    pub fn load() -> Self {
        let mut editor = Self::default();
        let file = eframe::storage_dir("Bootloom").map(|d| d.join("profiles.json"));
        match &file {
            Some(path) if path.exists() => match Set::load(path) {
                Ok(set) => {
                    editor.saved = set;
                    editor.file = file.clone();
                }
                Err(e) => editor.error = Some(format!("{e}. {} was left as is.", path.display())),
            },
            Some(_) => editor.file = file.clone(),
            None => editor.error = Some("No data folder available".into()),
        }
        editor.draft = editor.saved.clone();
        editor.select(0);
        editor
    }

    pub fn dirty(&self) -> bool {
        self.draft != self.saved
    }

    fn select(&mut self, index: usize) {
        self.selected = index;
        self.name = self
            .draft
            .profiles
            .get(index)
            .map(|p| p.name.clone())
            .unwrap_or_default();
    }

    fn save(&mut self) {
        let Some(file) = &self.file else { return };
        let result = file
            .parent()
            .map_or(Ok(()), std::fs::create_dir_all)
            .map_err(Into::into)
            .and_then(|()| self.draft.save(file));
        match result {
            Ok(()) => {
                self.saved = self.draft.clone();
                self.error = None;
            }
            Err(e) => self.error = Some(e.to_string()),
        }
    }

    fn create(&mut self) {
        let name = (1..)
            .map(|n| format!("profile-{n}"))
            .find(|name| {
                !self
                    .draft
                    .profiles
                    .iter()
                    .any(|p| p.name.eq_ignore_ascii_case(name))
            })
            .unwrap_or_default();
        self.draft.profiles.push(Profile {
            name,
            ..Profile::default()
        });
        self.select(self.draft.profiles.len() - 1);
    }

    pub fn show(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            if ui
                .add_enabled(self.file.is_some(), egui::Button::new("New profile"))
                .clicked()
            {
                self.create();
            }
            if ui
                .add_enabled(self.dirty(), egui::Button::new("Save"))
                .clicked()
            {
                self.save();
            }
            if ui
                .add_enabled(self.dirty(), egui::Button::new("Revert"))
                .clicked()
            {
                self.draft = self.saved.clone();
                self.error = None;
                self.select(0);
            }
            if self.dirty() {
                ui.colored_label(ui.visuals().warn_fg_color, "Unsaved changes");
            }
        });
        if let Some(error) = &self.error {
            ui.colored_label(ui.visuals().error_fg_color, error);
        }
        let mut pick = None;
        ui.horizontal_wrapped(|ui| {
            for (i, p) in self.draft.profiles.iter().enumerate() {
                if ui.selectable_label(i == self.selected, &p.name).clicked() {
                    pick = Some(i);
                }
            }
        });
        if let Some(i) = pick {
            self.select(i);
        }
        let Some(current) = self.draft.profiles.get(self.selected).cloned() else {
            ui.label("A profile presets language, keyboard, time zone and computer name for an installer.");
            return;
        };
        ui.separator();
        let mut edited = current.clone();
        let inherited = current
            .extends
            .as_deref()
            .and_then(|parent| self.draft.resolve(parent).ok())
            .unwrap_or_default();
        let (mut rename, mut delete) = (false, false);
        egui::Grid::new("profile")
            .num_columns(2)
            .spacing([16.0, 8.0])
            .show(ui, |ui| {
                ui.label("Name");
                ui.horizontal(|ui| {
                    ui.text_edit_singleline(&mut self.name);
                    rename = ui
                        .add_enabled(self.name != current.name, egui::Button::new("Rename"))
                        .clicked();
                });
                ui.end_row();
                ui.label("Extends");
                egui::ComboBox::from_id_salt("extends")
                    .selected_text(edited.extends.as_deref().unwrap_or("Nothing"))
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut edited.extends, None, "Nothing");
                        for p in self
                            .draft
                            .profiles
                            .iter()
                            .filter(|p| p.name != current.name)
                        {
                            ui.selectable_value(&mut edited.extends, Some(p.name.clone()), &p.name);
                        }
                    });
                ui.end_row();
                ui.label("System");
                let mut kind = edited.target.clone();
                egui::ComboBox::from_id_salt("target")
                    .selected_text(kind.as_deref().unwrap_or(if edited.extends.is_some() {
                        inherited.kind()
                    } else {
                        "windows"
                    }))
                    .show_ui(ui, |ui| {
                        for value in ["windows", "debian", "ubuntu", "fedora"] {
                            ui.selectable_value(&mut kind, Some(value.into()), value);
                        }
                    });
                edited.target = kind;
                ui.end_row();
                let system = edited
                    .target
                    .as_deref()
                    .unwrap_or(inherited.kind())
                    .to_owned();
                let windows = system == "windows";
                let (keys, zone) = if windows {
                    ("0409:00000409", "UTC")
                } else {
                    ("us", "Africa/Cairo")
                };
                let mut field = |label: &str, value: &mut Option<String>, from, example: &str| {
                    ui.label(label);
                    let mut text = value.clone().unwrap_or_default();
                    let hint = match from {
                        Some(v) => format!("{v} (inherited)"),
                        None => format!("e.g. {example}"),
                    };
                    if ui
                        .add(egui::TextEdit::singleline(&mut text).hint_text(hint))
                        .changed()
                    {
                        *value = Some(text).filter(|t| !t.is_empty());
                    }
                    ui.end_row();
                };
                if windows {
                    field(
                        "Architecture",
                        &mut edited.architecture,
                        inherited.architecture,
                        "amd64",
                    );
                    field(
                        "Display language",
                        &mut edited.ui_language,
                        inherited.ui_language,
                        "en-US",
                    );
                }
                if system != "ubuntu" {
                    field(
                        "Computer name",
                        &mut edited.computer_name,
                        inherited.computer_name,
                        "LAB-01",
                    );
                }
                field(
                    "Region format",
                    &mut edited.locale,
                    inherited.locale,
                    "en-US",
                );
                field("Keyboard", &mut edited.keyboard, inherited.keyboard, keys);
                field(
                    "Time zone",
                    &mut edited.time_zone,
                    inherited.time_zone,
                    zone,
                );
                ui.label("");
                delete = ui.button("Delete profile").clicked();
                ui.end_row();
            });
        if edited != current {
            self.draft.profiles[self.selected] = edited;
        }
        if rename {
            match self.draft.rename(&current.name, &self.name) {
                Ok(()) => self.error = None,
                Err(e) => self.error = Some(e.to_string()),
            }
        }
        if delete {
            match self.draft.remove(&current.name) {
                Ok(()) => {
                    self.error = None;
                    self.select(0);
                }
                Err(e) => self.error = Some(e.to_string()),
            }
            return;
        }
        ui.separator();
        let name = &self.draft.profiles[self.selected].name;
        match self.draft.resolve(name).and_then(|p| answer(&p)) {
            Ok(xml) => {
                ui.label("Answer file preview");
                ui.add(
                    egui::TextEdit::multiline(&mut xml.as_str())
                        .code_editor()
                        .desired_width(f32::INFINITY),
                );
            }
            Err(e) => {
                ui.colored_label(ui.visuals().warn_fg_color, e.to_string());
            }
        }
    }
}
