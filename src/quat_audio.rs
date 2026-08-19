use eframe::egui;
use rodio::{OutputStream, OutputStreamHandle, Sink, Source};

pub struct QuatAudioApp {
    _stream: Option<OutputStream>,
    stream_handle: Option<OutputStreamHandle>,
    volume: f32,
    status_msg: String,
}

impl Default for QuatAudioApp {
    fn default() -> Self {
        let (stream, stream_handle) = match OutputStream::try_default() {
            Ok((s, h)) => (Some(s), Some(h)),
            Err(_) => (None, None),
        };
        Self {
            _stream: stream,
            stream_handle,
            volume: 0.5,
            status_msg: "Audio podsustav spreman za kvartarne frekvencije.".to_string(),
        }
    }
}

impl QuatAudioApp {
    pub fn play_tone(&mut self, freq: f32, duration_ms: u64) {
        if let Some(ref handle) = self.stream_handle {
            if let Ok(sink) = Sink::try_new(handle) {
                sink.set_volume(self.volume);
                let source = rodio::source::SineWave::new(freq)
                    .take_duration(std::time::Duration::from_millis(duration_ms))
                    .amplify(self.volume);
                sink.append(source);
                sink.detach(); // Pusti u pozadini bez blokiranja sučelja
                self.status_msg = format!("Sviram frekvenciju: {} Hz (Baza 4 ton)", freq);
            } else {
                self.status_msg = "Greška: Nije moguće kreirati audio sink.".to_string();
            }
        } else {
            self.status_msg = "Upozorenje: Nema detektiranog zvučnog kartica/uređaja.".to_string();
        }
    }

    pub fn ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("🔊 Quat-Audio (Kvartarni Zvučni Sustav)");
        ui.separator();
        ui.label("Upravljajte zvučnim efektima, testirajte frekvencije tranzistora i slušajte ritam baze 4.");
        ui.add_space(10.0);

        ui.horizontal(|ui| {
            ui.label("Glavna glasnoća:");
            ui.add(egui::Slider::new(&mut self.volume, 0.0..=1.0).text(""));
        });

        ui.add_space(10.0);
        ui.strong("Kvartarne frekvencijske stanice (0, 1, 2, 3):");
        ui.add_space(4.0);
        
        ui.horizontal(|ui| {
            if ui.button("🎵 Stanje 0 (220 Hz)").clicked() {
                self.play_tone(220.0, 300);
            }
            if ui.button("🎵 Stanje 1 (440 Hz)").clicked() {
                self.play_tone(440.0, 300);
            }
            if ui.button("🎵 Stanje 2 (660 Hz)").clicked() {
                self.play_tone(660.0, 300);
            }
            if ui.button("🎵 Stanje 3 (880 Hz)").clicked() {
                self.play_tone(880.0, 300);
            }
        });

        ui.add_space(15.0);
        ui.heading("Sistemski zvučni efekti:");
        ui.add_space(4.0);
        
        ui.horizontal(|ui| {
            if ui.button("⚠️ Greška (Niski ton)").clicked() {
                self.play_tone(130.0, 400);
            }
            if ui.button("💾 Spremljeno (Visoki ton)").clicked() {
                self.play_tone(1200.0, 150);
            }
            if ui.button("🚀 Boot jingle").clicked() {
                self.play_tone(523.25, 150); // C5
            }
        });

        ui.add_space(15.0);
        ui.separator();
        ui.colored_label(egui::Color32::from_rgb(0, 220, 120), &self.status_msg);
    }
}