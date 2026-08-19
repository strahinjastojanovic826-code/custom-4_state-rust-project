use eframe::egui;

#[derive(Clone, PartialEq)]
pub enum ModStatus {
    Loaded,
    Unloaded,
    Error(String),
}

#[derive(Clone)]
pub struct QuatModule {
    pub id: String,
    pub name: String,
    pub version: String,
    pub author: String,
    pub description: String,
    pub base4_signature: String,
    pub status: ModStatus,
    pub memory_footprint_kb: usize,
    pub bus_channel: usize, // Koji Quat-Bus kanal koristi (0..3)
}

pub struct QuatModApp {
    pub modules: Vec<QuatModule>,
    pub selected_mod_id: Option<String>,
    pub new_mod_name: String,
    pub new_mod_author: String,
    pub new_mod_desc: String,
    pub target_bus_channel: usize,
    pub status_message: String,
}

impl Default for QuatModApp {
    fn default() -> Self {
        Self {
            modules: vec![
                QuatModule {
                    id: "mod_gfx_accelerator".to_string(),
                    name: "Quat-3D Hardware Accel".to_string(),
                    version: "1.0.4".to_string(),
                    author: "QuatCore Devs".to_string(),
                    description: "Hardversko ubrzanje za Compiz 3D i Quat-Paint.".to_string(),
                    base4_signature: "0123-3210-2211".to_string(),
                    status: ModStatus::Loaded,
                    memory_footprint_kb: 512,
                    bus_channel: 0,
                },
                QuatModule {
                    id: "mod_crypto_b4".to_string(),
                    name: "Baza-4 Hash Enkripcija".to_string(),
                    version: "2.1.0".to_string(),
                    author: "CryptoQ".to_string(),
                    description: "Kriptografski potpis za Quat-Web i MESH pakete.".to_string(),
                    base4_signature: "3321-0012-3012".to_string(),
                    status: ModStatus::Loaded,
                    memory_footprint_kb: 256,
                    bus_channel: 1,
                },
                QuatModule {
                    id: "mod_synth_wave".to_string(),
                    name: "Quat-Audio Synthesizer".to_string(),
                    version: "0.9.1".to_string(),
                    author: "AudioLab".to_string(),
                    description: "Generator kvartarnih zvučnih valova i melodija.".to_string(),
                    base4_signature: "1122-3300-1203".to_string(),
                    status: ModStatus::Unloaded,
                    memory_footprint_kb: 128,
                    bus_channel: 2,
                },
            ],
            selected_mod_id: None,
            new_mod_name: "Moj_Custom_Plugin".to_string(),
            new_mod_author: "Korisnik".to_string(),
            new_mod_desc: "Novi dinamički modul za sustav.".to_string(),
            target_bus_channel: 3,
            status_message: "Quat-Mod Manager spreman. Dinamički učitavač modulâ aktivan.".to_string(),
        }
    }
}

impl QuatModApp {
    pub fn load_module(&mut self, id: &str) {
        if let Some(m) = self.modules.iter_mut().find(|m| m.id == id) {
            m.status = ModStatus::Loaded;
            self.status_message = format!("Modul '{}' je uspješno učitan u memoriju!", m.name);
        }
    }

    pub fn unload_module(&mut self, id: &str) {
        if let Some(m) = self.modules.iter_mut().find(|m| m.id == id) {
            m.status = ModStatus::Unloaded;
            self.status_message = format!("Modul '{}' je izbačen iz memorije.", m.name);
        }
    }

    pub fn add_custom_module(&mut self) {
        if self.new_mod_name.trim().is_empty() {
            return;
        }

        let next_idx = self.modules.len();
        let mod_id = format!("mod_custom_{}", next_idx);
        
        self.modules.push(QuatModule {
            id: mod_id.clone(),
            name: self.new_mod_name.trim().to_string(),
            version: "1.0.0".to_string(),
            author: self.new_mod_author.trim().to_string(),
            description: self.new_mod_desc.trim().to_string(),
            base4_signature: format!("{:04}-{:04}-0000", (next_idx * 123) % 4444, (next_idx * 321) % 4444),
            status: ModStatus::Loaded,
            memory_footprint_kb: 320,
            bus_channel: self.target_bus_channel,
        });

        self.status_message = format!("Novi `.qmod` paket '{}' uspješno instaliran!", self.new_mod_name);
        self.new_mod_name.clear();
    }

