use eframe::egui;

pub struct ManagedWindow {
    pub id: usize,
    pub title: String,
    pub is_minimized: bool,
    pub position: [f32; 2],
    pub size: [f32; 2],
}

pub struct QuatWMApp {
    pub windows: Vec<ManagedWindow>,
    pub layout_mode: WindowLayoutMode,
    pub snap_to_edges: bool,
    pub window_opacity: f32,
}

#[derive(PartialEq, Clone, Copy)]
pub enum WindowLayoutMode {
    Floating,
    TiledGrid,
    Cascaded,
}

impl Default for QuatWMApp {
    fn default() -> Self {
        Self {
            windows: vec![
                ManagedWindow { id: 1, title: "📁 Quat-FS (Disk)".to_string(), is_minimized: false, position: [50.0, 50.0], size: [300.0, 200.0] },
                ManagedWindow { id: 2, title: "📜 Quat-Script".to_string(), is_minimized: false, position: [380.0, 50.0], size: [320.0, 220.0] },
                ManagedWindow { id: 3, title: "🔊 Quat-Audio".to_string(), is_minimized: true, position: [100.0, 280.0], size: [280.0, 180.0] },
                ManagedWindow { id: 4, title: "🧊 Quat-Compiz".to_string(), is_minimized: false, position: [420.0, 290.0], size: [300.0, 200.0] },
            ],
            layout_mode: WindowLayoutMode::Floating,
            snap_to_edges: true,
            window_opacity: 0.9,
        }
    }
}

impl QuatWMApp {
    pub fn ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("🪟 Kvartarni WM (Floating Window Manager)");
        ui.separator();
        ui.label("Upravljanje lebdećim prozorima, pozicijama, slojevima i algoritmima rasporeda (Baza 4).");
        ui.add_space(10.0);

        ui.horizontal(|ui| {
            ui.label("Način slaganja prozora:");
            ui.selectable_value(&mut self.layout_mode, WindowLayoutMode::Floating, "🪟 Lebdeći");
            ui.selectable_value(&mut self.layout_mode, WindowLayoutMode::TiledGrid, "📐 Mreža (Tiled)");
            ui.selectable_value(&mut self.layout_mode, WindowLayoutMode::Cascaded, "📚 Kaskadno");
        });

        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.checkbox(&mut self.snap_to_edges, "🧲 Privlačenje rubova (Edge Snapping)");
            ui.add_space(15.0);
            ui.label("Alpha prozirnost:");
            ui.add(egui::Slider::new(&mut self.window_opacity, 0.5..=1.0).text(""));
        });

        ui.add_space(10.0);
        ui.strong("Popis aktivnih prozora sustava:");
        ui.add_space(4.0);

        egui::ScrollArea::vertical().max_height(210.0).show(ui, |ui| {
            for win in &mut self.windows {
                ui.group(|ui| {
                    ui.horizontal(|ui| {
                        ui.strong(&win.title);
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if win.is_minimized {
                                if ui.small_button("🔼 Vrati").clicked() {
                                    win.is_minimized = false;
                                }
                            } else {
                                if ui.small_button("🔽 Minimiziraj").clicked() {
                                    win.is_minimized = true;
                                }
                            }
                        });
                    });
                    ui.horizontal(|ui| {
                        ui.label(format!("Poz: [{:.0}, {:.0}]", win.position[0], win.position[1]));
                        ui.label(format!("Dimenzije: [{:.0} x {:.0}]", win.size[0], win.size[1]));
                        let status_txt = if win.is_minimized { "Minimiziran" } else { "Aktivan" };
                        ui.colored_label(if win.is_minimized { egui::Color32::YELLOW } else { egui::Color32::from_rgb(0, 220, 120) }, status_txt);
                    });
                });
                ui.add_space(4.0);
            }
        });

        ui.add_space(10.0);
        ui.separator();
        if ui.button("⚡ Prisili osvježavanje rasporeda (Layout Refresh)").clicked() {
            match self.layout_mode {
                WindowLayoutMode::Floating => {
                    let mut x = 40.0;
                    let mut y = 40.0;
                    for win in &mut self.windows {
                        win.position = [x, y];
                        x += 30.0;
                        y += 30.0;
                    }
                }
                WindowLayoutMode::TiledGrid => {
                    let coords = vec![[20.0, 20.0], [360.0, 20.0], [20.0, 250.0], [360.0, 250.0]];
                    for (i, win) in self.windows.iter_mut().enumerate() {
                        if i < coords.len() {
                            win.position = coords[i];
                            win.size = [320.0, 210.0];
                        }
                    }
                }
                WindowLayoutMode::Cascaded => {
                    let mut x = 50.0;
                    let mut y = 50.0;
                    for win in &mut self.windows {
                        win.position = [x, y];
                        x += 40.0;
                        y += 40.0;
                    }
                }
            }
        }
        ui.label("💡 Kvartarni WM osigurava da nijedan prozor ne ispadne iz memorijskog okvira baze 4.");
    }
}