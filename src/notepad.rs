use eframe::egui;
use std::fs;

pub struct NotepadApp {
    pub file_path: String,
    pub content: String,
    pub status_message: String,
}

impl Default for NotepadApp {
    fn default() -> Self {
        Self {
            file_path: "biljeska.txt".to_string(),
            content: "Dobrodošli u Kvartarni Notepad Pro!\nOvdje možete pisati, uređivati i spremati datoteke direktno na disk sustava.".to_string(),
            status_message: "Spremno za rad.".to_string(),
        }
    }
}

impl NotepadApp {
    pub fn ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("📝 Kvartarni Notepad Pro");
        ui.separator();

        // Upravljačka traka za datoteke
        ui.horizontal(|ui| {
            ui.label("Putanja:");
            ui.text_edit_singleline(&mut self.file_path);

            if ui.button("💾 Spremi").clicked() {
                match fs::write(&self.file_path, &self.content) {
                    Ok(_) => self.status_message = format!("Uspješno spremljeno: {}", self.file_path),
                    Err(e) => self.status_message = format!("Greška kod spremanja: {}", e),
                }
            }

            if ui.button("📂 Učitaj").clicked() {
                match fs::read_to_string(&self.file_path) {
                    Ok(text) => {
                        self.content = text;
                        self.status_message = format!("Uspješno učitano: {}", self.file_path);
                    }
                    Err(e) => self.status_message = format!("Greška kod učitavanja: {}", e),
                }
            }

            if ui.button("🗑️ Očisti").clicked() {
                self.content.clear();
                self.status_message = "Tekst očišćen.".to_string();
            }
        });

        ui.add_space(4.0);
        ui.label(format!("Status: {}", self.status_message));
        ui.separator();

        // Glavni prostor za pisanje teksta (zauzima cijeli preostali dio prozora)
        let available_height = ui.available_height();
        egui::ScrollArea::vertical()
            .max_height(available_height)
            .show(ui, |ui| {
                ui.add(
                    egui::TextEdit::multiline(&mut self.content)
                        .code_editor()
                        .desired_width(f32::INFINITY)
                        .desired_rows(30)
                );
            });
    }
}