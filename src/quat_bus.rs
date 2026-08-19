use eframe::egui;

#[derive(Clone)]
pub struct BusMessage {
    pub channel: usize, // 0, 1, 2, 3 (Base 4 linije)
    pub sender: String,
    pub target: String,
    pub signal: String,
    pub status: String,
}

pub struct QuatBusApp {
    pub messages: Vec<BusMessage>,
    pub active_channel_filter: Option<usize>,
    pub custom_sender: String,
    pub custom_target: String,
    pub custom_signal: String,
    pub selected_channel: usize,
    pub bus_load_percent: f32,
}

impl Default for QuatBusApp {
    fn default() -> Self {
        Self {
            messages: vec![
                BusMessage { channel: 0, sender: "SYSTEM_KERNEL".to_string(), target: "ALL".to_string(), signal: "INIT_BUS_4_CHANNELS".to_string(), status: "ACK".to_string() },
                BusMessage { channel: 1, sender: "QUAT_AUDIO".to_string(), target: "WM_COMPIZ".to_string(), signal: "SYNC_AUDIO_TICKS".to_string(), status: "OK".to_string() },
                BusMessage { channel: 2, sender: "QUAT_FS".to_string(), target: "QUAT_NET".to_string(), signal: "FLUSH_STORAGE_BUFFER".to_string(), status: "DONE".to_string() },
                BusMessage { channel: 3, sender: "TERMINAL_SHELL".to_string(), target: "QUAT_SCRIPT".to_string(), signal: "EXEC_INTERRUPT_Q3".to_string(), status: "PENDING".to_string() },
            ],
            active_channel_filter: None,
            custom_sender: "TERMINAL".to_string(),
            custom_target: "QUAT_AUDIO".to_string(),
            custom_signal: "PLAY_BEEP_Q0".to_string(),
            selected_channel: 0,
            bus_load_percent: 18.4,
        }
    }
}

impl QuatBusApp {
    pub fn send_ipc_signal(&mut self) {
        if self.custom_signal.trim().is_empty() {
            return;
        }

        self.messages.push(BusMessage {
            channel: self.selected_channel,
            sender: self.custom_sender.trim().to_string(),
            target: self.custom_target.trim().to_string(),
            signal: self.custom_signal.trim().to_string(),
            status: "DELIVERED".to_string(),
        });

        // Simulacija opterećenja sabirnice u bazi 4
        self.bus_load_percent = (self.bus_load_percent + 4.2) % 100.0;
    }

    pub fn ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("🚌 Quat-Bus (Sistemska Sabirnica / IPC)");
        ui.separator();
        ui.label("Monitor međuprocesne komunikacije (IPC) kroz 4 kvartarska kanala (BUS_0 - BUS_3).");
        ui.add_space(8.0);

        // Status kanala sabirnice
        ui.group(|ui| {
            ui.strong("⚡ Status Kvartarnih Magistrala:");
            ui.horizontal(|ui| {
                for ch in 0..4 {
                    let btn_label = format!("Magistrala BUS_{}", ch);
                    let is_active = self.active_channel_filter == Some(ch);
                    if ui.selectable_label(is_active, btn_label).clicked() {
                        if is_active {
                            self.active_channel_filter = None;
                        } else {
                            self.active_channel_filter = Some(ch);
                        }
                    }
                }
                if ui.button("🌐 Prikaži sve").clicked() {
                    self.active_channel_filter = None;
                }
            });
        });

        ui.add_space(8.0);

        // Generator IPC Signala
        ui.group(|ui| {
            ui.strong("📤 Ručno slanje IPC Signala:");
            ui.horizontal(|ui| {
                ui.label("Kanal:");
                egui::ComboBox::from_id_salt("bus_ch_select")
                    .selected_text(format!("BUS_{}", self.selected_channel))
                    .show_ui(ui, |ui| {
                        for c in 0..4 {
                            ui.selectable_value(&mut self.selected_channel, c, format!("BUS_{}", c));
                        }
                    });

                ui.label("Šalje:");
                ui.add(egui::TextEdit::singleline(&mut self.custom_sender).desired_width(80.0));

                ui.label("Prima:");
                ui.add(egui::TextEdit::singleline(&mut self.custom_target).desired_width(80.0));
            });

            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label("Signal:");
                ui.add(egui::TextEdit::singleline(&mut self.custom_signal).desired_width(220.0));

                if ui.button("⚡ Emitiraj IPC Signal").clicked() {
                    self.send_ipc_signal();
                }
            });
        });

        ui.add_space(10.0);

        // Prikaz IPC poruka
        ui.horizontal(|ui| {
            ui.strong("📋 Log IPC Prometa na Sabirnici:");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("🗑️ Očisti log").clicked() {
                    self.messages.clear();
                }
            });
        });
        ui.add_space(4.0);

        egui::ScrollArea::vertical()
            .max_height(200.0)
            .stick_to_bottom(true)
            .show(ui, |ui| {
                if self.messages.is_empty() {
                    ui.label("Sabirnica je mirna... Nema aktivnih IPC signala.");
                }

                for msg in &self.messages {
                    if let Some(f) = self.active_channel_filter {
                        if msg.channel != f {
                            continue;
                        }
                    }

                    ui.group(|ui| {
                        ui.horizontal(|ui| {
                            ui.colored_label(
                                egui::Color32::from_rgb(0, 200, 255),
                                format!("[BUS_{}]", msg.channel),
                            );
                            ui.strong(format!("{} ➔ {}", msg.sender, msg.target));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                let status_col = match msg.status.as_str() {
                                    "DELIVERED" | "OK" | "DONE" | "ACK" => egui::Color32::GREEN,
                                    _ => egui::Color32::YELLOW,
                                };
                                ui.colored_label(status_col, &msg.status);
                            });
                        });
                        ui.label(egui::RichText::new(&msg.signal).font(egui::FontId::monospace(12.0)));
                    });
                    ui.add_space(2.0);
                }
            });

        ui.add_space(10.0);
        ui.separator();
        ui.horizontal(|ui| {
            ui.label(format!("📊 Opterećenje Sabirnice: {:.1}%", self.bus_load_percent));
            ui.add(egui::ProgressBar::new(self.bus_load_percent / 100.0).animate(true));
        });
    }
}