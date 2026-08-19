use eframe::egui;

#[derive(Clone)]
pub struct TrackRow {
    pub note: String,
    pub instrument: u8,
    pub volume: u8,
    pub effect: String,
}

pub struct QuatSynthApp {
    pub bpm: usize,
    pub active_channel: usize,
    pub is_playing: bool,
    pub current_row: usize,
    pub pattern_rows: Vec<Vec<TrackRow>>,
    pub synth_waveform: usize, // 0: Sine, 1: Square, 2: Saw, 3: Noise (Baza-4)
    pub cutoff_freq: f32,
    pub status_message: String,
}

impl Default for QuatSynthApp {
    fn default() -> Self {
        // Kreiramo početni pattern s 8 redova za 4 kanala
        let mut rows = Vec::new();
        let sample_notes = vec!["C4", "---", "E4", "---", "G4", "---", "B4", "---"];
        
        for (i, n) in sample_notes.iter().enumerate() {
            rows.push(vec![
                TrackRow { note: n.to_string(), instrument: 1, volume: 64, effect: "V04".to_string() },
                TrackRow { note: "---".to_string(), instrument: 0, volume: 0, effect: "---".to_string() },
                TrackRow { note: if i % 2 == 0 { "C3" } else { "---" }.to_string(), instrument: 2, volume: 48, effect: "R02".to_string() },
                TrackRow { note: "---".to_string(), instrument: 0, volume: 0, effect: "---".to_string() },
            ]);
        }

        Self {
            bpm: 128,
            active_channel: 0,
            is_playing: false,
            current_row: 0,
            pattern_rows: rows,
            synth_waveform: 1, // Square wave po defaultu za pravi chiptune doživljaj
            cutoff_freq: 2400.0,
            status_message: "Quat-Synth Tracker spreman. Zvučni valovi u Bazi 4 spremni za paljenje.".to_string(),
        }
    }
}

impl QuatSynthApp {
    pub fn ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("🎵 Quat-Synth & Chiptune Tracker (Baza-4 Glazbeni Studio)");
        ui.separator();
        ui.label("Sintisajzer i sekvencer s 4 nezavisna kvartarna kanala.");
        ui.add_space(8.0);

        // 1. Glavne kontrole trake (Play, Stop, BPM, Valni oblik)
        ui.horizontal(|ui| {
            if !self.is_playing {
                if ui.button("▶ Pusti Glazbu").clicked() {
                    self.is_playing = true;
                    self.status_message = "Sviranje započeto preko Quat-Audio podsustava... 🎶".to_string();
                }
            } else {
                if ui.button("⏹ Zaustavi").clicked() {
                    self.is_playing = false;
                    self.status_message = "Sviranje zaustavljeno.".to_string();
                }
            }

            ui.add_space(15.0);
            ui.label("BPM:");
            ui.add(egui::Slider::new(&mut self.bpm, 60..=200).text(""));

            ui.add_space(15.0);
            ui.label("Valni oblik (Wave):");
            let wave_names = vec!["0: Sine (Meko)", "1: Square (Chip)", "2: Saw (Oštro)", "3: Noise (Bubnjevi)"];
            egui::ComboBox::from_id_salt("quat_synth_wave")
                .selected_text(wave_names[self.synth_waveform])
                .show_ui(ui, |ui| {
                    for (idx, name) in wave_names.iter().enumerate() {
                        ui.selectable_value(&mut self.synth_waveform, idx, *name);
                    }
                });
        });

        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.label("Filter Cutoff:");
            ui.add(egui::Slider::new(&mut self.cutoff_freq, 200.0..=8000.0).text("Hz"));

            ui.add_space(20.0);
            if ui.button("🎲 Generiraj Random Melodiju").clicked() {
                let notes = vec!["C4", "D4", "E4", "F4", "G4", "A4", "B4", "C5"];
                for row in &mut self.pattern_rows {
                    for ch in 0..4 {
                        let rand_idx = (row.len() + ch * 3) % notes.len();
                        row[ch].note = notes[rand_idx].to_string();
                        row[ch].volume = 60;
                    }
                }
                self.status_message = "Nova kvartarna melodija uspješno generirana algoritmom!".to_string();
            }
        });

        ui.add_space(10.0);
        ui.separator();

        // 2. Tracker Grid (Prikaz kanala i redova poput starog FastTrackera)
        ui.strong("🎛️ 4-Kanalni Pattern Sekvencer:");
        ui.add_space(4.0);

        // Zaglavlje kanala
        ui.horizontal(|ui| {
            ui.add_space(30.0); // Razmak za broj reda
            for ch in 0..4 {
                let col_name = format!("  --- KANAL {} (Q{}) ---  ", ch, ch);
                if ui.selectable_label(self.active_channel == ch, col_name).clicked() {
                    self.active_channel = ch;
                }
            }
        });

        ui.add_space(4.0);

        // Redovi trackera
        egui::ScrollArea::vertical()
            .max_height(240.0)
            .show(ui, |ui| {
                for (row_idx, row) in self.pattern_rows.iter_mut().enumerate() {
                    let is_current_row = self.is_playing && (self.current_row == row_idx);
                    
                    ui.horizontal(|ui| {
                        // Oznaka reda
                        let row_label = format!("{:02}:", row_idx);
                        if is_current_row {
                            ui.colored_label(egui::Color32::YELLOW, format!("▶ {}", row_label));
                        } else {
                            ui.label(row_label);
                        }

                        // Podaci za svaki od 4 kanala
                        for (_ch_idx, track_cell) in row.iter_mut().enumerate() {
                            ui.add_space(15.0);
                            
                            // Editabilna nota
                            ui.add(egui::TextEdit::singleline(&mut track_cell.note).desired_width(35.0));
                            
                            // Instrument i glasnoća
                            let cell_info = format!("I:{} V:{}", track_cell.instrument, track_cell.volume);
                            ui.small(cell_info);
                        }
                    });
                    ui.add_space(2.0);
                }
            });

        // Simulacija napredovanja sviranja ako je uključeno
        if self.is_playing && ui.input(|i| i.time).fract() < 0.5 {
            // Može se vrtjeti redni brojač u budućim nadogradnjama s timerom
        }

        ui.add_space(10.0);
        ui.separator();
        ui.colored_label(egui::Color32::from_rgb(0, 220, 120), &self.status_message);
    }
}