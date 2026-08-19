use eframe::egui;
use std::fs;
use std::path::Path;
use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, Clone)]
pub struct VirtualFile {
    pub name: String,
    pub content: String,
    pub size_bytes: usize,
}

#[derive(Serialize, Deserialize)]
pub struct VirtualDiskApp {
    pub files: Vec<VirtualFile>,
    pub selected_file_idx: Option<usize>,
    pub new_file_name: String,
    pub new_file_content: String,
    pub status_message: String,
}

const DISK_PATH: &str = "quat_disk.json";
const MAX_DISK_SPACE: usize = 2048; // 2KB virtualnog prostora na disku!

impl Default for VirtualDiskApp {
    fn default() -> Self {
        let mut disk = Self {
            files: Vec::new(),
            selected_file_idx: None,
            new_file_name: "".to_string(),
            new_file_content: "".to_string(),
            status_message: "Virtualni disk inicijaliziran. Spreman za rad.".to_string(),
        };
        disk.load_disk();
        disk
    }
}

impl VirtualDiskApp {
    pub fn load_disk(&mut self) {
        if Path::new(DISK_PATH).exists() {
            if let Ok(data) = fs::read_to_string(DISK_PATH) {
                if let Ok(parsed) = serde_json::from_str(&data) {
                    self.files = parsed;
                    self.status_message = "Disk uspješno učitan s trajnog spremišta!".to_string();
                }
            }
        }
    }

    pub fn save_disk(&mut self) {
        if let Ok(data) = serde_json::to_string_pretty(&self.files) {
            let _ = fs::write(DISK_PATH, data);
            self.status_message = "Podaci trajno zapisani na virtualni disk (`quat_disk.json`)!".to_string();
        } else {
            self.status_message = "Greška kod sinkronizacije disku!".to_string();
        }
    }

    pub fn ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("💾 Kvartarni Virtualni Disk");
        ui.separator();

        let total_used: usize = self.files.iter().map(|f| f.content.len() + f.name.len()).sum();
        let usage_fraction = (total_used as f32 / MAX_DISK_SPACE as f32).clamp(0.0, 1.0);

        ui.horizontal(|ui| {
            ui.label(format!("Zauzeto prostora: {} / {} bajtova", total_used, MAX_DISK_SPACE));
        });
        ui.add(egui::ProgressBar::new(usage_fraction).show_percentage());

        ui.add_space(8.0);

        ui.horizontal(|ui| {
            if ui.button("💾 Spremi Disk").clicked() {
                self.save_disk();
            }
            if ui.button("🔄 Osvježi / Učitaj").clicked() {
                self.load_disk();
            }
        });

        ui.separator();

        ui.columns(2, |columns| {
            columns[0].vertical(|ui| {
                ui.heading("Sadržaj Diska");
                let mut delete_idx = None;

                egui::ScrollArea::vertical().max_height(220.0).show(ui, |ui| {
                    for (i, file) in self.files.iter().enumerate() {
                        ui.horizontal(|ui| {
                            if ui.selectable_label(self.selected_file_idx == Some(i), &file.name).clicked() {
                                self.selected_file_idx = Some(i);
                                self.new_file_name = file.name.clone();
                                self.new_file_content = file.content.clone();
                            }
                            if ui.small_button("🗑️").clicked() {
                                delete_idx = Some(i);
                            }
                        });
                    }
                });

                if let Some(idx) = delete_idx {
                    self.files.remove(idx);
                    self.selected_file_idx = None;
                    self.status_message = "Datoteka obrisana s diska.".to_string();
                    self.save_disk();
                }
            });

            columns[1].vertical(|ui| {
                ui.heading("Uređivač datoteka");
                ui.label("Naziv:");
                ui.text_edit_singleline(&mut self.new_file_name);
                ui.label("Sadržaj:");
                ui.text_edit_multiline(&mut self.new_file_content);

                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if ui.button("Snimi na Disk").clicked() {
                        if !self.new_file_name.is_empty() {
                            let content_len = self.new_file_content.len();
                            if let Some(idx) = self.selected_file_idx {
                                if idx < self.files.len() {
                                    self.files[idx].name = self.new_file_name.clone();
                                    self.files[idx].content = self.new_file_content.clone();
                                    self.files[idx].size_bytes = content_len;
                                    self.status_message = format!("Ažurirana datoteka: {}", self.new_file_name);
                                }
                            } else {
                                self.files.push(VirtualFile {
                                    name: self.new_file_name.clone(),
                                    content: self.new_file_content.clone(),
                                    size_bytes: content_len,
                                });
                                self.status_message = format!("Kreirana nova datoteka: {}", self.new_file_name);
                            }
                            self.save_disk();
                        }
                    }
                    if ui.button("Nova").clicked() {
                        self.selected_file_idx = None;
                        self.new_file_name.clear();
                        self.new_file_content.clear();
                    }
                });
            });
        });

        ui.separator();
        ui.label(format!("Status: {}", self.status_message));
    }
}