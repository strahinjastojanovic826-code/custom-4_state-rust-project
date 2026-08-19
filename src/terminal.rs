use eframe::egui;

pub struct TerminalApp {
    pub input_line: String,
    pub output_lines: Vec<String>,
    pub history: Vec<String>,
}

impl Default for TerminalApp {
    fn default() -> Self {
        Self {
            input_line: String::new(),
            output_lines: vec![
                "Kvartarni OS Terminal [Verzija 1.0.4-Baza4]".to_string(),
                "Upišite 'help' za popis svih dostupnih komandi.".to_string(),
                "".to_string(),
            ],
            history: Vec::new(),
        }
    }
}

impl TerminalApp {
    pub fn ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("💻 Kvartarni OS Terminal");
        ui.separator();

        let header_height = 40.0;
        let footer_height = 40.0;
        let available_height = ui.available_height() - header_height - footer_height;

        egui::ScrollArea::vertical()
            .max_height(available_height.max(100.0))
            .stick_to_bottom(true)
            .show(ui, |ui| {
                for line in &self.output_lines {
                    ui.label(line);
                }
            });

        ui.separator();

        ui.horizontal(|ui| {
            ui.label("quat@os:~$");
            let response = ui.add(
                egui::TextEdit::singleline(&mut self.input_line)
                    .desired_width(f32::INFINITY)
            );

            if response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                let cmd = self.input_line.clone();
                if !cmd.trim().is_empty() {
                    self.output_lines.push(format!("quat@os:~$ {}", cmd));
                    self.execute_command(&cmd);
                    self.history.push(cmd);
                }
                self.input_line.clear();
                response.request_focus();
            }
        });
    }

    fn execute_command(&mut self, cmd: &str) {
        let parts: Vec<&str> = cmd.trim().split_whitespace().collect();
        if parts.is_empty() {
            return;
        }

        match parts[0].to_lowercase().as_str() {
            "help" => {
                self.output_lines.push("Dostupne komande u Kvartarnom OS Terminalu:".to_string());
                self.output_lines.push("  help          - Prikazuje ovu pomoć".to_string());
                self.output_lines.push("  clear         - Briše ekran terminala".to_string());
                self.output_lines.push("  ver           - Prikazuje verziju OS-a".to_string());
                self.output_lines.push("  sys           - Prikazuje informacije o sustavu".to_string());
                self.output_lines.push("  time          - Prikazuje radno stanje".to_string());
                self.output_lines.push("  echo [tekst]  - Ispisuje uneseni tekst".to_string());
                self.output_lines.push("  ls            - Lista virtualne direktorije OS-a".to_string());
                self.output_lines.push("  calc [izraz]  - Brzi izračun".to_string());
                self.output_lines.push("  date          - Prikazuje datum sustava".to_string());
                self.output_lines.push("  history       - Prikazuje povijest komandi".to_string());
                self.output_lines.push("  exit / close  - Zatvara terminal prozor".to_string());
            }
            "clear" => {
                self.output_lines.clear();
            }
            "ver" => {
                self.output_lines.push("Kvartarni OS v1.0.4 [Arhitektura Baza 4]".to_string());
            }
            "sys" => {
                self.output_lines.push("Sustav aktivan. Kvartarni registri: 4 aktivna u memoriji.".to_string());
            }
            "time" => {
                self.output_lines.push("Uptime sustava: stabilan. Takt sinkroniziran.".to_string());
            }
            "echo" => {
                let text = parts[1..].join(" ");
                self.output_lines.push(text);
            }
            "ls" => {
                self.output_lines.push("bin/  sys/  usr/  task_manager/  calculator/  terminal/".to_string());
            }
            "date" => {
                self.output_lines.push("Datum: 2026-07-26 (Kvartarni Kalendar)".to_string());
            }
            "history" => {
                for (i, h) in self.history.iter().enumerate() {
                    self.output_lines.push(format!("  {}  {}", i + 1, h));
                }
            }
            "calc" => {
                if parts.len() > 1 {
                    let expression = parts[1..].join("");
                    if let Ok(val) = expression.parse::<f64>() {
                        self.output_lines.push(format!("Rezultat: {}", val));
                    } else {
                        self.output_lines.push("Greška u izrazu.".to_string());
                    }
                } else {
                    self.output_lines.push("Upotrebite: calc [broj]".to_string());
                }
            }
            "exit" | "close" => {
                self.output_lines.push("Zatvorite prozor klikom na X u gornjem kutu.".to_string());
            }
            other => {
                self.output_lines.push(format!("Nepoznata komanda: '{}'. Upišite 'help' za pomoć.", other));
            }
        }
    }
}