use eframe::egui;

#[derive(Clone, Copy, PartialEq)]
pub enum PaintTool {
    Pencil,
    Brush,
    Eraser,
    Line,
    Rectangle,
    Circle,
    BucketFill,
}

impl PaintTool {
    pub fn name(&self) -> &'static str {
        match self {
            PaintTool::Pencil => "✏️ Olovka",
            PaintTool::Brush => "🖌️ Kist",
            PaintTool::Eraser => "🧽 Gumica",
            PaintTool::Line => "📏 Linija",
            PaintTool::Rectangle => "🔲 Pravokutnik",
            PaintTool::Circle => "⚪ Kružnica",
            PaintTool::BucketFill => "🪣 Kanta za boju",
        }
    }
}

pub struct Layer {
    pub id: usize,
    pub name: String,
    pub visible: bool,
    pub opacity: f32,
    pub pixels: Vec<egui::Color32>,
}

pub struct QuatPaintApp {
    pub width: usize,
    pub height: usize,
    pub active_tool: PaintTool,
    pub primary_color: egui::Color32,
    pub brush_size: f32,
    pub layers: Vec<Layer>,
    pub active_layer_idx: usize,
    
    // Predlošci boja u Bazi 4 (0, 1, 2, 3 osnovna stanja + izvedene)
    pub quat_palette: Vec<egui::Color32>,
    pub start_pos: Option<egui::Pos2>,
    pub canvas_zoom: f32,
    pub status_msg: String,
}

impl Default for QuatPaintApp {
    fn default() -> Self {
        let w = 64;
        let h = 48;
        let layer0_pixels = vec![egui::Color32::TRANSPARENT; w * h];
        
        let quat_palette = vec![
            egui::Color32::BLACK,                   // State 0 (00_4) - Tama
            egui::Color32::from_rgb(0, 180, 255),   // State 1 (01_4) - Kvartat Plava
            egui::Color32::from_rgb(0, 220, 120),   // State 2 (02_4) - Neon Zelena
            egui::Color32::from_rgb(255, 100, 100), // State 3 (03_4) - Pulsirajuća Crvena
            egui::Color32::WHITE,                   // Q-Shift Max
            egui::Color32::YELLOW,                  // Q-Alert
            egui::Color32::from_rgb(180, 100, 255), // Q-Plasma
            egui::Color32::DARK_GRAY,               // Q-Substrate
        ];

        let mut app = Self {
            width: w,
            height: h,
            active_tool: PaintTool::Brush,
            primary_color: quat_palette[1],
            brush_size: 1.0,
            layers: vec![
                Layer {
                    id: 0,
                    name: "Sloj 0 (Pozadina Q0)".to_string(),
                    visible: true,
                    opacity: 1.0,
                    pixels: layer0_pixels.clone(),
                },
                Layer {
                    id: 1,
                    name: "Sloj 1 (Vektor Q1)".to_string(),
                    visible: true,
                    opacity: 1.0,
                    pixels: layer0_pixels,
                },
            ],
            active_layer_idx: 0,
            quat_palette,
            start_pos: None,
            canvas_zoom: 1.0,
            status_msg: "Quat-Paint 2.0 Spreman. Baza 4 Matrica slika [64x48].".to_string(),
        };

        app.clear_layer_with_color(0, egui::Color32::from_rgb(18, 24, 32));
        app
    }
}

impl QuatPaintApp {
    pub fn clear_layer_with_color(&mut self, layer_idx: usize, color: egui::Color32) {
        if let Some(layer) = self.layers.get_mut(layer_idx) {
            for px in layer.pixels.iter_mut() {
                *px = color;
            }
        }
    }

    pub fn draw_pixel(&mut self, x: usize, y: usize, color: egui::Color32) {
        if x < self.width && y < self.height {
            if let Some(layer) = self.layers.get_mut(self.active_layer_idx) {
                let idx = y * self.width + x;
                layer.pixels[idx] = color;
            }
        }
    }

