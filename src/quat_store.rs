use eframe::egui;

#[derive(Clone)]
pub struct QuatPackage {
    pub name: String,
    pub version: String,
    pub category: String,
    pub size_qbytes: u32, // Veličina u Kvartarnim Bajtovima
    pub description: String,
    pub installed: bool,
    pub has_update: bool,
    pub verified: bool,
}

pub struct QuatStoreApp {
    pub packages: Vec<QuatPackage>,
    pub search_query: String,
    pub selected_category: String,
    pub repository_url: String,
    pub parallel_streams: u8, // Max 4 za bazu 4
    pub auto_pay_royalties: bool,
    pub allow_unsigned: bool,
    pub download_progress: f32,
    pub active_download: Option<String>,
    pub active_tab: usize,
    pub logs: Vec<String>,
}

impl Default for QuatStoreApp {
    fn default() -> Self {
        Self {
            packages: vec![
                QuatPackage {
                    name: "libshakira-hips-v4.2".into(),
                    version: "4.2.0".into(),
                    category: "Audio".into(),
                    size_qbytes: 1024,
                    description: "Detektor polaganja kuka i zvučna biblioteka za Quat-Royalties.".into(),
                    installed: true,
                    has_update: true,
                    verified: true,
                },
                QuatPackage {
                    name: "quat-doom-hd-base4".into(),
                    version: "1.0.4".into(),
                    category: "Games".into(),
                    size_qbytes: 4096,
                    description: "Legendarni DOOM portovan na 4^2 matrični raster drajver.".into(),
                    installed: false,
                    has_update: false,
                    verified: true,
                },
                QuatPackage {
                    name: "base4-asm-toolkit".into(),
                    version: "0.9.1".into(),
                    category: "Dev".into(),
                    size_qbytes: 512,
                    description: "Kompajler i dekompajler za QuatScript asemblerske instrukcije.".into(),
                    installed: true,
                    has_update: false,
                    verified: true,
                },
                QuatPackage {
                    name: "quantum-defrag-ultra".into(),
                    version: "2.1.0".into(),
                    category: "System".into(),
                    size_qbytes: 256,
                    description: "Optimizator kvartarnih blokova memorije na disku.".into(),
                    installed: false,
                    has_update: false,
                    verified: false,
                },
                QuatPackage {
                    name: "chiptune-synth-presets".into(),
                    version: "1.4.0".into(),
                    category: "Audio".into(),
                    size_qbytes: 128,
                    description: "4-bitni sinusni i kvadratni zvučni kanali za QuatSynth.".into(),
                    installed: true,
                    has_update: true,
                    verified: true,
                },
                QuatPackage {
                    name: "quatnet-p2p-node".into(),
                    version: "0.4.4".into(),
                    category: "Network".into(),
                    size_qbytes: 2048,
                    description: "Mrežni protokol za razmenu baze 4 sa ostalim nodovima u mreži.".into(),
                    installed: false,
                    has_update: false,
                    verified: true,
                },
            ],
            search_query: String::new(),
            selected_category: "Sve".into(),
            repository_url: "qpm://repo.base4.org/mainnet".into(),
            parallel_streams: 4,
            auto_pay_royalties: true,
            allow_unsigned: false,
            download_progress: 0.0,
            active_download: None,
            active_tab: 0,
            logs: vec!["QPM (Quat Package Manager) 1.0 pokrenut.".into()],
        }
    }
}

impl QuatStoreApp {
    pub fn ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("🛒 Quat-Store (QPM Package Manager)");
        ui.label("Zvanični centar za softver i biblioteke Kvartarnog OS-a");
        ui.separator();

        // SIMULACIJA SKIDANJA PAKETA AKO JE POKRENUTO
        if let Some(ref pkg_name) = self.active_download.clone() {
            ui.group(|ui| {
                ui.label(format!("⬇️ Preuzimanje i instalacija: {}", pkg_name));
                ui.add(egui::ProgressBar::new(self.download_progress).show_percentage());
            });
            self.download_progress += 0.04;
            if self.download_progress >= 1.0 {
                if let Some(pkg) = self.packages.iter_mut().find(|p| p.name == *pkg_name) {
                    pkg.installed = true;
                    pkg.has_update = false;
                }
                self.logs.push(format!("✅ Uspešno instaliran paket: {}", pkg_name));
                self.active_download = None;
                self.download_progress = 0.0;
            }
            ui.add_space(5.0);
        }

        // --- GLAVNI TABOVI ---
        ui.horizontal(|ui| {
            if ui.selectable_label(self.active_tab == 0, "📦 Store Katalog").clicked() { self.active_tab = 0; }
            if ui.selectable_label(self.active_tab == 1, "⚡ Instalirani Paketi").clicked() { self.active_tab = 1; }
            if ui.selectable_label(self.active_tab == 2, "⚙️ QPM Podešavanja").clicked() { self.active_tab = 2; }
            if ui.selectable_label(self.active_tab == 3, "📊 Keš & Audit Log").clicked() { self.active_tab = 3; }
        });
        ui.separator();

