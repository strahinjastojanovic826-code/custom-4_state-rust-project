use eframe::egui;
use rodio::{Decoder, OutputStream, OutputStreamHandle, Sink};
use std::fs::File;
use std::io::BufReader;
use std::sync::Arc;

pub struct AudioPlayerApp {
    pub file_path: String,
    pub volume: f32,
    pub is_playing: bool,
    pub status: String,
    _stream: Option<OutputStream>,
    stream_handle: Option<OutputStreamHandle>,
    sink: Option<Arc<Sink>>,
}

impl Default for AudioPlayerApp {
    fn default() -> Self {
        let (stream_handle, stream) = match OutputStream::try_default() {
            Ok((s, h)) => (Some(h), Some(s)),
            Err(_) => (None, None),
        };

        let sink = stream_handle.as_ref().and_then(|h| Sink::try_new(h).ok()).map(Arc::new);

        Self {
            file_path: "pjesma.mp3".to_string(),
            volume: 0.5,
            is_playing: false,
            status: "Spremno za svirku.".to_string(),
            _stream: stream,
            stream_handle,
            sink,
        }
    }
}

impl AudioPlayerApp {
    pub fn ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("🎵 Kvartarni MP3 & Audio Plejer");
        ui.separator();

        ui.horizontal(|ui| {
            ui.label("Putanja do MP3:");
            ui.text_edit_singleline(&mut self.file_path);
        });

        ui.add_space(10.0);

        // Kontrole reprodukcije
        ui.horizontal(|ui| {
            if ui.button("▶ Pusti").clicked() {
                self.play_audio();
            }
            if ui.button("⏸ Pauza / Nastavi").clicked() {
                if let Some(ref sink) = self.sink {
                    if sink.is_paused() {
                        sink.play();
                        self.status = "Reprodukcija nastavljena.".to_string();
                    } else {
                        sink.pause();
                        self.status = "Pauzirano.".to_string();
                    }
                }
            }
            if ui.button("⏹ Zaustavi").clicked() {
                if let Some(ref sink) = self.sink {
                    sink.stop();
                    self.is_playing = false;
                    self.status = "Zaustavljeno.".to_string();
                }
            }
        });

        ui.add_space(15.0);

        // Klizač glasnoće
        ui.horizontal(|ui| {
            ui.label("🔊 Glasnoća:");
            if ui.add(egui::Slider::new(&mut self.volume, 0.0..=1.0).text("")).changed() {
                if let Some(ref sink) = self.sink {
                    sink.set_volume(self.volume);
                }
            }
        });

        ui.add_space(15.0);
        ui.label(format!("Status sustava: {}", self.status));
    }

     //SHAKIRA sad mozes praviti pesme na 0 1 2 3
    //Osim da se mucis na 0 1 gde hips lie

    fn play_audio(&mut self) {
        if let (Some(handle), Some(sink)) = (&self.stream_handle, &self.sink) {
            match File::open(&self.file_path) {
                Ok(file) => {
                    let reader = BufReader::new(file);
                    match Decoder::new(reader) {
                        Ok(source) => {
                            sink.stop();
                            let new_sink = match Sink::try_new(handle) {
                                Ok(s) => s,
                                Err(_) => return,
                            };
                            new_sink.set_volume(self.volume);
                            new_sink.append(source);
                            new_sink.play();
                            self.sink = Some(Arc::new(new_sink));
                            self.is_playing = true;
                            self.status = format!("Sviramo: {}", self.file_path);
                        }
                        Err(e) => self.status = format!("Greška dekodiranja MP3: {}", e),
                    }
                }
                Err(e) => self.status = format!("Fajl nije pronađen: {}", e),
            }
        } else {
            self.status = "Audio kartica nije dostupna.".to_string();
        }
    }
}