    pub fn generate_base4_fractal(&mut self) {
        self.status_msg = "Generiranje Kvartarnog Fraktala (Mandelbrot Base-4)...".to_string();
        if let Some(layer) = self.layers.get_mut(self.active_layer_idx) {
            for y in 0..self.height {
                for x in 0..self.width {
                    let cx = (x as f32 / self.width as f32) * 3.0 - 2.0;
                    let cy = (y as f32 / self.height as f32) * 2.0 - 1.0;
                    
                    let mut zx = 0.0;
                    let mut zy = 0.0;
                    let mut iter = 0;
                    let max_iter = 16; // 4^2 iteracije

                    while zx * zx + zy * zy < 4.0 && iter < max_iter {
                        let xtemp = zx * zx - zy * zy + cx;
                        zy = 2.0 * zx * zy + cy;
                        zx = xtemp;
                        iter += 1;
                    }

                    // Mapiranje na 4 kvartarna stanja boja
                    let color = match iter % 4 {
                        0 => self.quat_palette[0],
                        1 => self.quat_palette[1],
                        2 => self.quat_palette[2],
                        _ => self.quat_palette[3],
                    };

                    layer.pixels[y * self.width + x] = color;
                }
            }
        }
        self.status_msg = "Fraktal uspješno izgeneriran u Bazi 4!".to_string();
    }

    pub fn ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("🎨 Quat-Paint (Napredni Grafički Urednik)");
        ui.separator();

        // Gornja traka s alatima i opcijama
        ui.horizontal(|ui| {
            ui.label("Alati:");
            for tool in &[
                PaintTool::Pencil,
                PaintTool::Brush,
                PaintTool::Eraser,
                PaintTool::Line,
                PaintTool::Rectangle,
                PaintTool::Circle,
                PaintTool::BucketFill,
            ] {
                if ui.selectable_label(self.active_tool == *tool, tool.name()).clicked() {
                    self.active_tool = *tool;
                }
            }
        });

        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.label("Veličina kista:");
            ui.add(egui::Slider::new(&mut self.brush_size, 1.0..=8.0).text("px"));

            ui.add_space(15.0);
            if ui.button("🌀 Generiraj Baza-4 Fraktal").clicked() {
                self.generate_base4_fractal();
            }