        // --- TAB 0: KATALOG ---
        if self.active_tab == 0 {
            // Pretraga i Kategorije
            ui.horizontal(|ui| {
                ui.label("🔍 Pretraga:");
                ui.text_edit_singleline(&mut self.search_query);

                ui.separator();
                ui.label("Kategorija:");
                egui::ComboBox::from_id_source("cat_combo")
                    .selected_text(&self.selected_category)
                    .show_ui(ui, |ui| {
                        for cat in ["Sve", "System", "Audio", "Games", "Dev", "Network"] {
                            ui.selectable_value(&mut self.selected_category, cat.to_string(), cat);
                        }
                    });
            });

            ui.add_space(8.0);

            // Prikaz paketa
            egui::ScrollArea::vertical().max_height(280.0).show(ui, |ui| {
                for i in 0..self.packages.len() {
                    let pkg = self.packages[i].clone();

                    // Filteri
                    if !self.search_query.is_empty() && !pkg.name.to_lowercase().contains(&self.search_query.to_lowercase()) {
                        continue;
                    }
                    if self.selected_category != "Sve" && pkg.category != self.selected_category {
                        continue;
                    }

                    ui.group(|ui| {
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.horizontal(|ui| {
                                    ui.label(egui::RichText::new(&pkg.name).strong());
                                    ui.label(egui::RichText::new(format!("v{}", pkg.version)).small());
                                    if pkg.verified {
                                        ui.label(egui::RichText::new("✔ Base-4 Verified").color(egui::Color32::GREEN).small());
                                    } else {
                                        ui.label(egui::RichText::new("⚠️ Unverified").color(egui::Color32::RED).small());
                                    }
                                });
                                ui.label(&pkg.description);
                                ui.label(egui::RichText::new(format!("Kategorija: {} | Veličina: {} Q-KB", pkg.category, pkg.size_qbytes)).weak().small());
                            });

                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if pkg.installed {
                                    if pkg.has_update {
                                        if ui.button("🔄 Ažuriraj").clicked() {
                                            self.active_download = Some(pkg.name.clone());
                                            self.download_progress = 0.0;
                                        }
                                    } else if ui.button("🗑 Ukloni").clicked() {
                                        self.packages[i].installed = false;
                                        self.logs.push(format!("🗑 Uklonjen paket: {}", pkg.name));
                                    }
                                } else if ui.button("⬇️ Instaliraj").clicked() {
                                    if !pkg.verified && !self.allow_unsigned {
                                        self.logs.push(format!("❌ Instalacija odbijena: {} nije verifikovan!", pkg.name));
                                    } else {
                                        self.active_download = Some(pkg.name.clone());
                                        self.download_progress = 0.0;
                                    }
                                }
                            });
                        });
                    });
                }
            });
        }

        // --- TAB 1: INSTALIRANI PAKETI ---
        if self.active_tab == 1 {
            ui.label("Pregled trenutno instaliranih modul paketa:");
            let installed_count = self.packages.iter().filter(|p| p.installed).count();
            ui.label(format!("Ukupno instalirano: {} paketa", installed_count));
            ui.add_space(5.0);

            egui::ScrollArea::vertical().max_height(250.0).show(ui, |ui| {
                for i in 0..self.packages.len() {
                    if self.packages[i].installed {
                        let pkg = self.packages[i].clone();
                        ui.group(|ui| {
                            ui.horizontal(|ui| {
                                ui.label(egui::RichText::new(&pkg.name).strong());
                                ui.label(format!("(v{})", pkg.version));
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    if ui.button("❌ Deinstaliraj").clicked() {
                                        self.packages[i].installed = false;
                                        self.logs.push(format!("Uklonjen: {}", pkg.name));
                                    }
                                });
                            });
                        });
                    }
                }
            });
        }

        // --- TAB 2: PODEŠAVANJA REPOZITORIJUMA ---
        if self.active_tab == 2 {
            ui.label("⚙️ QPM Konfiguracija:");
            ui.add_space(5.0);

            ui.horizontal(|ui| {
                ui.label("Repozitorijum URL:");
                ui.text_edit_singleline(&mut self.repository_url);
            });

            ui.add_space(5.0);
            ui.horizontal(|ui| {
                ui.label("Paralelni strimovi preuzimanja (1-4):");
                ui.add(egui::Slider::new(&mut self.parallel_streams, 1..=4));
            });

            ui.checkbox(&mut self.auto_pay_royalties, "Automatska uplate 50% Q-Tax poreza Shakiri pri preuzimanju");
            ui.checkbox(&mut self.allow_unsigned, "Dozvoli instalaciju neverifikovanih (Unverified) Baza-4 paketa");

            ui.add_space(10.0);
            if ui.button("🔄 Osveži bazu repozitorijuma").clicked() {
                self.logs.push("Synchronizing QPM database with mainnet... Done.".into());
            }
        }

        // --- TAB 3: KEŠ & AUDIT LOG ---
        if self.active_tab == 3 {
            ui.horizontal(|ui| {
                if ui.button("🧹 Očisti QPM Keš").clicked() {
                    self.logs.push("QPM Paket keš uspešno očišćen.".into());
                }
                if ui.button("🔍 Proveri integritet Baze 4").clicked() {
                    self.logs.push("Integrity check complete: All Base-4 registers aligned.".into());
                }
            });

            ui.separator();
            ui.label("📋 Transakcioni Log QPM-a:");
            egui::ScrollArea::vertical().max_height(180.0).show(ui, |ui| {
                for log in self.logs.iter().rev() {
                    ui.label(egui::RichText::new(log).monospace().small());
                }
            });
        }
    }
}