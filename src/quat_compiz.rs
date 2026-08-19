use eframe::egui;

pub struct QuatCompizApp {
    pub active_workspace: usize, // 0, 1, 2, 3 (Base 4!)
    pub cube_rotation: f32,
    pub wobble_enabled: bool,
    pub transparency: f32,
    pub blur_amount: f32,
    pub animations_speed: f32,
}

impl Default for QuatCompizApp {
    fn default() -> Self {
        Self {
            active_workspace: 0,
            cube_rotation: 0.0,
            wobble_enabled: true,
            transparency: 0.85,
            blur_amount: 4.0,
            animations_speed: 1.5,
        }
    }
}

impl QuatCompizApp {
    pub fn ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("🧊 Kvartarni Compiz (3D Compositor)");
        ui.separator();
        ui.label("Upravljanje 3D efektima prozora, rotirajućom kockom radnih površina (Baza 4) i vizualnim slojevima.");
        ui.add_space(10.0);

        // 4 Workspaces corresponding to Base 4 (0, 1, 2, 3)
        ui.horizontal(|ui| {
            ui.label("Kvartarne Radne Površine:");
            for i in 0..4 {
                let name = format!("Kvadit #{}", i);
                if ui.selectable_label(self.active_workspace == i, name).clicked() {
                    self.active_workspace = i;
                    self.cube_rotation = i as f32 * 90.0;
                }
            }
        });

        ui.add_space(10.0);

        // Visual Simulation of 3D Cube using Painter
        let available_size = egui::vec2(ui.available_width(), 160.0);
        let (response, painter) = ui.allocate_painter(available_size, egui::Sense::drag());
        
        if response.dragged() {
            self.cube_rotation += response.drag_delta().x * 0.5;
        }

        let rect = response.rect;
        let center = rect.center();
        
        // Draw background for 3D viewport
        painter.rect_filled(rect, 4.0, egui::Color32::from_rgb(15, 20, 30));
        painter.rect_stroke(rect, 4.0, egui::Stroke::new(1.0, egui::Color32::from_rgb(0, 200, 255)));

        // Draw 3D-like representation of the desktop cube faces
        let cube_size = 65.0;
        let angle_rad = self.cube_rotation.to_radians();
        
        for i in 0..4 {
            let face_angle = angle_rad + (i as f32 * std::f32::consts::FRAC_PI_2);
            let x_offset = center.x + face_angle.cos() * 55.0;
            let z_depth = face_angle.sin(); // -1 to 1
            
            if z_depth > -0.6 {
                let face_rect = egui::Rect::from_center_size(
                    egui::pos2(x_offset, center.y + (i as f32 * 3.0) - 10.0),
                    egui::vec2(cube_size, cube_size * 0.75)
                );
                let color_intensity = ((z_depth + 1.0) * 100.0 + 55.0) as u8;
                let face_color = if self.active_workspace == i {
                    egui::Color32::from_rgb(0, color_intensity, color_intensity.saturating_add(50))
                } else {
                    egui::Color32::from_rgb(color_intensity / 2, color_intensity / 2, color_intensity / 2)
                };
                painter.rect_filled(face_rect, 2.0, face_color);
                painter.text(
                    face_rect.center(),
                    egui::Align2::CENTER_CENTER,
                    format!("Baza 4 [{}]", i),
                    egui::FontId::proportional(11.0),
                    egui::Color32::WHITE
                );
            }
        }

        painter.text(
            egui::pos2(rect.min.x + 10.0, rect.max.y - 15.0),
            egui::Align2::LEFT_BOTTOM,
            "💡 Povucite mišem po prikazu za rotaciju 3D kocke radnih površina",
            egui::FontId::proportional(10.0),
            egui::Color32::LIGHT_GRAY
        );

        ui.add_space(10.0);
        ui.separator();
        ui.heading("Postavke Compositora i Efekata:");

        ui.checkbox(&mut self.wobble_enabled, "🌊 Omogući Wobble efekte prozora (gumeni prozori pri pomicanju)");
        
        ui.horizontal(|ui| {
            ui.label("Prozirnost prozora (Alpha):");
            ui.add(egui::Slider::new(&mut self.transparency, 0.4..=1.0).text(""));
        });

        ui.horizontal(|ui| {
            ui.label("Zamućenje pozadine (Blur):");
            ui.add(egui::Slider::new(&mut self.blur_amount, 0.0..=16.0).text("px"));
        });

        ui.horizontal(|ui| {
            ui.label("Brzina 3D animacija:");
            ui.add(egui::Slider::new(&mut self.animations_speed, 0.5..=3.0).text("x"));
        });

        ui.add_space(10.0);
        if ui.button("⚡ Resetiraj Compiz postavke na zadano").clicked() {
            *self = Self::default();
        }
    }
}