    pub fn ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("🧩 Quat-Mod (Dynamic Plugin & Extension System)");
        ui.separator();
        ui.label("Upravljanje dodacima, drajverima i dinamičkim modulima (.qmod)");
        ui.add_space(8.0);

        // 1. Forma za dodavanje / učitavanje novog modula
        ui.group(|ui| {
            ui.strong("📦 Učitaj novi `.qmod` modul:");
            ui.horizontal(|ui| {
                ui.label("Naziv:");
                ui.add(egui::TextEdit::singleline(&mut self.new_mod_name).desired_width(120.0));

                ui.label("Autor:");
                ui.add(egui::TextEdit::singleline(&mut self.new_mod_author).desired_width(100.0));

                ui.label("Sabirnica:");
                egui::ComboBox::from_id_salt("mod_bus_ch")
                    .selected_text(format!("BUS_{}", self.target_bus_channel))
                    .show_ui(ui, |ui| {
                        for c in 0..4 {
                            ui.selectable_value(&mut self.target_bus_channel, c, format!("BUS_{}", c));
                        }
                    });
            });

            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label("Opis:");
                ui.add(egui::TextEdit::singleline(&mut self.new_mod_desc).desired_width(280.0));

                if ui.button("⚡ Instaliraj Modul").clicked() {
                    self.add_custom_module();
                }
            });
        });

        ui.add_space(10.0);

        // 2. Popis instaliranih modula
        ui.strong("📚 Instalirani Moduli i Ekstenzije:");
        ui.add_space(4.0);

        egui::ScrollArea::vertical()
            .max_height(240.0)
            .show(ui, |ui| {
                let mut action_load = None;
                let mut action_unload = None;

                for m in &self.modules {
                    ui.group(|ui| {
                        ui.horizontal(|ui| {
                            ui.strong(&m.name);
                            ui.label(format!("v{}", m.version));
                            ui.colored_label(egui::Color32::GRAY, format!("by {}", m.author));

                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                match &m.status {
                                    ModStatus::Loaded => {
                                        ui.colored_label(egui::Color32::GREEN, "● UČITAN");
                                        if ui.small_button("Isključi").clicked() {
                                            action_unload = Some(m.id.clone());
                                        }
                                    }
                                    ModStatus::Unloaded => {
                                        ui.colored_label(egui::Color32::GRAY, "○ ISKLJUČEN");
                                        if ui.small_button("Učitaj").clicked() {
                                            action_load = Some(m.id.clone());
                                        }
                                    }
                                    ModStatus::Error(err) => {
                                        ui.colored_label(egui::Color32::RED, format!("❌ Greška: {}", err));
                                    }
                                }
                            });
                        });

                        ui.label(&m.description);

                        ui.horizontal(|ui| {
                            ui.small(format!("🔑 Baza-4 Potpis: [{}]", m.base4_signature));
                            ui.add_space(10.0);
                            ui.small(format!("💾 RAM: {} KB", m.memory_footprint_kb));
                            ui.add_space(10.0);
                            ui.small(format!("🚌 Kanal: BUS_{}", m.bus_channel));
                        });
                    });
                    ui.add_space(4.0);
                }

                if let Some(id) = action_load {
                    self.load_module(&id);
                }
                if let Some(id) = action_unload {
                    self.unload_module(&id);
                }
            });

        ui.add_space(10.0);
        ui.separator();

        // Statistika
        let active_count = self.modules.iter().filter(|m| m.status == ModStatus::Loaded).count();
        let total_ram: usize = self.modules.iter().filter(|m| m.status == ModStatus::Loaded).map(|m| m.memory_footprint_kb).sum();

        ui.horizontal(|ui| {
            ui.label(format!("📊 Aktivno modula: {} / {}", active_count, self.modules.len()));
            ui.add_space(20.0);
            ui.label(format!("🧠 Zauzeće memorije modula: {} KB", total_ram));
        });

        ui.add_space(4.0);
        ui.colored_label(egui::Color32::from_rgb(0, 220, 120), &self.status_message);
    }
}