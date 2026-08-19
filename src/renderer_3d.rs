use eframe::egui;

pub struct Renderer3DApp {
    pub rotation_x: f32,
    pub rotation_y: f32,
    pub auto_rotate: bool,
}

impl Default for Renderer3DApp {
    fn default() -> Self {
        Self {
            rotation_x: 0.0,
            rotation_y: 0.0,
            auto_rotate: true,
        }
    }
}

impl Renderer3DApp {
    pub fn ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("🧊 Kvartarni 3D Kvantni Render");
        ui.separator();

        ui.horizontal(|ui| {
            ui.checkbox(&mut self.auto_rotate, "Automatska rotacija");
            if ui.button("Resetiraj kutove").clicked() {
                self.rotation_x = 0.0;
                self.rotation_y = 0.0;
            }
        });

        ui.add_space(10.0);

        // Platno s podrškom za povlačenje mišem (drag)
        let size = egui::vec2(ui.available_width(), 320.0);
        let (response, painter) = ui.allocate_painter(size, egui::Sense::drag());

        // Interaktivna kontrola mišem
        if response.dragged() {
            let delta = response.drag_delta();
            self.rotation_y += delta.x * 0.01;
            self.rotation_x += delta.y * 0.01;
            self.auto_rotate = false; // Preuzimamo kontrolu, gasimo auto-rotaciju
        }

        if self.auto_rotate {
            self.rotation_x += 0.02;
            self.rotation_y += 0.03;
        }

        // Pozadina 3D svijeta
        painter.rect_filled(response.rect, 6.0, egui::Color32::from_rgb(12, 12, 22));

        // Koordinate vrhova 3D kocke
        let vertices = [
            [-50.0, -50.0, -50.0],
            [ 50.0, -50.0, -50.0],
            [ 50.0,  50.0, -50.0],
            [-50.0,  50.0, -50.0],
            [-50.0, -50.0,  50.0],
            [ 50.0, -50.0,  50.0],
            [ 50.0,  50.0,  50.0],
            [-50.0,  50.0,  50.0],
        ];

        // Bridovi kocke
        let edges = [
            (0, 1), (1, 2), (2, 3), (3, 0),
            (4, 5), (5, 6), (6, 7), (7, 4),
            (0, 4), (1, 5), (2, 6), (3, 7),
        ];

        let center = response.rect.center();
        let cx = center.x;
        let cy = center.y;

        let mut projected_points = Vec::new();

        for v in &vertices {
            let x = v[0];
            let y = v[1];
            let z = v[2];

            // Rotacija oko Y osi
            let cos_y = self.rotation_y.cos();
            let sin_y = self.rotation_y.sin();
            let x1 = x * cos_y - z * sin_y;
            let z1 = x * sin_y + z * cos_y;

            // Rotacija oko X osi
            let cos_x = self.rotation_x.cos();
            let sin_x = self.rotation_x.sin();
            let y2 = y * cos_x - z1 * sin_x;
            let z2 = y * sin_x + z1 * cos_x;

            // Perspektivna projekcija
            let distance = 200.0;
            let scale = distance / (distance + z2 + 150.0);
            
            let proj_x = cx + x1 * scale;
            let proj_y = cy + y2 * scale;

            projected_points.push(egui::pos2(proj_x, proj_y));
        }

        // Crtanje bridova
        for (start, end) in &edges {
            let p1 = projected_points[*start];
            let p2 = projected_points[*end];
            painter.line_segment([p1, p2], egui::Stroke::new(2.0, egui::Color32::from_rgb(0, 255, 200)));
        }

        // Crtanje vrhova
        for p in &projected_points {
            painter.circle_filled(*p, 4.0, egui::Color32::YELLOW);
        }

        ui.add_space(10.0);
        ui.label("Status: Klikni i povuci mišem po 3D prozoru za slobodnu rotaciju.");
    }
}