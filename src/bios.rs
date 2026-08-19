use eframe::egui;

pub struct BiosApp {
    pub boot_log: Vec<String>,
    pub ram_tested: usize,
    pub is_booted: bool,
}

impl Default for BiosApp {
    fn default() -> Self {
        let mut bios = Self {
            boot_log: Vec::new(),
            ram_tested: 0,
            is_booted: false,
        };
        bios.start_post();
        bios
    }
}

impl BiosApp {
    pub fn start_post(&mut self) {
        self.boot_log.clear();
        self.ram_tested = 0;
        self.is_booted = false;
        self.boot_log.push("QUAT-BIOS v4.12 [Copyright (C) 2026 Quaternary Systems Inc.]".to_string());
        self.boot_log.push("Main Processor: QuatCore Base-4 RISC @ 4.0 GHz".to_string());
        self.boot_log.push("Initializing Motherboard Chipset... [OK]".to_string());
    }

    pub fn ui(&mut self, ui: &mut egui::Ui, open_desktop: &mut bool) {
        ui.heading("🖥️ Kvartarni BIOS / Boot Ekran");
        ui.separator();
        ui.label("Inicijalizacija hardvera, provjera kvartarnih registara i RAM-a...");

        ui.add_space(8.0);

        // Simulacija punjenja memorije ako POST još traje
        if self.ram_tested < 2048 {
            self.ram_tested += 128;
            if self.ram_tested >= 2048 {
                self.boot_log.push("Base Memory: 2048 Quat-Bytes OK [Zero Errors]".to_string());
                self.boot_log.push("Detecting Primary Master... [Virtual Disk quat_disk.json found]".to_string());
                self.boot_log.push("Chiptune Sound Coprocessor AY-8910... [DETECTED]".to_string());
                self.boot_log.push("POST Completed Successfully. System ready to boot.".to_string());
                self.is_booted = true;
            }
        }

        // Retro BIOS vizualni prozor (Crna pozadina, zeleni/žuti tekst)
        let size = egui::vec2(ui.available_width(), 240.0);
        let (response, painter) = ui.allocate_painter(size, egui::Sense::hover());
        painter.rect_filled(response.rect, 4.0, egui::Color32::from_rgb(5, 5, 12));

        let mut y_offset = response.rect.min.y + 8.0;
        for line in &self.boot_log {
            painter.text(
                egui::pos2(response.rect.min.x + 8.0, y_offset),
                egui::Align2::LEFT_TOP,
                line,
                egui::FontId::monospace(11.0),
                egui::Color32::from_rgb(0, 255, 120),
            );
            y_offset += 16.0;
        }

        if !self.is_booted {
            let test_msg = format!("Checking Quat-RAM: {} KB / 2048 KB...", self.ram_tested);
            painter.text(
                egui::pos2(response.rect.min.x + 8.0, y_offset),
                egui::Align2::LEFT_TOP,
                &test_msg,
                egui::FontId::monospace(11.0),
                egui::Color32::from_rgb(255, 230, 0),
            );
        }

        ui.add_space(10.0);
        ui.horizontal(|ui| {
            if ui.button("🔄 Hladni Reset (Reboot)").clicked() {
                self.start_post();
            }
            if ui.button("🚀 Bootiraj Kvartarni OS").clicked() {
                *open_desktop = true;
            }
        });
    }
}