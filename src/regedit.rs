use eframe::egui;

#[derive(Clone)]
pub struct RegEntry {
    pub name: String,
    pub kind: String,
    pub value: String,
}

pub struct RegEditApp {
    pub selected_hive: usize,
    pub hives: Vec<String>,
    pub entries: Vec<Vec<RegEntry>>,
    pub new_name: String,
    pub new_value: String,
    pub status: String,
}

impl Default for RegEditApp {
    fn default() -> Self {
        let hives = vec![
            "HKEY_QUAT_MACHINE".to_string(),
            "HKEY_QUAT_USER".to_string(),
            "HKEY_QUAT_CLASSES".to_string(),
            "HKEY_QUAT_CURRENT_CONFIG".to_string(),
        ];

        let entries = vec![
            vec![
                RegEntry { name: "BaseProcessorFreq".to_string(), kind: "QUAT_DWORD".to_string(), value: "3312 (Base-4)".to_string() },
                RegEntry { name: "SystemTheme".to_string(), kind: "QUAT_STRING".to_string(), value: "NeonGreen".to_string() },
                RegEntry { name: "MaxQuatRegisters".to_string(), kind: "QUAT_BYTE".to_string(), value: "10".to_string() },
            ],
            vec![
                RegEntry { name: "CurrentUser".to_string(), kind: "QUAT_STRING".to_string(), value: "QuatMaster_99".to_string() },
                RegEntry { name: "ActiveShell".to_string(), kind: "QUAT_STRING".to_string(), value: "QuatOS-Window-Manager".to_string() },
            ],
            vec![
                RegEntry { name: ".qasm".to_string(), kind: "QUAT_STRING".to_string(), value: "QuatAssemblyFile".to_string() },
                RegEntry { name: ".qimg".to_string(), kind: "QUAT_STRING".to_string(), value: "QuatPaintImage".to_string() },
            ],
            vec![
                RegEntry { name: "CurrentBase".to_string(), kind: "QUAT_DWORD".to_string(), value: "4".to_string() },
                RegEntry { name: "SafeMode".to_string(), kind: "QUAT_BYTE".to_string(), value: "0".to_string() },
            ],
        ];

        Self {
            selected_hive: 0,
            hives,
            entries,
            new_name: String::new(),
            new_value: String::new(),
            status: "Registar spreman. Pažljivo s vrijednostima u bazi 4!".to_string(),
        }
    }
}

impl RegEditApp {
    pub fn ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("🛠️ Kvartarni Registry Editor (Quat-RegEdit)");
        ui.separator();
        ui.label("Centralna baza konfiguracije Kvartarnog OS-a. Mijenjajte na vlastitu odgovornost!");

        ui.add_space(8.0);

        ui.horizontal(|ui| {
            // Lijeva strana: Hives (glavne grane)
            ui.vertical(|ui| {
                ui.set_width(170.0);
                ui.heading("Hive Grane");
                ui.separator();
                for (i, hive) in self.hives.iter().enumerate() {
                    if ui.selectable_label(self.selected_hive == i, hive).clicked() {
                        self.selected_hive = i;
                        self.status = format!("Učitana grana: {}", hive);
                    }
                }
            });

            ui.separator();

            // Desna strana: Ključevi i vrijednosti
            ui.vertical(|ui| {
                ui.heading(format!("Ključevi: {}", self.hives[self.selected_hive]));
                ui.separator();

                let current_entries = &mut self.entries[self.selected_hive];

                egui::ScrollArea::vertical().max_height(160.0).show(ui, |ui| {
                    egui::Grid::new("reg_grid").striped(true).show(ui, |ui| {
                        ui.label("Naziv");
                        ui.label("Tip");
                        ui.label("Vrijednost");
                        ui.label("Akcija");
                        ui.end_row();

                        let mut delete_idx = None;
                        for (idx, entry) in current_entries.iter().enumerate() {
                            ui.label(&entry.name);
                            ui.label(&entry.kind);
                            ui.label(&entry.value);
                            if ui.button("🗑️ Obriši").clicked() {
                                delete_idx = Some(idx);
                            }
                            ui.end_row();
                        }

                        if let Some(idx) = delete_idx {
                            current_entries.remove(idx);
                            self.status = "Ključ uspješno obrisan iz registra.".to_string();
                        }
                    });
                });

                ui.add_space(8.0);
                ui.separator();
                ui.heading("Novi ključ registra");
                
                ui.horizontal(|ui| {
                    ui.label("Naziv:");
                    ui.text_edit_singleline(&mut self.new_name);
                });
                ui.horizontal(|ui| {
                    ui.label("Vrijednost:");
                    ui.text_edit_singleline(&mut self.new_value);
                });

                if ui.button("➕ Dodaj u Registar").clicked() {
                    if !self.new_name.is_empty() {
                        current_entries.push(RegEntry {
                            name: self.new_name.clone(),
                            kind: "QUAT_STRING".to_string(),
                            value: self.new_value.clone(),
                        });
                        self.status = format!("Dodan novi ključ: {}", self.new_name);
                        self.new_name.clear();
                        self.new_value.clear();
                    } else {
                        self.status = "Greška: Naziv ključa ne smije biti prazan!".to_string();
                    }
                }
            });
        });

        ui.add_space(10.0);
        ui.separator();
        ui.colored_label(egui::Color32::from_rgb(255, 230, 0), format!("Status: {}", self.status));
    }
}