use eframe::egui;

pub struct FileAssociation {
    pub extension: String,
    pub description: String,
    pub default_app: String,
}

pub struct FileAssociationsApp {
    pub associations: Vec<FileAssociation>,
    pub status_msg: Option<String>,
}

impl Default for FileAssociationsApp {
    fn default() -> Self {
        Self {
            associations: vec![
                FileAssociation { extension: ".qtxt".to_string(), description: "Kvartarni Tekstualni Dokument".to_string(), default_app: "Notepad Pro".to_string() },
                FileAssociation { extension: ".qasm".to_string(), description: "Kvartarni Asembler Kod".to_string(), default_app: "Kvartarni Asembler".to_string() },
                FileAssociation { extension: ".qimg".to_string(), description: "Kvartarna Slika / Grafik".to_string(), default_app: "QuatPaint".to_string() },
                FileAssociation { extension: ".qrom".to_string(), description: "Virtualni Disk / ROM Slika".to_string(), default_app: "Virtualni Disk".to_string() },
                FileAssociation { extension: ".qcfg".to_string(), description: "Kvartarna Konfiguracija / Registry".to_string(), default_app: "Quat-RegEdit".to_string() },
            ],
            status_msg: None,
        }
    }
}

impl FileAssociationsApp {
    pub fn ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("🔗 Sustav Povezivanja Datoteka (File Associations)");
        ui.separator();
        ui.label("Definirajte koja aplikacija u Kvartarnom OS-u otvara određenu ekstenziju (Otvori pomoću...).");
        ui.add_space(10.0);

        let available_apps = vec![
            "Notepad Pro",
            "Kvartarni Asembler",
            "QuatPaint",
            "Virtualni Disk",
            "Quat-RegEdit",
            "Terminal",
        ];

        egui::ScrollArea::vertical().max_height(240.0).show(ui, |ui| {
            for (i, assoc) in self.associations.iter_mut().enumerate() {
                ui.group(|ui| {
                    ui.horizontal(|ui| {
                        ui.strong(format!("{} — {}", assoc.extension, assoc.description));
                    });
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        ui.label("Zadana aplikacija:");
                        egui::ComboBox::from_id_salt(format!("app_combo_{}", i))
                            .selected_text(&assoc.default_app)
                            .show_ui(ui, |ui| {
                                for app in &available_apps {
                                    ui.selectable_value(&mut assoc.default_app, (*app).to_string(), *app);
                                }
                            });
                        
                        if ui.button("💾 Spremi vezu").clicked() {
                            self.status_msg = Some(format!("Uspješno povezano: {} -> {}", assoc.extension, assoc.default_app));
                        }
                    });
                });
                ui.add_space(6.0);
            }
        });

        ui.add_space(10.0);
        if let Some(msg) = &self.status_msg {
            ui.colored_label(egui::Color32::from_rgb(0, 220, 120), msg);
        }

        ui.add_space(15.0);
        ui.separator();
        ui.heading("💡 Kontekstni savjet sustava");
        ui.label("Kada u File Manageru kliknete desnom tipkom miša na datoteku, OS automatski čita ove postavke i nudi opciju 'Otvori pomoću...' s odabranom primarnom aplikacijom.");
    }
}