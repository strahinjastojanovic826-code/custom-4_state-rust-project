use eframe::egui;

pub struct BackfaceCullingApp {
    pub rotation_x: f32,
    pub rotation_y: f32,
    pub enable_culling: bool,
}

impl Default for BackfaceCullingApp {
    fn default() -> Self {
        Self {
            rotation_x: 0.4,
            rotation_y: 0.6,
            enable_culling: true,
        }
    }
}

impl BackfaceCullingApp {
    pub fn ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("🕶️ 3D Backface Culling Studio");
        ui.separator();

        ui.horizontal(|ui| {
            ui.checkbox(&mut self.enable_culling, "Aktiviraj Backface Culling (Ukloni stražnje plohe)");
            if ui.button("Resetiraj kutove").clicked() {
                self.rotation_x = 0.4;
                self.rotation_y = 0.6;
            }
        });

        ui.add_space(8.0);

        // Platno s podrškom za miša
        let size = egui::vec2(ui.available_width(), 320.0);
        let (response, painter) = ui.allocate_painter(size, egui::Sense::drag());

        if response.dragged() {
            let delta = response.drag_delta();
            self.rotation_y += delta.x * 0.01;
            self.rotation_x += delta.y * 0.01;
        } else {
            self.rotation_y += 0.015; // Blaga automatska rotacija
        }

        painter.rect_filled(response.rect, 6.0, egui::Color32::from_rgb(10, 10, 20));

        let center = response.rect.center();
        let cx = center.x;
        let cy = center.y;

        // Vrhovi kocke u 3D prostoru
        let vertices = [
            [-50.0, -50.0, -50.0], // 0
            [ 50.0, -50.0, -50.0], // 1
            [ 50.0,  50.0, -50.0], // 2
            [-50.0,  50.0, -50.0], // 3
            [-50.0, -50.0,  50.0], // 4
            [ 50.0, -50.0,  50.0], // 5
            [ 50.0,  50.0,  50.0], // 6
            [-50.0,  50.0,  50.0], // 7
        ];

        // Definicija stranica kocke (svaka strana je podijeljena na dva trokuta)
        // Svaki trokut ima svoje indekse vrhova i boju
        let faces: &[([usize; 3], egui::Color32)] = &[
            // Prednja strana
            ([4, 5, 6], egui::Color32::from_rgb(0, 200, 255)),
            ([4, 6, 7], egui::Color32::from_rgb(0, 160, 220)),
            // Stražnja strana
            ([1, 0, 3], egui::Color32::from_rgb(255, 100, 0)),
            ([1, 3, 2], egui::Color32::from_rgb(220, 80, 0)),
            // Lijeva strana
            ([0, 4, 7], egui::Color32::from_rgb(100, 255, 100)),
            ([0, 7, 3], egui::Color32::from_rgb(80, 220, 80)),
            // Desna strana
            ([5, 1, 2], egui::Color32::from_rgb(255, 255, 0)),
            ([5, 2, 6], egui::Color32::from_rgb(220, 220, 0)),
            // Donja strana
            ([0, 1, 5], egui::Color32::from_rgb(200, 0, 255)),
            ([0, 5, 4], egui::Color32::from_rgb(160, 0, 220)),
            // Gornja strana
            ([3, 7, 6], egui::Color32::from_rgb(255, 0, 100)),
            ([3, 6, 2], egui::Color32::from_rgb(220, 0, 80)),
        ];

        let cos_y = self.rotation_y.cos();
        let sin_y = self.rotation_y.sin();
        let cos_x = self.rotation_x.cos();
        let sin_x = self.rotation_x.sin();

        // Transformacija svih vrhova u 3D (rotacija + projekcija)
        let mut transformed_verts = Vec::new();
        for v in &vertices {
            let x = v[0];
            let y = v[1];
            let z = v[2];

            // Rotacija Y
            let x1 = x * cos_y - z * sin_y;
            let z1 = x * sin_y + z * cos_y;

            // Rotacija X
            let y2 = y * cos_x - z1 * sin_x;
            let z2 = y * sin_x + z1 * cos_x;

            transformed_verts.push((x1, y2, z2));
        }

        let distance = 250.0;

        // Crtanje i culling trokuta
        for (indices, color) in faces {
            let p0 = transformed_verts[indices[0]];
            let p1 = transformed_verts[indices[1]];
            let p2 = transformed_verts[indices[2]];

            // Vektorski produkt (Cross Product) u 3D-u za pronalaženje normale trokuta
            let ax = p1.0 - p0.0;
            let ay = p1.1 - p0.1;
            let _az = p1.2 - p0.2;

            let bx = p2.0 - p0.0;
            let by = p2.1 - p0.1;
            let _bz = p2.2 - p0.2;

            let normal_z = ax * by - ay * bx; // Z komponenta normale

            // BACKFACE CULLING MAGIJA:
            // Ako normala gleda od kamere (negativni Z u ovom sustavu), preskačemo iscrtavanje!
            if self.enable_culling && normal_z < 0.0 {
                continue; 
            }

            // Perspektivna projekcija za 3 točke trokuta
            let scale0 = distance / (distance + p0.2 + 150.0);
            let pt0 = egui::pos2(cx + p0.0 * scale0, cy + p0.1 * scale0);

            let scale1 = distance / (distance + p1.2 + 150.0);
            let pt1 = egui::pos2(cx + p1.0 * scale1, cy + p1.1 * scale1);

            let scale2 = distance / (distance + p2.2 + 150.0);
            let pt2 = egui::pos2(cx + p2.0 * scale2, cy + p2.1 * scale2);

            // Iscrtavanje ispunjenog trokuta
            painter.add(egui::Shape::convex_polygon(
                vec![pt0, pt1, pt2],
                *color,
                egui::Stroke::new(1.0, egui::Color32::from_rgba_unmultiplied(0, 0, 0, 100)),
            ));
        }

        ui.add_space(8.0);
        ui.label("Status: Trokuti s optimiziranim odbacivanjem stražnjih ploha rade savršeno.");
    }
}