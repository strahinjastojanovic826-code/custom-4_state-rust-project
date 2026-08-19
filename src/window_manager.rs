use eframe::egui;

pub struct VirtualWin {
    pub id: usize,
    pub title: String,
    pub pos: egui::Pos2,
    pub size: egui::Vec2,
    pub content: String,
    pub minimized: bool,
}

pub struct WindowManagerApp {
    pub windows: Vec<VirtualWin>,
    pub next_id: usize,
    pub active_window: Option<usize>,
}

impl Default for WindowManagerApp {
    fn default() -> Self {
        Self {
            windows: vec![
                VirtualWin {
                    id: 0,
                    title: "Dobrodošli.txt".to_string(),
                    pos: egui::pos2(40.0, 40.0),
                    size: egui::vec2(220.0, 150.0),
                    content: "Dobrodošli u vlastiti Kvartarni Window Manager!\nMožete pomicati prozore hvatanjem za naslovnu traku.".to_string(),
                    minimized: false,
                },
                VirtualWin {
                    id: 1,
                    title: "Sustav_Info.sys".to_string(),
                    pos: egui::pos2(280.0, 70.0),
                    size: egui::vec2(240.0, 160.0),
                    content: "Kernel: Kvartarni OS (Baza 4)\nGrafika: Softverski Rasterizator\nStanje: Svemirski stabilno.".to_string(),
                    minimized: false,
                },
            ],
            next_id: 2,
            active_window: Some(0),
        }
    }
}

impl WindowManagerApp {
    pub fn ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("🪟 Kvartarni Window Manager (Prozorski Sustav)");
        ui.separator();
        
        ui.horizontal(|ui| {
            if ui.button("➕ Otvori Novi Prozor").clicked() {
                let id = self.next_id;
                self.next_id += 1;
                self.windows.push(VirtualWin {
                    id,
                    title: format!("Prozor #{}", id),
                    pos: egui::pos2(80.0 + (id as f32 * 18.0), 90.0 + (id as f32 * 18.0)),
                    size: egui::vec2(210.0, 140.0),
                    content: format!("Ovo je radni prostor za novokreirani prozor ID: {}.", id),
                    minimized: false,
                });
                self.active_window = Some(self.windows.len() - 1);
            }
            if ui.button("📐 Složi (Tile Layout)").clicked() {
                for (i, w) in self.windows.iter_mut().enumerate() {
                    w.pos = egui::pos2(20.0 + (i as f32 * 150.0) % 450.0, 30.0 + ((i / 3) as f32 * 130.0));
                }
            }
        });

        ui.add_space(8.0);

        // Radna površina (Canvas) unutar koje živje naši virtualni prozori
        let canvas_size = egui::vec2(ui.available_width(), 350.0);
        let (response, painter) = ui.allocate_painter(canvas_size, egui::Sense::click_and_drag());
        
        painter.rect_filled(response.rect, 6.0, egui::Color32::from_rgb(15, 23, 42));
        let rect = response.rect;

        let mut close_idx = None;
        let mut bring_to_front = None;

        for (i, win) in self.windows.iter_mut().enumerate() {
            if win.minimized {
                continue;
            }

            let win_rect = egui::Rect::from_min_size(rect.min + win.pos.to_vec2(), win.size);
            let title_bar_rect = egui::Rect::from_min_size(win_rect.min, egui::vec2(win_rect.width(), 24.0));
            
            let is_active = self.active_window == Some(i);
            let header_color = if is_active {
                egui::Color32::from_rgb(37, 99, 235)
            } else {
                egui::Color32::from_rgb(71, 85, 105)
            };

            // Crtanje prozora
            painter.rect_filled(win_rect, 4.0, egui::Color32::from_rgb(30, 41, 59));
            painter.rect_filled(title_bar_rect, 4.0, header_color);
            painter.rect_stroke(win_rect, 4.0, egui::Stroke::new(1.0, egui::Color32::from_rgb(148, 163, 184)));

            // Naslov
            painter.text(
                title_bar_rect.min + egui::vec2(8.0, 4.0),
                egui::Align2::LEFT_TOP,
                &win.title,
                egui::FontId::proportional(12.0),
                egui::Color32::WHITE,
            );

            // Gumb za zatvaranje [X]
            let close_btn_rect = egui::Rect::from_min_size(title_bar_rect.right_top() - egui::vec2(22.0, -4.0), egui::vec2(16.0, 16.0));
            painter.rect_filled(close_btn_rect, 2.0, egui::Color32::from_rgb(220, 38, 38));
            painter.text(
                close_btn_rect.center(),
                egui::Align2::CENTER_CENTER,
                "×",
                egui::FontId::proportional(12.0),
                egui::Color32::WHITE,
            );

            let pointer_pos = ui.input(|inp| inp.pointer.interact_pos());
            if let Some(pos) = pointer_pos {
                if ui.input(|inp| inp.pointer.any_pressed()) {
                    if title_bar_rect.contains(pos) {
                        bring_to_front = Some(i);
                    }
                    if close_btn_rect.contains(pos) {
                        close_idx = Some(i);
                    }
                }

                // Dragging (pomicanje prozora mišem)
                if title_bar_rect.contains(pos) && ui.input(|inp| inp.pointer.primary_down()) {
                    if self.active_window == Some(i) {
                        let delta = ui.input(|inp| inp.pointer.delta());
                        win.pos += delta;
                        win.pos.x = win.pos.x.clamp(0.0, rect.width() - win.size.x);
                        win.pos.y = win.pos.y.clamp(0.0, rect.height() - win.size.y);
                    }
                }
            }

            // Sadržaj prozora
            let content_pos = win_rect.min + egui::vec2(8.0, 32.0);
            painter.text(
                content_pos,
                egui::Align2::LEFT_TOP,
                &win.content,
                egui::FontId::monospace(11.0),
                egui::Color32::from_rgb(226, 232, 240),
            );
        }

        if let Some(idx) = bring_to_front {
            self.active_window = Some(idx);
            let w = self.windows.remove(idx);
            self.windows.push(w);
            self.active_window = Some(self.windows.len() - 1);
        }

        if let Some(idx) = close_idx {
            self.windows.remove(idx);
            self.active_window = if self.windows.is_empty() { None } else { Some(self.windows.len() - 1) };
        }

        ui.add_space(6.0);
        ui.label(format!("Aktivni virtualni prozori na radnoj površini: {}", self.windows.len()));
    }
}