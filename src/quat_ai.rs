use eframe::egui;

pub struct QuatAiApp {
    // 4 Ulazna Qudit neurona (stanja 0..=3)
    pub input_qudits: [u8; 4],
    // Matrica kvartarnih težina (4x4 sloj, vrednosti 0..=3)
    pub weights_matrix: [[u8; 4]; 4],
    // 4 Izlazna Qudit neurona
    pub output_qudits: [u8; 4],
    
    // Trening parametri
    pub current_epoch: u32,
    pub loss: f32,
    pub accuracy: f32,
    pub is_training: bool,
    pub activation_mode: String,
    
    pub logs: Vec<String>,
}

impl Default for QuatAiApp {
    fn default() -> Self {
        Self {
            input_qudits: [3, 1, 0, 2],
            weights_matrix: [
                [1, 2, 0, 3],
                [3, 0, 1, 2],
                [2, 1, 3, 0],
                [0, 3, 2, 1],
            ],
            output_qudits: [0, 0, 0, 0],
            current_epoch: 0,
            loss: 0.75,
            accuracy: 25.0,
            is_training: false,
            activation_mode: "Post-Max Cycle (Mod 4)".into(),
            logs: vec![
                "🧠 Qudit Neural Engine 4^2 inicijalizovan.".into(),
                " Kvantna stanja: |0⟩, |1⟩, |2⟩, |3⟩ spremana za inferenciju.".into(),
            ],
        }
    }
}

impl QuatAiApp {
    pub fn ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("🧠 Quat-AI (Qudit Neural Engine 4^2)");
        ui.label("Simulacija kvartarne neuronske mreže sa 4-staničnim Qudit slojevima");
        ui.separator();

        // SIMULACIJA TRENINGA
        if self.is_training {
            self.current_epoch += 1;
            self.loss = (self.loss - 0.02).max(0.04);
            self.accuracy = (self.accuracy + 1.5).min(98.4);

            // Permutacija težina tokom obuke u bazi 4
            for row in &mut self.weights_matrix {
                for w in row.iter_mut() {
                    *w = (*w + 1) % 4;
                }
            }

            if self.current_epoch % 10 == 0 {
                self.logs.push(format!(
                    "Epoch {}: Loss = {:.4}, Accuracy = {:.1}%",
                    self.current_epoch, self.loss, self.accuracy
                ));
            }

            if self.accuracy >= 98.0 {
                self.is_training = false;
                self.logs.push("✅ Obuka završena! Mreža je konvergirala u Base-4 matrici.".into());
            }
            
            // Izvrši inferenciju automatski tokom treninga
            self.run_inference();
        }

        // --- STATISTIKA MREŽE ---
        ui.group(|ui| {
            ui.horizontal(|ui| {
                ui.label("Epohe:");
                ui.label(egui::RichText::new(format!("{}", self.current_epoch)).strong());
                
                ui.separator();
                ui.label("Quat-Loss:");
                ui.label(egui::RichText::new(format!("{:.4}", self.loss)).color(egui::Color32::LIGHT_RED));

                ui.separator();
                ui.label("Preciznost:");
                ui.label(egui::RichText::new(format!("{:.1}%", self.accuracy)).color(egui::Color32::GREEN).strong());
            });
        });

        ui.add_space(8.0);

        // --- KONTROLE TRENINGA ---
        ui.horizontal(|ui| {
            if ui.button(if self.is_training { "⏸ Pauziraj Obuku" } else { "▶ Pokreni Obuku (Train 4^2)" }).clicked() {
                self.is_training = !self.is_training;
            }

            if ui.button("⚡ Brza Inferencija (Predict)").clicked() {
                self.run_inference();
            }

            if ui.button("🔄 Resetuj Težine (Randomize)").clicked() {
                self.current_epoch = 0;
                self.loss = 0.85;
                self.accuracy = 16.0;
                self.is_training = false;
                self.logs.push("🔄 Matrica težina resetovana na osnovna kvantna stanja.".into());
            }
        });

        ui.add_space(10.0);
        ui.separator();

        // --- VIZUELIZACIJA TOPOLOGIJE MREŽE ---
        ui.label("📐 Topologija Qudit Slojeva:");
        
        ui.columns(3, |columns| {
            // KOLONA 1: ULAZNI QUDITI
            columns[0].vertical(|ui| {
                ui.label(egui::RichText::new("Ulazni Quditi (In)").strong());
                ui.separator();
                for i in 0..4 {
                    ui.horizontal(|ui| {
                        ui.label(format!("In Q{}:", i));
                        ui.add(egui::DragValue::new(&mut self.input_qudits[i]).range(0..=3));
                    });
                }
            });

            // KOLONA 2: MATRICA TEŽINA (4x4)
            columns[1].vertical(|ui| {
                ui.label(egui::RichText::new("Matrica Težina W(4x4)").strong());
                ui.separator();
                for row in 0..4 {
                    ui.horizontal(|ui| {
                        for col in 0..4 {
                            let val = self.weights_matrix[row][col];
                            let color = match val {
                                0 => egui::Color32::DARK_GRAY,
                                1 => egui::Color32::LIGHT_BLUE,
                                2 => egui::Color32::GOLD,
                                _ => egui::Color32::LIGHT_GREEN,
                            };
                            ui.label(egui::RichText::new(format!("[{}]", val)).color(color).monospace());
                        }
                    });
                }
            });

            // KOLONA 3: IZLAZNI QUDITI
            columns[2].vertical(|ui| {
                ui.label(egui::RichText::new("Izlaz (Classification)").strong());
                ui.separator();
                for i in 0..4 {
                    let out_val = self.output_qudits[i];
                    ui.horizontal(|ui| {
                        ui.label(format!("Out Q{}:", i));
                        ui.label(
                            egui::RichText::new(format!("{}₄", out_val))
                                .strong()
                                .color(egui::Color32::GREEN)
                        );
                    });
                }
            });
        });

        ui.add_space(10.0);
        ui.separator();

        // --- REZULTAT PREPOZNAVANJA UZORAKA ---
        ui.group(|ui| {
            ui.horizontal(|ui| {
                ui.label("🔍 Detektovan uzorak iz matrice:");
                let pattern_name = match self.output_qudits {
                    [3, 3, _, _] => "🎵 Shakira Voice Profile (Hips Detected)",
                    [2, 2, _, _] => "🎮 Quat-DOOM Texture Vector",
                    [1, 3, _, _] => "⚙️ Base-4 CPU Instruction Cluster",
                    _ => "❓ Nepoznat Kvartarni Signal (Noise)",
                };
                ui.label(egui::RichText::new(pattern_name).color(egui::Color32::from_rgb(0,255,255)).strong());
            });
        });

        ui.add_space(8.0);

        // --- KONZOLNI LOG ---
        ui.label("📋 Quat-AI Audit Log:");
        egui::ScrollArea::vertical()
            .max_height(100.0)
            .show(ui, |ui| {
                for log in self.logs.iter().rev() {
                    ui.label(egui::RichText::new(log).monospace().small());
                }
            });
    }

    /// Kvartarna inferencija: Out = (In * W) mod 4
    fn run_inference(&mut self) {
        for col in 0..4 {
            let mut sum: u16 = 0;
            for row in 0..4 {
                sum += (self.input_qudits[row] as u16) * (self.weights_matrix[row][col] as u16);
            }
            self.output_qudits[col] = (sum % 4) as u8;
        }
        self.logs.push(format!(
            "Inferencija izvršena -> Izlaz: [{}{}{}{}]₄",
            self.output_qudits[0], self.output_qudits[1], self.output_qudits[2], self.output_qudits[3]
        ));
    }
}