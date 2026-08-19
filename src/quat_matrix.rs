use eframe::egui;
use crate::quat_engine::{Quat, QuatEngine};

pub struct QuatMatrixApp {
    pub matrix_elements: [[Quat; 2]; 2], // 2x2 kvartarna matrica
}

impl Default for QuatMatrixApp {
    fn default() -> Self {
        Self {
            matrix_elements: [
                [Quat::Q2, Quat::Q0],
                [Quat::Q0, Quat::Q2],
            ],
        }
    }
}

impl QuatMatrixApp {
    pub fn ui(&mut self, ui: &mut egui::Ui, engine: &QuatEngine) {
        ui.heading("📐 Kvartarne Matrične Transformacije");
        ui.separator();
        ui.label("Transformacija 2D prostora pomoću matrica u bazi 4:");

        ui.add_space(4.0);
        ui.horizontal(|ui| {
            if ui.button("📥 Učitaj iz Kvartarnih Registara OS-a").clicked() {
                self.matrix_elements[0][0] = engine.registers[0];
                self.matrix_elements[0][1] = engine.registers[1];
                self.matrix_elements[1][0] = engine.registers[2];
                self.matrix_elements[1][1] = engine.registers[3];
            }
        });

        ui.add_space(8.0);
        ui.label("Klikni na polja matrice za ručnu promjenu kvartarnih stanja:");

        // Prikaz i interakcija s 2x2 matricom u bazi 4
        for i in 0..2 {
            ui.horizontal(|ui| {
                for j in 0..2 {
                    let q = &mut self.matrix_elements[i][j];
                    let text = format!("M[{},{}] = {:?}", i, j, q);
                    if ui.button(text).clicked() {
                        *q = q.next();
                    }
                }
            });
        }

        ui.add_space(10.0);

        // Platno za prikaz matrične transformacije
        let size = egui::vec2(ui.available_width(), 250.0);
        let (response, painter) = ui.allocate_painter(size, egui::Sense::hover());
        painter.rect_filled(response.rect, 6.0, egui::Color32::from_rgb(12, 12, 22));

        let center = response.rect.center();

        // Pretvaranje kvartarnih stanja (0,1,2,3) u matrične koeficijente (skalere)
        let m00 = self.matrix_elements[0][0].to_u8() as f32 * 0.5;
        let m01 = self.matrix_elements[0][1].to_u8() as f32 * 0.5;
        let m10 = self.matrix_elements[1][0].to_u8() as f32 * 0.5;
        let m11 = self.matrix_elements[1][1].to_u8() as f32 * 0.5;

        // Originalni oblik (kvadrat)
        let original_points = vec![
            [-40.0, -40.0],
            [ 40.0, -40.0],
            [ 40.0,  40.0],
            [-40.0,  40.0],
        ];

        let mut transformed_points = Vec::new();
        for p in &original_points {
            let x = p[0];
            let y = p[1];
            // Primjena 2x2 matrične transformacije: [x', y'] = M * [x, y]
            let tx = m00 * x + m01 * y;
            let ty = m10 * x + m11 * y;
            transformed_points.push(egui::pos2(center.x + tx, center.y + ty));
        }

        // Crtanje originalnog oblika u pozadini (prigušeno)
        let faint_points: Vec<egui::Pos2> = original_points
            .iter()
            .map(|p| egui::pos2(center.x + p[0], center.y + p[1]))
            .collect();
        painter.add(egui::Shape::closed_line(
            faint_points,
            egui::Stroke::new(1.0, egui::Color32::from_rgb(50, 50, 80)),
        ));

        // Crtanje transformiranog oblika u živim bojama
        painter.add(egui::Shape::closed_line(
            transformed_points.clone(),
            egui::Stroke::new(2.5, egui::Color32::from_rgb(0, 255, 200)),
        ));

        for tp in &transformed_points {
            painter.circle_filled(*tp, 4.0, egui::Color32::YELLOW);
        }

        ui.add_space(8.0);
        ui.label(format!("Aktivna baza-4 matrica: | {:.1}  {:.1} |  /  | {:.1}  {:.1} |", m00, m01, m10, m11));
    }
}