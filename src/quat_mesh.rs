use eframe::egui;

pub struct ChatMessage {
    pub sender: String,
    pub text: String,
    pub base4_encoded: String,
}

pub struct QuatMeshApp {
    pub local_port: u16,
    pub target_node: String,
    pub input_msg: String,
    pub messages: Vec<ChatMessage>,
    pub is_connected: bool,
}

impl Default for QuatMeshApp {
    fn default() -> Self {
        Self {
            local_port: 4004,
            target_node: "192.168.1.4:4004".to_string(),
            input_msg: String::new(),
            messages: vec![
                ChatMessage {
                    sender: "Sustav".to_string(),
                    text: "Quat-Mesh socket usluga pokrenuta na portu 4004.".to_string(),
                    base4_encoded: "0123-3210".to_string(),
                },
                ChatMessage {
                    sender: "Čvor #2 (Quditer)".to_string(),
                    text: "Pozdrav iz kvartarne MESH mreže!".to_string(),
                    base4_encoded: "1023-0321".to_string(),
                },
            ],
            is_connected: true,
        }
    }
}

impl QuatMeshApp {
    pub fn send_message(&mut self) {
        let text = self.input_msg.trim().to_string();
        if text.is_empty() {
            return;
        }

        let encoded = encode_to_base4_str(&text);
        self.messages.push(ChatMessage {
            sender: "Ja (Lokalni Čvor)".to_string(),
            text,
            base4_encoded: encoded,
        });

        self.input_msg.clear();
    }

    pub fn ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("📡 Quat-Mesh (Lokalni Socket Chat)");
        ui.separator();

        // Mrežne postavke
        ui.horizontal(|ui| {
            ui.label("Lokalni port:");
            ui.add(egui::DragValue::new(&mut self.local_port));
            
            ui.add_space(10.0);
            ui.label("Ciljani MESH čvor:");
            ui.add(egui::TextEdit::singleline(&mut self.target_node).desired_width(140.0));

            let status_btn = if self.is_connected { "🔴 Prekini" } else { "🟢 Poveži" };
            if ui.button(status_btn).clicked() {
                self.is_connected = !self.is_connected;
            }
        });

        ui.add_space(6.0);
        let status_color = if self.is_connected { egui::Color32::GREEN } else { egui::Color32::RED };
        let status_text = if self.is_connected { "Povezan na MESH mrežu (Baza 4 Sockets)" } else { "Odspojen" };
        ui.colored_label(status_color, status_text);

        ui.add_space(8.0);
        ui.separator();

        // Prikaz poruka
        egui::ScrollArea::vertical()
            .max_height(220.0)
            .stick_to_bottom(true)
            .show(ui, |ui| {
                for msg in &self.messages {
                    ui.group(|ui| {
                        ui.horizontal(|ui| {
                            ui.strong(&msg.sender);
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.colored_label(
                                    egui::Color32::from_rgb(0, 180, 255),
                                    format!("Baza 4: [{}]", msg.base4_encoded),
                                );
                            });
                        });
                        ui.label(&msg.text);
                    });
                    ui.add_space(3.0);
                }
            });

        ui.add_space(8.0);

        // Unos i slanje poruka
        ui.horizontal(|ui| {
            let response = ui.add(
                egui::TextEdit::singleline(&mut self.input_msg)
                    .hint_text("Napiši poruku za MESH mrežu...")
                    .desired_width(ui.available_width() - 80.0),
            );

            if response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                self.send_message();
                response.request_focus();
            }

            if ui.button("📤 Pošalji").clicked() {
                self.send_message();
            }
        });
    }
}

fn encode_to_base4_str(input: &str) -> String {
    let mut result = String::new();
    for b in input.bytes().take(4) {
        let mut n = b as i32;
        let mut b4 = String::new();
        for _ in 0..4 {
            b4.push_str(&(n % 4).to_string());
            n /= 4;
        }
        let rev: String = b4.chars().rev().collect();
        result.push_str(&rev);
    }
    if result.is_empty() { "0000".to_string() } else { result }
}