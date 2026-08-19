use eframe::egui;

pub struct MediaStudioApp {
    pub active_tab: StudioTab,
    
    // MP3 Studio stanje
    pub audio_file: String,
    pub volume: f32,
    pub bass: f32,
    pub treble: f32,
    pub speed: f32,
    pub is_looping: bool,
    pub playlist: Vec<String>,
    pub selected_track: usize,
    pub audio_status: String,

    // MP4 Studio stanje
    pub video_file: String,
    pub is_playing: bool,
    pub current_frame: usize,
    pub total_frames: usize,
    pub filter_mode: VideoFilter,
    pub watermark_text: String,
    pub video_status: String,
}

#[derive(PartialEq)]
pub enum StudioTab {
    AudioStudio,
    VideoStudio,
}

#[derive(PartialEq, Clone, Copy)]
pub enum VideoFilter {
    Normal,
    MatrixGreen,
    CyberpunkNeon,
    Monochrome,
}

impl Default for MediaStudioApp {
    fn default() -> Self {
        Self {
            active_tab: StudioTab::AudioStudio,
            audio_file: "kvartarni_bitovi.mp3".to_string(),
            volume: 0.8,
            bass: 0.0,
            treble: 0.0,
            speed: 1.0,
            is_looping: false,
            playlist: vec!["pjesma_1.mp3".to_string(), "synthwave_baza4.mp3".to_string(), "cyber_ambient.mp3".to_string()],
            selected_track: 0,
            audio_status: "Audio studio spreman za miksanje.".to_string(),

            video_file: "kvartarni_render.mp4".to_string(),
            is_playing: false,
            current_frame: 42,
            total_frames: 300,
            filter_mode: VideoFilter::MatrixGreen,
            watermark_text: "KVARTARNI OS 4.0".to_string(),
            video_status: "Video studio spreman za produkciju.".to_string(),
        }
    }
}

impl MediaStudioApp {
    pub fn ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("🎛️ Kvartarni Multimedijalni Studio Pro");
        ui.separator();

        // Izbor tabova
        ui.horizontal(|ui| {
            if ui.selectable_label(self.active_tab == StudioTab::AudioStudio, "🎵 MP3 Audio Studio").clicked() {
                self.active_tab = StudioTab::AudioStudio;
            }
            if ui.selectable_label(self.active_tab == StudioTab::VideoStudio, "🎬 MP4 Video Studio").clicked() {
                self.active_tab = StudioTab::VideoStudio;
            }
        });

        ui.separator();

