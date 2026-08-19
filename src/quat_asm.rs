use eframe::egui;
use crate::quat_engine::{Quat, QuatEngine};

pub struct QuatAsmApp {
    pub source_code: String,
    pub output_log: String,
}

impl Default for QuatAsmApp {
    fn default() -> Self {
        Self {
            source_code: "SET R0, 2\nSET R1, 3\nADD R0, R1\nMOV R2, R0".to_string(),
            output_log: "Asembler i interpreter spremni za baza-4 kod.".to_string(),
        }
    }
}

impl QuatAsmApp {
    pub fn ui(&mut self, ui: &mut egui::Ui, engine: &mut QuatEngine) {
        ui.heading("📜 Kvartarni Asembler & Interpreter");
        ui.separator();
        ui.label("Upiši asemblerski kod u bazi 4 (Dostupno: SET, MOV, ADD, NOP):");

        ui.add(
            egui::TextEdit::multiline(&mut self.source_code)
                .font(egui::TextStyle::Monospace)
                .desired_rows(6)
                .lock_focus(true)
                .desired_width(f32::INFINITY),
        );

        ui.add_space(8.0);
        if ui.button("⚡ Kompiliraj i Izvrši na Bazi-4 CPU-u").clicked() {
            self.run_interpreter(engine);
        }

        ui.add_space(8.0);
        ui.label("Izlazni zapis i log izvršavanja:");
        ui.add(
            egui::TextEdit::multiline(&mut self.output_log)
                .font(egui::TextStyle::Monospace)
                .desired_rows(5)
                .desired_width(f32::INFINITY),
        );
    }

    fn run_interpreter(&mut self, engine: &mut QuatEngine) {
        let mut log = String::new();
        log.push_str("--- Početak interpretacije u bazi 4 ---\n");

        for (line_num, line) in self.source_code.lines().enumerate() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }

            let parts: Vec<&str> = line
                .split(|c: char| c == ',' || c.is_whitespace())
                .filter(|s| !s.is_empty())
                .collect();

            if parts.is_empty() {
                continue;
            }

            let mnemonic = parts[0].to_uppercase();
            match mnemonic.as_str() {
                "SET" => {
                    if parts.len() >= 3 {
                        let reg_idx = parse_reg(parts[1]);
                        let val = parse_quat(parts[2]);
                        if let (Some(r), Some(q)) = (reg_idx, val) {
                            engine.registers[r] = q;
                            log.push_str(&format!("Linija {}: SET R{} na {:?}\n", line_num + 1, r, q));
                        } else {
                            log.push_str(&format!("Linija {}: Neispravni argumenti za SET\n", line_num + 1));
                        }
                    }
                }
                "MOV" => {
                    if parts.len() >= 3 {
                        let dest = parse_reg(parts[1]);
                        let src = parse_reg(parts[2]);
                        if let (Some(d), Some(s)) = (dest, src) {
                            engine.registers[d] = engine.registers[s];
                            log.push_str(&format!(
                                "Linija {}: MOV R{} <- R{} (vrijednost: {:?})\n",
                                line_num + 1,
                                d,
                                s,
                                engine.registers[d]
                            ));
                        }
                    }
                }
                "ADD" => {
                    if parts.len() >= 3 {
                        let dest = parse_reg(parts[1]);
                        let src = parse_reg(parts[2]);
                        if let (Some(d), Some(s)) = (dest, src) {
                            let v1 = engine.registers[d].to_u8();
                            let v2 = engine.registers[s].to_u8();
                            let sum = (v1 + v2) % 4;
                            engine.registers[d] = Quat::from_u8(sum);
                            log.push_str(&format!(
                                "Linija {}: ADD R{} += R{} -> rezultat: {:?}\n",
                                line_num + 1,
                                d,
                                s,
                                engine.registers[d]
                            ));
                        }
                    }
                }
                "NOP" => {
                    log.push_str(&format!("Linija {}: NOP (prazan ciklus)\n", line_num + 1));
                }
                _ => {
                    log.push_str(&format!("Linija {}: Nepoznata instrukcija '{}'\n", line_num + 1, mnemonic));
                }
            }
        }
        engine.cycle_count += 1;
        log.push_str("--- Izvršavanje završeno uspješno! ---\n");
        self.output_log = log;
    }
}

fn parse_reg(s: &str) -> Option<usize> {
    let s = s.to_uppercase();
    if s.starts_with('R') {
        s[1..].parse::<usize>().ok().filter(|&x| x < 4)
    } else {
        None
    }
}

fn parse_quat(s: &str) -> Option<Quat> {
    match s.trim() {
        "0" | "Q0" => Some(Quat::Q0),
        "1" | "Q1" => Some(Quat::Q1),
        "2" | "Q2" => Some(Quat::Q2),
        "3" | "Q3" => Some(Quat::Q3),
        _ => None,
    }
}