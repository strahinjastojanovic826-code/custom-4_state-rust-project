use eframe::egui;
use std::fs;
use std::path::PathBuf;

pub struct FileManagerApp {
    pub current_path: PathBuf,
    pub status: String,
    pub new_folder_name: String,
}

impl Default for FileManagerApp {
    fn default() -> Self {
        let current_path = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
        Self {
            current_path,
            status: "VFS Aktivan. Pregled diska spreman.".to_string(),
            new_folder_name: String::new(),
        }
    }
}

impl FileManagerApp {
    pub fn ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("📂 Kvartarni File Manager & VFS");
        ui.separator();

        // Navigacijska traka
        ui.horizontal(|ui| {
            if ui.button("⬆️ Viši direktorij").clicked() {
                if let Some(parent) = self.current_path.parent() {
                    self.current_path = parent.to_path_buf();
                    self.status = format!("Prebačeno u: {:?}", self.current_path);
                }
            }
            ui.label(format!("Putanja: {}", self.current_path.display()));
        });

        ui.add_space(5.0);

        // Kreiranje novog foldera
        ui.horizontal(|ui| {
            ui.label("Novi folder:");
            ui.text_edit_singleline(&mut self.new_folder_name);
            if ui.button("📁 Kreiraj").clicked() {
                if !self.new_folder_name.is_empty() {
                    let new_dir = self.current_path.join(&self.new_folder_name);
                    match fs::create_dir(&new_dir) {
                        Ok(_) => {
                            self.status = format!("Kreiran folder: {}", self.new_folder_name);
                            self.new_folder_name.clear();
                        }
                        Err(e) => self.status = format!("Greška: {}", e),
                    }
                }
            }
        });

        ui.separator();

        // Prikaz popisa datoteka i mapa
        let available_height = ui.available_height() - 40.0;
        egui::ScrollArea::vertical()
            .max_height(available_height.max(150.0))
            .show(ui, |ui| {
                if let Ok(entries) = fs::read_dir(&self.current_path) {
                    let mut paths: Vec<_> = entries.filter_map(|e| e.ok()).collect();
                    paths.sort_by_key(|p| !p.path().is_dir()); // Direktoriji idu na vrh

                    for entry in paths {
                        let path = entry.path();
                        let file_name = path.file_name().and_then(|n| n.to_str()).unwrap_or("nepoznato");
                        let is_dir = path.is_dir();

                        ui.horizontal(|ui| {
                            let icon = if is_dir {
                                "📁"
                            } else {
                                match path.extension().and_then(|e| e.to_str()) {
                                    Some("mp3") => "🎵",
                                    Some("mp4") => "🎬",
                                    Some("txt") => "📝",
                                    Some("rs") => "🦀",
                                    _ => "📄",
                                }
                            };

                            if ui.selectable_label(false, format!("{} {}", icon, file_name)).clicked() {
                                if is_dir {
                                    self.current_path = path.clone();
                                    self.status = format!("Ušao u: {}", file_name);
                                } else {
                                    self.status = format!("Odabrana datoteka: {}", file_name);
                                }
                            }

                            // Gumb za brisanje u desnom kutu
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.button("🗑️").clicked() {
                                    let res = if is_dir {
                                        fs::remove_dir_all(&path)
                                    } else {
                                        fs::remove_file(&path)
                                    };
                                    match res {
                                        Ok(_) => self.status = format!("Uspješno obrisano: {}", file_name),
                                        Err(e) => self.status = format!("Greška kod brisanja: {}", e),
                                    }
                                }
                            });
                        });
                    }
                } else {
                    ui.label("Nemam ovlasti za čitanje ovog direktorija.");
                }
            });

        ui.separator();
        ui.label(format!("Status sustava: {}", self.status));
    }
}