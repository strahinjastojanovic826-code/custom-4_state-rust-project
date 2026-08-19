use eframe::egui;

pub struct VideoPlayerApp {
    pub file_path: String,
    pub is_playing: bool,
    pub current_time: f32,
    pub duration: f32,
    pub volume: f32,
    pub speed: f32,
    pub status: String,
}

impl Default for VideoPlayerApp {
    fn default() -> Self {
        Self {
            file_path: "video.mp4".to_string(),
            is_playing: false,
            current_time: 0.0,
            duration: 180.0, // Pretpostavljeno trajanje 3 minute
            volume: 0.8,
            speed: 1.0,
            status: "Spremno za učitavanje videa.".to_string(),
        }
    }
}

impl VideoPlayerApp {
    pub fn ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("🎬 Kvartarni MP4 Video Plejer Pro");
        ui.separator();

        ui.horizontal(|ui| {
            ui.label("Video fajl:");
            ui.text_edit_singleline(&mut self.file_path);
            if ui.button("📂 Učitaj").clicked() {
                self.status = format!("Učitan video: {}", self.file_path);
            }
        });

        ui.add_space(10.0);

        // Ekran za prikaz videa (crno platno s indikatorom stanja)
        let video_size = egui::vec2(ui.available_width(), 260.0);
        let (rect, _response) = ui.allocate_exact_size(video_size, egui::Sense::hover());
        
        ui.painter().rect_filled(rect, 6.0, egui::Color32::BLACK);
        
        let center = rect.center();
        let display_text = if self.is_playing {
            "▶ Reprodukcija videa u tijeku..."
        } else {
            "⏸ Video pauziran"
        };
        
        ui.painter().text(
            center,
            egui::Align2::CENTER_CENTER,
            display_text,
            egui::FontId::proportional(16.0),
            egui::Color32::WHITE,
        );

        ui.add_space(10.0);

        // Timeline slider za premotavanje
        ui.horizontal(|ui| {
            ui.label(format!("{:.1}s", self.current_time));
            ui.add(egui::Slider::new(&mut self.current_time, 0.0..=self.duration).text("Pozicija"));
            ui.label(format!("{:.1}s", self.duration));
        });

        ui.add_space(8.0);

        // Glavne kontrole plejera
        ui.horizontal(|ui| {
            if ui.button(if self.is_playing { "⏸ Pauza" } else { "▶ Pusti" }).clicked() {
                self.is_playing = !self.is_playing;
                self.status = if self.is_playing { "Video pokrenut." } else { "Video pauziran." }.to_string();
            }

            if ui.button("⏹ Stop").clicked() {
                self.is_playing = false;
                self.current_time = 0.0;
                self.status = "Video vraćen na početak.".to_string();
            }

            ui.separator();

            ui.label("🔊");
            ui.add(egui::Slider::new(&mut self.volume, 0.0..=1.0).text("Glasnoća"));

            ui.separator();

            ui.label("Brzina:");
            if ui.selectable_label(self.speed == 0.5, "0.5x").clicked() { self.speed = 0.5; }
            if ui.selectable_label(self.speed == 1.0, "1.0x").clicked() { self.speed = 1.0; }
            if ui.selectable_label(self.speed == 2.0, "2.0x").clicked() { self.speed = 2.0; }
        });

        ui.add_space(8.0);
        ui.label(format!("Status: {}", self.status));
    }
}