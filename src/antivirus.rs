use eframe::egui;

#[derive(Clone)]
pub struct Threat {
    pub name: String,
    pub severity: String,
    pub path: String,
}

pub struct AntivirusApp {
    pub threats: Vec<Threat>,
    pub is_scanning: bool,
    pub progress: f32,
    pub status: String,
    pub quarantined_count: usize,
}

impl Default for AntivirusApp {
    fn default() -> Self {
        let threats = vec![
            Threat { name: "Trojan.Base4.BinaryInfiltrator".to_string(), severity: "Visoka".to_string(), path: "C:/QuatSys/System32/bin4.dll".to_string() },
            Threat { name: "Worm.Triton.Spillover".to_string(), severity: "Srednja".to_string(), path: "C:/Users/QuatMaster/Downloads/patch_v3.qasm".to_string() },
            Threat { name: "Adware.BipolarBit".to_string(), severity: "Niska".to_string(), path: "C:/QuatSys/Temp/popup_ads.qimg".to_string() },
        ];
        Self {
            threats,
            is_scanning: false,
            progress: 0.0,
            status: "Sustav nije skeniran od jučer. Preporučuje se brzo čišćenje.".to_string(),
            quarantined_count: 0,
        }
    }
}

impl AntivirusApp {
    pub fn ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("🛡️ Kvartarni Antivirus (Quat-Guard)");
        ui.separator();
        ui.label("Čuva tvoje kvartarne bitove od digitalnih nametnika i mutiranih bajtova!");

        ui.add_space(8.0);

        ui.horizontal(|ui| {
            if ui.button("🔍 Pokreni Dubinsko Skeniranje").clicked() && !self.is_scanning {
                self.is_scanning = true;
                self.progress = 0.0;
                self.status = "Skeniram kvartarne sektore i registre...".to_string();
            }
            if ui.button("⚡ Brzi Scan").clicked() && !self.is_scanning {
                self.is_scanning = true;
                self.progress = 0.0;
                self.status = "Izvršavam brzu provjeru radne memorije...".to_string();
            }
        });

        ui.add_space(8.0);

        if self.is_scanning {
            self.progress += 0.03;
            if self.progress >= 1.0 {
                self.progress = 1.0;
                self.is_scanning = false;
                self.status = format!("Skeniranje završeno! Pronađeno {} prijetnji.", self.threats.len());
            }
        }

        ui.add(egui::ProgressBar::new(self.progress).show_percentage());
        ui.add_space(10.0);

        ui.heading("Pronađene Prijetnje:");
        ui.separator();

        if self.threats.is_empty() {
            ui.colored_label(egui::Color32::from_rgb(0, 255, 120), "✨ Sustav je potpuno čist i siguran!");
        } else {
            egui::ScrollArea::vertical().max_height(140.0).show(ui, |ui| {
                egui::Grid::new("threats_grid").striped(true).show(ui, |ui| {
                    ui.label("Naziv prijetnje");
                    ui.label("Rizik");
                    ui.label("Putanja");
                    ui.label("Akcija");
                    ui.end_row();

                    let mut remove_idx = None;
                    for (idx, threat) in self.threats.iter().enumerate() {
                        ui.label(&threat.name);
                        ui.colored_label(
                            if threat.severity == "Visoka" { egui::Color32::from_rgb(220, 38, 38) } else { egui::Color32::from_rgb(255, 230, 0) },
                            &threat.severity
                        );
                        ui.label(&threat.path);
                        if ui.button("🔒 Izoliraj").clicked() {
                            remove_idx = Some(idx);
                        }
                        ui.end_row();
                    }

                    if let Some(idx) = remove_idx {
                        let removed = self.threats.remove(idx);
                        self.quarantined_count += 1;
                        self.status = format!("Prijetnja '{}' uspješno premještena u karantenu!", removed.name);
                    }
                });
            });
        }

        ui.add_space(10.0);
        ui.separator();
        ui.horizontal(|ui| {
            ui.label(format!("Status: {}", self.status));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(format!("U karanteni: {}", self.quarantined_count));
            });
        });
    }
}