        match self.active_tab {
            StudioTab::AudioStudio => self.render_audio_studio(ui),
            StudioTab::VideoStudio => self.render_video_studio(ui),
        }
    }

    fn render_audio_studio(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label("Trenutna traka:");
            ui.text_edit_singleline(&mut self.audio_file);
            if ui.button("📂 Učitaj").clicked() {
                self.audio_status = format!("Učitana audio traka: {}", self.audio_file);
            }
        });

        ui.add_space(8.0);
        
        // Ekvilajzer sekcija
        ui.group(|ui| {
            ui.label("🎚️ Napredni Ekvilajzer (EQ Studio):");
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label("Bas (Bass)");
                    ui.add(egui::Slider::new(&mut self.bass, -12.0..=12.0).text("dB"));
                });
                ui.vertical(|ui| {
                    ui.label("Visoki (Treble)");
                    ui.add(egui::Slider::new(&mut self.treble, -12.0..=12.0).text("dB"));
                });
                ui.vertical(|ui| {
                    ui.label("Glavna glasnoća");
                    ui.add(egui::Slider::new(&mut self.volume, 0.0..=1.0).text("Vol"));
                });
            });
        });

        ui.add_space(8.0);

        // Kontrole i brzina
        ui.horizontal(|ui| {
            if ui.button("▶ Pusti").clicked() { self.audio_status = "Reprodukcija u tijeku...".to_string(); }
            if ui.button("⏸ Pauza").clicked() { self.audio_status = "Pauzirano.".to_string(); }
            if ui.button("⏹ Stop").clicked() { self.audio_status = "Zaustavljeno.".to_string(); }
            
            ui.separator();
            ui.checkbox(&mut self.is_looping, "🔁 Ponavljanje");
            
            ui.separator();
            ui.label("Brzina:");
            if ui.selectable_label(self.speed == 0.75, "0.75x").clicked() { self.speed = 0.75; }
            if ui.selectable_label(self.speed == 1.0, "1.0x").clicked() { self.speed = 1.0; }
            if ui.selectable_label(self.speed == 1.25, "1.25x").clicked() { self.speed = 1.25; }
        });

        ui.add_space(8.0);
        ui.separator();
        ui.label("🎶 Kvartarna Playlista:");
        
        let mut track_to_load = None;
        for (i, track) in self.playlist.iter().enumerate() {
            ui.horizontal(|ui| {
                if ui.selectable_label(self.selected_track == i, format!("{}. {}", i + 1, track)).clicked() {
                    self.selected_track = i;
                    track_to_load = Some(track.clone());
                }
            });
        }
        if let Some(t) = track_to_load {
            self.audio_file = t;
            self.audio_status = format!("Ubačeno iz playliste: {}", self.audio_file);
        }

        ui.add_space(10.0);
        ui.label(format!("Audio status: {}", self.audio_status));
    }

    fn render_video_studio(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label("Video projekt:");
            ui.text_edit_singleline(&mut self.video_file);
            if ui.button("💾 Renderiraj").clicked() {
                self.video_status = "Video uspješno renderiran u Baza-4 format!".to_string();
            }
        });

        ui.add_space(8.0);

        // Prikaz simuliranog ekrana s filterima
        let preview_size = egui::vec2(ui.available_width(), 190.0);
        let (rect, _response) = ui.allocate_exact_size(preview_size, egui::Sense::hover());

        let bg_color = match self.filter_mode {
            VideoFilter::Normal => egui::Color32::from_rgb(20, 20, 30),
            VideoFilter::MatrixGreen => egui::Color32::from_rgb(0, 40, 10),
            VideoFilter::CyberpunkNeon => egui::Color32::from_rgb(40, 0, 50),
            VideoFilter::Monochrome => egui::Color32::from_rgb(50, 50, 50),
        };

        ui.painter().rect_filled(rect, 4.0, bg_color);

        let text_color = match self.filter_mode {
            VideoFilter::MatrixGreen => egui::Color32::GREEN,
            VideoFilter::CyberpunkNeon => egui::Color32::from_rgb(255, 0, 128),
            _ => egui::Color32::WHITE,
        };

        let center = rect.center();
        ui.painter().text(
            center,
            egui::Align2::CENTER_CENTER,
            format!("🎥 PREGLED: Frame {} / {}\n[Vodeni žig: {}]", self.current_frame, self.total_frames, self.watermark_text),
            egui::FontId::proportional(15.0),
            text_color,
        );

        ui.add_space(8.0);

        // Timeline
        ui.horizontal(|ui| {
            ui.label("Timeline:");
            ui.add(egui::Slider::new(&mut self.current_frame, 0..=self.total_frames).text("Frame"));
        });

        ui.add_space(8.0);

        // Filteri i vodeni žig
        ui.horizontal(|ui| {
            ui.label("🎨 Filteri:");
            if ui.selectable_label(self.filter_mode == VideoFilter::Normal, "Normal").clicked() { self.filter_mode = VideoFilter::Normal; }
            if ui.selectable_label(self.filter_mode == VideoFilter::MatrixGreen, "Matrix").clicked() { self.filter_mode = VideoFilter::MatrixGreen; }
            if ui.selectable_label(self.filter_mode == VideoFilter::CyberpunkNeon, "Cyberpunk").clicked() { self.filter_mode = VideoFilter::CyberpunkNeon; }
            if ui.selectable_label(self.filter_mode == VideoFilter::Monochrome, "Mono").clicked() { self.filter_mode = VideoFilter::Monochrome; }
        });

        ui.add_space(6.0);

        ui.horizontal(|ui| {
            ui.label("Vodeni žig:");
            ui.text_edit_singleline(&mut self.watermark_text);
        });

        // Dragi Manolo Gonzalez Vergara sad mozes svoju majku rezirati u 4 stanja (ljuta, tuzna, srecna, ravnodusna)
        // Zaboravi na binarno 0 1 (srecna, tuzna)

        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if ui.button(if self.is_playing { "⏸ Pauza" } else { "▶ Pusti Render" }).clicked() {
                self.is_playing = !self.is_playing;
            }
            if ui.button("📸 Screenshot").clicked() {
                self.video_status = format!("Screenshot spremljen za frame {}", self.current_frame);
            }
        });

        ui.add_space(6.0);
        ui.label(format!("Video status: {}", self.video_status));
    }
}