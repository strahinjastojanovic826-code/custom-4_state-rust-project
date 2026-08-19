use eframe::egui;

#[derive(Clone, Copy, PartialEq)]
pub enum BlockType {
    Free,
    Used,
    Fragmented,
}

pub struct DefragApp {
    pub blocks: Vec<BlockType>,
    pub progress: f32,
    pub is_running: bool,
    pub status: String,
}

impl Default for DefragApp {
    fn default() -> Self {
        let mut blocks = vec![BlockType::Free; 120];
        for i in 0..120 {
            if i % 3 == 0 {
                blocks[i] = BlockType::Used;
            } else if i % 5 == 0 {
                blocks[i] = BlockType::Fragmented;
            }
        }
        Self {
            blocks,
            progress: 0.0,
            is_running: false,
            status: "Spremno za defragmentaciju kvartarnih sektora.".to_string(),
        }
    }
}

impl DefragApp {
    pub fn ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("🧩 Kvartarni Disk Defragmentator (Quat-Defrag)");
        ui.separator();
        ui.label("Slažemo razbacane bitove da sustav juri brže od glisera na Savi!");

        ui.add_space(8.0);

        ui.horizontal(|ui| {
            if ui.button("🚀 Pokreni Defragmentaciju").clicked() && !self.is_running {
                self.is_running = true;
                self.progress = 0.0;
                self.status = "Tražim i preseljavam fragmentirane dijelove...".to_string();
            }
            if ui.button("🔄 Razbacaj Disk (Chaos Mode)").clicked() {
                self.is_running = false;
                self.progress = 0.0;
                for (i, b) in self.blocks.iter_mut().enumerate() {
                    if i % 3 == 0 { *b = BlockType::Used; }
                    else if i % 5 == 0 { *b = BlockType::Fragmented; }
                    else { *b = BlockType::Free; }
                }
                self.status = "Disk vraćen u stanjski kaos.".to_string();
            }
        });

        ui.add_space(8.0);

        if self.is_running {
            self.progress += 0.02;
            if self.progress >= 1.0 {
                self.progress = 1.0;
                self.is_running = false;
                
                let mut count_used = 0;
                for b in &self.blocks {
                    if *b == BlockType::Used || *b == BlockType::Fragmented {
                        count_used += 1;
                    }
                }
                for i in 0..self.blocks.len() {
                    if i < count_used {
                        self.blocks[i] = BlockType::Used;
                    } else {
                        self.blocks[i] = BlockType::Free;
                    }
                }
                self.status = "Defragmentacija uspješno završena! Sve čisto i složeno.".to_string();
            }
        }

        ui.add(egui::ProgressBar::new(self.progress).show_percentage());
        ui.add_space(10.0);

        ui.heading("Karta Klastera Diska:");
        ui.horizontal(|ui| {
            ui.colored_label(egui::Color32::from_rgb(37, 99, 235), "■ Zauzeto");
            ui.add_space(8.0);
            ui.colored_label(egui::Color32::from_rgb(220, 38, 38), "■ Fragmentirano");
            ui.add_space(8.0);
            ui.colored_label(egui::Color32::from_rgb(71, 85, 105), "■ Slobodno");
        });

        ui.add_space(6.0);

        let size = egui::vec2(ui.available_width(), 170.0);
        let (response, painter) = ui.allocate_painter(size, egui::Sense::hover());
        painter.rect_filled(response.rect, 4.0, egui::Color32::from_rgb(15, 23, 42));

        let cols = 15;
        let rows = 8;
        let cell_w = response.rect.width() / cols as f32;
        let cell_h = response.rect.height() / rows as f32;

        for (i, block) in self.blocks.iter().enumerate() {
            let c = i % cols;
            let r = i / cols;
            if r >= rows { break; }

            let x = response.rect.min.x + c as f32 * cell_w + 2.0;
            let y = response.rect.min.y + r as f32 * cell_h + 2.0;
            let block_rect = egui::Rect::from_min_size(egui::pos2(x, y), egui::vec2(cell_w - 4.0, cell_h - 4.0));

            let color = match block {
                BlockType::Used => egui::Color32::from_rgb(37, 99, 235),
                BlockType::Fragmented => egui::Color32::from_rgb(220, 38, 38),
                BlockType::Free => egui::Color32::from_rgb(71, 85, 105),
            };

            painter.rect_filled(block_rect, 2.0, color);
        }

        ui.add_space(10.0);
        ui.label(format!("Status: {}", self.status));
    }
}