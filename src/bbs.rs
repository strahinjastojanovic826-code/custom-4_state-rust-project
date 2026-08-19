use eframe::egui;

#[derive(PartialEq)]
pub enum ModemState {
    Disconnected,
    Dialing,
    Connected,
}

pub struct BbsApp {
    pub phone_number: String,
    pub state: ModemState,
    pub dial_progress: f32,
    pub output_lines: Vec<String>,
    pub input_cmd: String,
}

impl Default for BbsApp {
    fn default() -> Self {
        Self {
            phone_number: "064-QUAT-BBS4".to_string(),
            state: ModemState::Disconnected,
            dial_progress: 0.0,
            output_lines: vec![
                "[MODEM] Spreman za poziv. Unesi broj kvartarnog BBS-a...".to_string(),
            ],
            input_cmd: String::new(),
        }
    }
}

impl BbsApp {
    pub fn ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("📞 Kvartarni BBS & Dial-up Modem");
        ui.separator();
        ui.label("Poveži se na retro kvartarnu mrežu brzinom od 2400 bauda!");

        ui.add_space(8.0);

        // Kontrole modema
        ui.horizontal(|ui| {
            ui.label("Broj:");
            ui.text_edit_singleline(&mut self.phone_number);

            if self.state == ModemState::Disconnected {
                if ui.button("📞 Nazovi (Dial)").clicked() {
                    self.state = ModemState::Dialing;
                    self.dial_progress = 0.0;
                    self.output_lines.push(format!("* Dialing {}...", self.phone_number));
                    self.output_lines.push("* Bip-bip-bip... KRRR-SHHH-ZVIŽDUK-BZZZ...".to_string());
                }
            } else {
                if ui.button("❌ Prekini vezu (Hang up)").clicked() {
                    self.state = ModemState::Disconnected;
                    self.output_lines.push("[MODEM] Veza prekinuta.".to_string());
                }
            }
        });

        // Simulacija spajanja
        if self.state == ModemState::Dialing {
            self.dial_progress += 0.025;
            if self.dial_progress >= 1.0 {
                self.dial_progress = 1.0;
                self.state = ModemState::Connected;
                self.output_lines.push("CONNECT 2400/QUAT-V.34bis".to_string());
                self.output_lines.push("----------------------------------------".to_string());
                self.output_lines.push("Dobrodošli na QuatNet BBS [Baza 4]".to_string());
                self.output_lines.push("SysOp: QuatMaster_01".to_string());
                self.output_lines.push("Upiši 'help' za popis dostupnih komandi.".to_string());
                self.output_lines.push("----------------------------------------".to_string());
            }
        }

        ui.add_space(6.0);
        if self.state == ModemState::Dialing {
            ui.add(egui::ProgressBar::new(self.dial_progress).text("Uspostava veze (Handshake)..."));
        }

        ui.add_space(8.0);
        ui.heading("BBS Terminal / Zaslon:");
        ui.separator();

        // Prikaz terminala BBS-a (crna pozadina, zeleni tekst)
        egui::Frame::canvas(ui.style())
            .fill(egui::Color32::from_rgb(10, 12, 16))
            .show(ui, |ui| {
                egui::ScrollArea::vertical().max_height(200.0).stick_to_bottom(true).show(ui, |ui| {
                    for line in &self.output_lines {
                        ui.colored_label(egui::Color32::from_rgb(0, 255, 120), line);
                    }
                });
            });

        ui.add_space(8.0);

        // Unos naredbi ako je spojen
        ui.horizontal(|ui| {
            ui.label("Komanda:");
            let resp = ui.add_enabled(
                self.state == ModemState::Connected,
                egui::TextEdit::singleline(&mut self.input_cmd)
            );

            if self.state == ModemState::Connected && (resp.lost_focus() || ui.input(|i| i.key_pressed(egui::Key::Enter))) {
                if !self.input_cmd.is_empty() {
                    let cmd = self.input_cmd.clone();
                    self.output_lines.push(format!("> {}", cmd));
                    
                    match cmd.trim().to_lowercase().as_str() {
                        "help" => {
                            self.output_lines.push("Dostupne komande:".to_string());
                            self.output_lines.push("  files - Popis datoteka na serveru".to_string());
                            self.output_lines.push("  sysop - Pošalji poruku administratoru".to_string());
                            self.output_lines.push("  quote - Kvartarna mudrost dana".to_string());
                            self.output_lines.push("  cls   - Očisti ekran".to_string());
                        }
                        "files" => {
                            self.output_lines.push("[FILELIST] 01. quat_doom.qasm (12KB)".to_string());
                            self.output_lines.push("[FILELIST] 02. base4_patch.dll (44KB)".to_string());
                        }
                        "sysop" => {
                            self.output_lines.push("[SYSOP] Poruka poslana! Administrator će ti odgovoriti čim popravi lemljenje na čipu.".to_string());
                        }
                        "quote" => {
                            self.output_lines.push("[MUDROST] 'Tko rano rani, dvije baze 4 grabi.'".to_string());
                        }
                        "cls" => {
                            self.output_lines.clear();
                        }
                        other => {
                            self.output_lines.push(format!("Nepoznata komanda: '{}'. Upiši 'help'.", other));
                        }
                    }

                    self.input_cmd.clear();
                }
            }
        });
    }
}