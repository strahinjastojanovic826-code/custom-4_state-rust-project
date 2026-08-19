use eframe::egui;

pub struct QuatRoyaltiesApp {
    pub total_tax_collected: u64,
    pub is_hips_lying: bool,
    pub playing_sample: Option<&'static str>,
    pub status_log: Vec<String>,
}

impl Default for QuatRoyaltiesApp {
    fn default() -> Self {
        Self {
            total_tax_collected: 50, // Počinje odmah sa 50% 
            is_hips_lying: false,
            playing_sample: None,
            status_log: vec![
                "💃 Shakira Royalty Manager 1.0 pokrenut.".into(),
                " Tarifni paket: 'Whenever, Wherever' (Fiksno 50%).".into(),
            ],
        }
    }
}

impl QuatRoyaltiesApp {
    pub fn ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("💃 Quat-Royalties (Shakira Edition)");
        ui.label("Zvanični sistem za naplatu autorskih prava Kvartarnog OS-a");
        ui.separator();

        // --- PORESKI STATS ---
        ui.group(|ui| {
            ui.horizontal(|ui| {
                ui.label("Stopa poreza:");
                ui.label(
                    egui::RichText::new("50% (Fiksno)")
                        .strong()
                        .color(egui::Color32::GOLD),
                );
            });
            ui.horizontal(|ui| {
                ui.label("Ukupno naplaćeno Quat-pitanja:");
                ui.label(
                    egui::RichText::new(format!("{} Q-Coins", self.total_tax_collected))
                        .monospace()
                        .strong(),
                );
            });
        });

        ui.add_space(10.0);

        // --- ZEZANCIJE I TASTATURE ---
        ui.label("⚡ Shakira Akcije & Zvučni Efekti:");
        
        ui.horizontal_wrapped(|ui| {
            // Dugme 1: Soundbyte "Shakira, Shakira!"
            if ui.button("🎤 'Shakira, Shakira!'").clicked() {
                self.playing_sample = Some("Shakira, Shakira! 🎵");
                self.status_log.push("🔊 Pušten sample: 'Shakira, Shakira!'".into());
                // Ovde možeš kasnije uvezati svoj quat_audio da pusti stvarni WAV/MP3 sample!
            }

            // Dugme 2: Hips Don't Lie Provera
            if ui.button("🕺 Hips Don't Lie (Provera Registara)").clicked() {
                self.is_hips_lying = false;
                self.total_tax_collected += 25; // Uzmi još 25
                self.status_log.push(
                    "🔍 Skeniram registre... Result: Hips confirmed: THEY DON'T LIE! (+25 Q-Tax)".into()
                );
            }

            //Kad Shakira ima 300 miliona na racunu
            //Valjda je fer ako koristis moju simulaciju za novi album da ti naplatim 50% 

            // Dugme 3: Waka Waka (This Time for Base-4)
            if ui.button("🌍 Waka Waka (Baza 4)").clicked() {
                self.status_log.push(
                    "⚽ Tsamina mina, zangalewa... 50% radnog ciklusa procesora prosleđeno u Kolumbiju!".into()
                );
                self.total_tax_collected += 50;
            }

            // Dugme 4: Naplati porez
            if ui.button("💸 Plati 50% Autorskih Prava").clicked() {
                self.status_log.push("💵 Hvala na uplati! Shakira ti dozvoljava još 4 ciklusa.".into());
            }
        });

        ui.add_space(8.0);

        // --- TRENUTNI AUDIO SAMPLE STATUS ---
        if let Some(sample) = self.playing_sample {
            ui.group(|ui| {
                ui.horizontal(|ui| {
                    ui.label("🎵 Audio reprodukcija:");
                    ui.label(egui::RichText::new(sample).color(egui::Color32::LIGHT_BLUE).italics());
                });
            });
        }

        ui.add_space(8.0);
        ui.separator();

        // --- LOG NAPLATE ---
        ui.label("📋 Transakcije & Obaveštenja o porezu:");
        egui::ScrollArea::vertical()
            .max_height(120.0)
            .show(ui, |ui| {
                for log in self.status_log.iter().rev() {
                    ui.label(egui::RichText::new(log).monospace().small());
                }
            });
    }
}