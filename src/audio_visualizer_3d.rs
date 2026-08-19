use eframe::egui;

pub struct AudioVisualizer3DApp {
    pub bass: f32,
    pub volume: f32,
    pub rotation: f32,
}

impl Default for AudioVisualizer3DApp {
    fn default() -> Self {
        Self {
            bass: 0.6,
            volume: 0.8,
            rotation: 0.0,
        }
    }
}

impl AudioVisualizer3DApp {
    pub fn ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("🔊 Kvartarni Audio-Reaktivni 3D Vizualizator");
        ui.separator();

        ui.horizontal(|ui| {
            ui.label("Snaga basa:");
            ui.add(egui::Slider::new(&mut self.bass, 0.0..=1.5).text("Bass"));
            ui.label("Glasnoća:");
            ui.add(egui::Slider::new(&mut self.volume, 0.0..=1.0).text("Vol"));
        });

        ui.add_space(8.0);

        // Platno za 3D frekvencijsku matricu
        let size = egui::vec2(ui.available_width(), 320.0);
        let (response, painter) = ui.allocate_painter(size, egui::Sense::hover());
        painter.rect_filled(response.rect, 6.0, egui::Color32::from_rgb(8, 8, 16));

        // Rotacija svijeta
        self.rotation += 0.02;

        let center = response.rect.center();
        let cols = 12;
        let rows = 12;
        let spacing = 16.0;

        // Crtanje 3D valovitog grida koji reagira na zvuk
        for x in 0..cols {
            for z in 0..rows {
                let fx = (x as f32 - cols as f32 / 2.0) * spacing;
                let fz = (z as f32 - rows as f32 / 2.0) * spacing;

                // Matematička formula vala potaknuta basom i rotacijom
                let wave_dist = ((fx * fx + fz * fz).sqrt()) * 0.06;
                let height = (self.rotation * 3.0 + wave_dist).sin() * 35.0 * self.bass * self.volume;

                // 3D rotacija oko Y osi
                let cos_r = self.rotation.cos();
                let sin_r = self.rotation.sin();
                let rx = fx * cos_r - fz * sin_r;
                let rz = fx * sin_r + fz * cos_r;

                // Perspektivna projekcija
                let dist = 240.0;
                let scale = dist / (dist + rz + 150.0);
                let screen_x = center.x + rx * scale;
                let screen_y = center.y + 30.0 + fz * 0.25 * scale - height * scale;

                let radius = (3.5 * scale).max(1.0);
                
                // Dinamična boja ovisna o visini vala
                let color_intensity = ((height + 35.0) * 3.0).clamp(40.0, 255.0) as u8;
                let color = egui::Color32::from_rgb(0, color_intensity, 255);

                painter.circle_filled(egui::pos2(screen_x, screen_y), radius, color);
            }
        }

        ui.add_space(10.0);
        ui.label("Status: 3D zvučna matrica aktivna i reaktivna.");
    }
}