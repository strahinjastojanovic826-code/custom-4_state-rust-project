use eframe::egui;

pub struct ChiptuneApp {
    pub reg_p1_freq: u16,
    pub reg_p1_vol: u8,
    pub reg_p2_freq: u16,
    pub reg_p2_vol: u8,
    pub reg_tri_freq: u16,
    pub noise_mode: bool,
    pub active_preset: String,
}

impl Default for ChiptuneApp {
    fn default() -> Self {
        Self {
            reg_p1_freq: 440,
            reg_p1_vol: 12,
            reg_p2_freq: 220,
            reg_p2_vol: 10,
            reg_tri_freq: 110,
            noise_mode: false,
            active_preset: "Osnovni PSG Square".to_string(),
        }
    }
}

impl ChiptuneApp {
    pub fn ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("🎵 Kvartarni Chiptune Zvučni Čip (AY-8910)");
        ui.separator();
        ui.label("Emulacija 8-bitnog zvuka i registarske kontrole iz zlatnog doba retro racunala!");

        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if ui.button("🚀 Pusti Laser").clicked() {
                self.active_preset = "Laser Shot SFX".to_string();
                self.reg_p1_freq = 950;
                self.noise_mode = false;
            }
            if ui.button("🪙 Pusti Coin").clicked() {
                self.active_preset = "Coin Drop SFX".to_string();
                self.reg_p1_freq = 1200;
                self.noise_mode = false;
            }
            if ui.button("💥 Eksplozija").clicked() {
                self.active_preset = "Noise Explosion".to_string();
                self.noise_mode = true;
            }
        });

        ui.add_space(10.0);

        ui.group(|ui| {
            ui.heading("Kanal 1 (Pulse / Square Wave)");
            ui.horizontal(|ui| {
                ui.label("Frekvencija:");
                ui.add(egui::Slider::new(&mut self.reg_p1_freq, 50..=2000));
            });
            ui.horizontal(|ui| {
                ui.label("Glasnoća (Amplituda):");
                ui.add(egui::Slider::new(&mut self.reg_p1_vol, 0..=15));
            });
        });

        ui.group(|ui| {
            ui.heading("Kanal 2 (Pulse Wave)");
            ui.horizontal(|ui| {
                ui.label("Frekvencija:");
                ui.add(egui::Slider::new(&mut self.reg_p2_freq, 50..=2000));
            });
            ui.horizontal(|ui| {
                ui.label("Glasnoća (Amplituda):");
                ui.add(egui::Slider::new(&mut self.reg_p2_vol, 0..=15));
            });
        });

        ui.group(|ui| {
            ui.heading("Kanal 3 & Šum (Triangle / Noise)");
            ui.horizontal(|ui| {
                ui.label("Triangle Freq:");
                ui.add(egui::Slider::new(&mut self.reg_tri_freq, 20..=800));
            });
            ui.checkbox(&mut self.noise_mode, "Uključi generator bijelog šuma (Noise)");
        });

        ui.add_space(10.0);
        ui.heading("Osciloskop / PSG Izlazni Valni Oblik");

        let size = egui::vec2(ui.available_width(), 110.0);
        let (response, painter) = ui.allocate_painter(size, egui::Sense::hover());
        painter.rect_filled(response.rect, 4.0, egui::Color32::from_rgb(12, 12, 24));

        let center_y = response.rect.center().y;
        let width = response.rect.width();
        let mut points = Vec::new();
        
        for i in 0..width as i32 {
            let x = response.rect.min.x + i as f32;
            let t = i as f32 * 0.06 + ui.input(|inp| inp.time) as f32 * 12.0;
            let wave = if self.noise_mode {
                (rand_simple(i as u32) - 0.5) * 35.0
            } else {
                (t.sin() * 28.0) + ((t * 2.0).sin() * 12.0)
            };
            points.push(egui::pos2(x, center_y + wave));
        }

        painter.add(egui::Shape::line(points, egui::Stroke::new(2.0, egui::Color32::from_rgb(0, 255, 140))));

        ui.add_space(6.0);
        ui.label(format!("Aktivni mod / Status čipa: {}", self.active_preset));
    }
}

fn rand_simple(seed: u32) -> f32 {
    let x = (seed.wrapping_mul(1103515245).wrapping_add(12345)) % 32768;
    x as f32 / 32768.0
}