            if ui.button("🧹 Očisti sloj").clicked() {
                let col = if self.active_layer_idx == 0 { egui::Color32::from_rgb(18, 24, 32) } else { egui::Color32::TRANSPARENT };
                self.clear_layer_with_color(self.active_layer_idx, col);
            }
        });

        ui.add_space(8.0);
        ui.separator();

        // Glavni radni prostor (Lijevo: Paleta & Slojevi | Sredina: Platno)
        ui.columns(2, |columns| {
            // Lijevi stupac - Slojevi i Paleta
            columns[0].vertical(|ui| {
                ui.set_max_width(200.0);
                ui.strong("🎨 Kvartarna Paleta Boja:");
                ui.horizontal_wrapped(|ui| {
                    for (idx, &col) in self.quat_palette.iter().enumerate() {
                        let (rect, response) = ui.allocate_exact_size(egui::vec2(24.0, 24.0), egui::Sense::click());
                        ui.painter().rect_filled(rect, 3.0, col);
                        if self.primary_color == col {
                            ui.painter().rect_stroke(rect, 3.0, egui::Stroke::new(2.0, egui::Color32::WHITE));
                        }
                        if response.clicked() {
                            self.primary_color = col;
                            self.status_msg = format!("Odabrano stanje boje #{:02}", idx);
                        }
                    }
                });

                ui.add_space(6.0);
                ui.color_edit_button_srgba(&mut self.primary_color);

                ui.add_space(12.0);
                ui.separator();
                ui.strong("📚 Upravitelj Slojeva (Layers):");
                ui.add_space(4.0);

                for i in 0..self.layers.len() {
                    let is_active = self.active_layer_idx == i;
                    let layer_name = self.layers[i].name.clone();
                    
                    ui.group(|ui| {
                        ui.horizontal(|ui| {
                            if ui.selectable_label(is_active, &layer_name).clicked() {
                                self.active_layer_idx = i;
                            }
                            let vis_icon = if self.layers[i].visible { "👁️" } else { "🚫" };
                            if ui.small_button(vis_icon).clicked() {
                                self.layers[i].visible = !self.layers[i].visible;
                            }
                        });
                        ui.horizontal(|ui| {
                            ui.label("Prozirnost:");
                            ui.add(egui::Slider::new(&mut self.layers[i].opacity, 0.0..=1.0).text(""));
                        });
                    });
                    ui.add_space(2.0);
                }

                if ui.button("➕ Dodaj novi sloj").clicked() {
                    let next_id = self.layers.len();
                    self.layers.push(Layer {
                        id: next_id,
                        name: format!("Sloj {} (Q{})", next_id, next_id % 4),
                        visible: true,
                        opacity: 1.0,
                        pixels: vec![egui::Color32::TRANSPARENT; self.width * self.height],
                    });
                }
            });

            // Desni stupac - Interaktivno Platno (Canvas)
            columns[1].vertical(|ui| {
                ui.strong(format!("🖼️ Platno (Rezolucija: {}x{} pika - Baza 4 Matrica):", self.width, self.height));
                ui.add_space(4.0);

                let canvas_size = egui::vec2(self.width as f32 * 7.0, self.height as f32 * 7.0);
                let (response, painter) = ui.allocate_painter(canvas_size, egui::Sense::drag());

                let rect = response.rect;
                painter.rect_filled(rect, 0.0, egui::Color32::from_rgb(10, 12, 16));

                // Renderiranje slojeva odozdo prema gore
                for layer in &self.layers {
                    if !layer.visible {
                        continue;
                    }
                    for y in 0..self.height {
                        for x in 0..self.width {
                            let idx = y * self.width + x;
                            let px_color = layer.pixels[idx];
                            if px_color != egui::Color32::TRANSPARENT {
                                let px_rect = egui::Rect::from_min_size(
                                    egui::pos2(rect.min.x + (x as f32 * 7.0), rect.min.y + (y as f32 * 7.0)),
                                    egui::vec2(7.0, 7.0),
                                );
                                let final_color = egui::Color32::from_rgba_premultiplied(
                                    px_color.r(),
                                    px_color.g(),
                                    px_color.b(),
                                    (px_color.a() as f32 * layer.opacity) as u8,
                                );
                                painter.rect_filled(px_rect, 0.0, final_color);
                            }
                        }
                    }
                }

                // Crtanje po platnu pomoću miša
                if response.dragged() || response.clicked() {
                    if let Some(pointer_pos) = response.interact_pointer_pos() {
                        let rel_x = ((pointer_pos.x - rect.min.x) / 7.0) as i32;
                        let rel_y = ((pointer_pos.y - rect.min.y) / 7.0) as i32;

                        if rel_x >= 0 && rel_x < self.width as i32 && rel_y >= 0 && rel_y < self.height as i32 {
                            let draw_color = match self.active_tool {
                                PaintTool::Eraser => egui::Color32::TRANSPARENT,
                                _ => self.primary_color,
                            };

                            let radius = self.brush_size as i32;
                            for dy in -radius..=radius {
                                for dx in -radius..=radius {
                                    let px = rel_x + dx;
                                    let py = rel_y + dy;
                                    if px >= 0 && px < self.width as i32 && py >= 0 && py < self.height as i32 {
                                        self.draw_pixel(px as usize, py as usize, draw_color);
                                    }
                                }
                            }
                        }
                    }
                }

                painter.rect_stroke(rect, 0.0, egui::Stroke::new(1.0, egui::Color32::from_rgb(0, 200, 255)));
            });
        });

        ui.add_space(10.0);
        ui.separator();
        ui.colored_label(egui::Color32::from_rgb(0, 220, 120), &self.status_msg);
    }
}