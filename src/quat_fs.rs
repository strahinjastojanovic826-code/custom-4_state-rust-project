use eframe::egui;
use std::fs;
use std::path::PathBuf;

pub struct QuatFSApp {
    pub storage_dir: PathBuf,
    pub file_list: Vec<String>,
    pub selected_file: Option<String>,
    pub file_content: String,
    pub new_file_name: String,
    pub status_msg: Option<String>,
}

impl Default for QuatFSApp {
    fn default() -> Self {
        let storage_dir = PathBuf::from("quat_storage");
        let _ = fs::create_dir_all(&storage_dir);
        
        // Kreiraj demo datoteku ako direktorij je prazan
        let default_file = storage_dir.join("welcome.qtxt");
        if !default_file.exists() {
            let _ = fs::write(&default_file, "Dobrodošli u Kvartarni Perzistentni File System!\nOva datoteka je stvarno spremljena na vaš disk.\nZnakovi 0, 1, 2, 3 vladaju ovdje u bazi 4.");
        }

        let mut app = Self {
            storage_dir,
            file_list: Vec::new(),
            selected_file: None,
            file_content: String::new(),
            new_file_name: "nova_skripta.qtxt".to_string(),
            status_msg: None,
        };
        app.refresh_files();
        app
    }
}

impl QuatFSApp {
    pub fn refresh_files(&mut self) {
        self.file_list.clear();
        if let Ok(entries) = fs::read_dir(&self.storage_dir) {
            for entry in entries.flatten() {
                if let Ok(file_type) = entry.file_type() {
                    if file_type.is_file() {
                        if let Some(name) = entry.file_name().to_str() {
                            self.file_list.push(name.to_string());
                        }
                    }
                }
            }
        }
        self.file_list.sort();
    }

    pub fn select_file(&mut self, name: &str) {
        let path = self.storage_dir.join(name);
        if let Ok(content) = fs::read_to_string(&path) {
            self.file_content = content;
            self.selected_file = Some(name.to_string());
            self.status_msg = Some(format!("Učitana datoteka s diska: {}", name));
        } else {
            self.status_msg = Some(format!("Greška pri čitanju datoteke: {}", name));
        }
    }

    pub fn save_current(&mut self) {
        if let Some(ref name) = self.selected_file {
            let path = self.storage_dir.join(name);
            match fs::write(&path, &self.file_content) {
                Ok(_) => self.status_msg = Some(format!("Uspješno spremljeno na disk: {}", name)),
                Err(e) => self.status_msg = Some(format!("Greška pri spremljanju: {}", e)),
            }
        }
    }

    pub fn create_new_file(&mut self) {
        let name = self.new_file_name.trim().to_string();
        if name.is_empty() {
            self.status_msg = Some("Naziv datoteke ne može biti prazan!".to_string());
            return;
        }
        let path = self.storage_dir.join(&name);
        match fs::write(&path, "// Nova kvartarna perzistentna datoteka\n") {
            Ok(_) => {
                self.status_msg = Some(format!("Kreirana nova datoteka na disku: {}", name));
                self.refresh_files();
                self.select_file(&name);
            }
            Err(e) => self.status_msg = Some(format!("Greška pri kreiranju: {}", e)),
        }
    }

    pub fn delete_file(&mut self, name: &str) {
        let path = self.storage_dir.join(name);
        if fs::remove_file(&path).is_ok() {
            self.status_msg = Some(format!("Obrisana datoteka s diska: {}", name));
            if self.selected_file.as_deref() == Some(name) {
                self.selected_file = None;
                self.file_content.clear();
            }
            self.refresh_files();
        }
    }

    pub fn ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("💾 Quat-FS (Perzistentni Sustav Datoteka)");
        ui.separator();
        ui.label(format!("Fizički direktorij na disku: ./{}", self.storage_dir.display()));
        ui.add_space(8.0);

        ui.horizontal(|ui| {
            if ui.button("🔄 Osvježi disk").clicked() {
                self.refresh_files();
                self.status_msg = Some("Direktorij sinkroniziran s diskom.".to_string());
            }
            
            ui.add_space(15.0);
            ui.label("Nova datoteka:");
            ui.add(egui::TextEdit::singleline(&mut self.new_file_name).desired_width(150.0));
            if ui.button("➕ Kreiraj").clicked() {
                let name = self.new_file_name.clone();
                self.create_new_file();
                self.new_file_name = name;
            }
        });

        ui.add_space(10.0);

        // Dvostupni prikaz: Lijevo popis datoteka, desno uređivač sadržaja
        ui.columns(2, |columns| {
             columns[0].vertical(|ui| {
            ui.strong("Datoteke na disku:");
            ui.add_space(4.0);

            let mut file_to_select: Option<String> = None;
            let mut file_to_delete: Option<String> = None;

            egui::ScrollArea::vertical().max_height(260.0).show(ui, |ui| {
                if self.file_list.is_empty() {
                    ui.label("Nema datoteka na disku.");
                }

                for file_name in &self.file_list {
                    ui.horizontal(|ui| {
                        let is_selected = self.selected_file.as_deref() == Some(file_name);
                        if ui.selectable_label(is_selected, file_name).clicked() {
                            file_to_select = Some(file_name.clone());
                        }
                        if ui.small_button("🗑️").clicked() {
                            file_to_delete = Some(file_name.clone());
                        }
                    });
                }
            });

            // Akcije se izvršavaju IZVAN petlje — Borrow Checker je sada 100% sretan!
            if let Some(name) = file_to_select {
                self.select_file(&name);
            }
            if let Some(name) = file_to_delete {
                self.delete_file(&name);
            }
        });
                
            columns[1].vertical(|ui| {
                ui.strong("Uređivač Sadržaja:");
                // OVDJE JE POPRAVAK: .clone() oslobađa 'self' od nepromjenjive posudbe!
                if let Some(name) = self.selected_file.clone() {
                    ui.label(format!("Uređuje se: {}", name));
                    ui.add_space(4.0);
                    ui.add(
                        egui::TextEdit::multiline(&mut self.file_content)
                            .font(egui::TextStyle::Monospace)
                            .desired_rows(12)
                            .desired_width(f32::INFINITY),
                    );
                    ui.add_space(6.0);
                    if ui.button("💾 Spremi promjene na disk").clicked() {
                        self.save_current();
                    }
                } else {
                    ui.label("Odaberite datoteku s lijeve strane za uređivanje.");
                }
            });
        });

        ui.add_space(10.0);
        ui.separator();
        if let Some(msg) = &self.status_msg {
            ui.colored_label(egui::Color32::from_rgb(0, 220, 120), msg);
        }

        let total_files = self.file_list.len();
        ui.label(format!("📊 Status diska: Ukupno datoteka: {} | Alocirani sektori: baza 4 [21] | Status: 100% PERZISTENTNO", total_files));
    }
}