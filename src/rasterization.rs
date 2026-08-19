use eframe::egui;

pub struct RasterizationApp {
    pub mode: RasterMode,
    pub rotation: f32,
}

#[derive(PartialEq)]
pub enum RasterMode {
    FilledPolygon,
    ScanlineWire,
}

impl Default for RasterizationApp {
    fn default() -> Self {
        Self {
            mode: RasterMode::FilledPolygon,
            rotation: 0.0,
        }
    }
}

impl RasterizationApp {
    pub fn ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("🎨 Kvartarni Studio za Rasterizaciju");
        ui.separator();

        ui.horizontal(|ui| {
            if ui.selectable_label(self.mode == RasterMode::FilledPolygon, "Ispunjeni Poligoni (Rasterizacija)").clicked() {
                self.mode = RasterMode::FilledPolygon;
            }
            if ui.selectable_label(self.mode == RasterMode::ScanlineWire, "Scanline Mreža").clicked() {
                self.mode = RasterMode::ScanlineWire;
            }
        });

        ui.add_space(8.0);

        let size = egui::vec2(ui.available_width(), 320.0);
        let (response, painter) = ui.allocate_painter(size, egui::Sense::drag());

        if response.dragged() {
            self.rotation += response.drag_delta().x * 0.02;
        } else {
            self.rotation += 0.015;
        }

        painter.rect_filled(response.rect, 6.0, egui::Color32::from_rgb(12, 12, 22));

        let center = response.rect.center();

        // 3D geometrija rotirajuće piramide
        let points = vec![
            [0.0, -70.0, 50.0],
            [-60.0, 50.0, -30.0],
            [60.0, 50.0, -30.0],
            [0.0, 30.0, 70.0],
        ];

        let cos_r = self.rotation.cos();
        let sin_r = self.rotation.sin();

        let mut proj = Vec::new();
        for p in &points {
            let x = p[0] * cos_r - p[2] * sin_r;
            let z = p[0] * sin_r + p[2] * cos_r;
            let y = p[1];

            let scale = 220.0 / (220.0 + z + 100.0);
            proj.push(egui::pos2(center.x + x * scale, center.y + y * scale));
        }

        // Trokuti koji grade 3D oblik
        let faces = vec![
            (vec![proj[0], proj[1], proj[2]], egui::Color32::from_rgb(0, 190, 255)),
            (vec![proj[0], proj[2], proj[3]], egui::Color32::from_rgb(255, 110, 0)),
            (vec![proj[0], proj[3], proj[1]], egui::Color32::from_rgb(80, 255, 100)),
            (vec![proj[1], proj[3], proj[2]], egui::Color32::from_rgb(255, 230, 0)),
        ];

        match self.mode {
            RasterMode::FilledPolygon => {
                // Softversko ispunjavanje poligona s rubovima
                for (tri, color) in faces {
                    painter.add(egui::Shape::convex_polygon(
                        tri,
                        color,
                        egui::Stroke::new(1.5, egui::Color32::WHITE),
                    ));
                }
            }
            RasterMode::ScanlineWire => {
                // Prikaz žičane mreže sa simuliranim linijama skeniranja
                for (tri, color) in faces {
                    painter.add(egui::Shape::closed_line(
                        tri.clone(),
                        egui::Stroke::new(2.0, color),
                    ));
                }
                for y_step in (0..320).step_by(10) {
                    let scan_y = response.rect.min.y + y_step as f32;
                    painter.line_segment(
                        [egui::pos2(response.rect.min.x + 10.0, scan_y), egui::pos2(response.rect.max.x - 10.0, scan_y)],
                        egui::Stroke::new(0.5, egui::Color32::from_rgba_unmultiplied(0, 255, 200, 40)),
                    );
                }
            }
        }

        ui.add_space(8.0);
        ui.label("Status: Softverski cjevovod za popunjavanje poligona uspješno izvršen.");
    }
}