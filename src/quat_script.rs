use eframe::egui;
use std::collections::HashMap;

pub struct QuatScriptApp {
    pub script_code: String,
    pub console_output: Vec<String>,
    pub variables: HashMap<String, i32>,
}

impl Default for QuatScriptApp {
    fn default() -> Self {
        let mut vars = HashMap::new();
        vars.insert("Q0".to_string(), 0);
        vars.insert("Q1".to_string(), 3);
        Self {
            script_code: "// Primjer Quat-Script skripte\nPRINT Dobrodošli u Quat-Script!\nSET x = 45\nPRINT Vrijednost varijable x u bazi 4:\nCALC base4(x)\nRUN_DIAGNOSTICS\n".to_string(),
            console_output: vec!["Spreman za izvršavanje kvartarnih skripti...".to_string()],
            variables: vars,
        }
    }
}

impl QuatScriptApp {
    pub fn run_script(&mut self) {
        self.console_output.clear();
        self.console_output.push("=== Pokretanje Quat-Script interpretatora ===".to_string());
        
        let lines: Vec<&str> = self.script_code.lines().collect();
        for (idx, line) in lines.iter().enumerate() {
            let line = line.trim();
            if line.is_empty() || line.starts_with("//") {
                continue;
            }

            if line.starts_with("PRINT ") {
                let msg = &line[6..];
                self.console_output.push(format!("[Ispis] {}", msg));
            } else if line.starts_with("SET ") {
                let parts: Vec<&str> = line[4..].split('=').collect();
                if parts.len() == 2 {
                    let var_name = parts[0].trim();
                    let val_str = parts[1].trim();
                    if let Ok(val) = val_str.parse::<i32>() {
                        self.variables.insert(var_name.to_string(), val);
                        self.console_output.push(format!("[Var] Postavljeno {} = {} (dec)", var_name, val));
                    } else {
                        self.console_output.push(format!("[Greška] Linija {}: Nevažeća vrijednost '{}'", idx + 1, val_str));
                    }
                } else {
                    self.console_output.push(format!("[Greška] Linija {}: Sintaksa za SET je SET <var> = <broj>", idx + 1));
                }
            } else if line.starts_with("CALC base4(") && line.ends_with(')') {
                let var_name = line[11..line.len()-1].trim();
                if let Some(&val) = self.variables.get(var_name) {
                    let base4_str = to_base_4(val);
                    self.console_output.push(format!("[Calc] baza4({}) = {} (baza 4)", var_name, base4_str));
                } else if let Ok(val) = var_name.parse::<i32>() {
                    let base4_str = to_base_4(val);
                    self.console_output.push(format!("[Calc] baza4({}) = {} (baza 4)", val, base4_str));
                } else {
                    self.console_output.push(format!("[Greška] Nepoznata varijabla ili broj u CALC na liniji {}: {}", idx + 1, var_name));
                }
            } else if line == "RUN_DIAGNOSTICS" {
                self.console_output.push("[Diag] Svi kvantitativni registri stabilni. Baza 4 radi besprijekorno.".to_string());
            } else {
                self.console_output.push(format!("[Greška] Nepoznata naredba na liniji {}: '{}'", idx + 1, line));
            }
        }
        self.console_output.push("=== Izvršavanje završeno ===".to_string());
    }

    pub fn ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("📜 Quat-Script (Ugrađeni Interpreter)");
        ui.separator();
        ui.label("Piši i izvršavaj skripte za automatizaciju poslova u Kvartarnom OS-u.");
        ui.add_space(8.0);

        ui.horizontal(|ui| {
            if ui.button("▶ Pokreni skriptu").clicked() {
                self.run_script();
            }
            if ui.button("🗑️ Očisti konzolu").clicked() {
                self.console_output.clear();
            }
            if ui.button("📄 Učitaj demo skriptu").clicked() {
                self.script_code = "// Nova Quat-Script demo skripta\nPRINT Pokretanje kvartarnog procesa...\nSET Q_REG = 63\nPRINT Vrijednost u registru:\nCALC base4(Q_REG)\nRUN_DIAGNOSTICS\n".to_string();
            }
        });

        ui.add_space(8.0);

        // Dvostupni prikaz: Lijevo editor, desno izlazna konzola
        ui.columns(2, |columns| {
            columns[0].vertical(|ui| {
                ui.label("Uređivač koda (Editor):");
                ui.add(
                    egui::TextEdit::multiline(&mut self.script_code)
                        .font(egui::TextStyle::Monospace)
                        .desired_rows(14)
                        .desired_width(f32::INFINITY),
                );
            });
            columns[1].vertical(|ui| {
                ui.label("Izlazna konzola (Output):");
                let mut text_output = self.console_output.join("\n");
                ui.add_enabled(
                    false,
                    egui::TextEdit::multiline(&mut text_output)
                        .font(egui::TextStyle::Monospace)
                        .desired_rows(14)
                        .desired_width(f32::INFINITY),
                );
            });
        });

        ui.add_space(10.0);
        ui.separator();
        ui.heading("📚 Podržane Quat-Script naredbe:");
        ui.label("• PRINT <tekst> — Ispisuje poruku u konzolu.");
        ui.label("• SET <naziv> = <broj> — Postavlja varijablu (decimalno).");
        ui.label("• CALC base4(<varijabla/broj>) — Pretvara vrijednost u bazu 4.");
        ui.label("• RUN_DIAGNOSTICS — Pokreće provjeru hardvera u bazi 4.");
    }
}

fn to_base_4(mut n: i32) -> String {
    if n == 0 {
        return "0".to_string();
    }
    let mut result = String::new();
    let is_neg = n < 0;
    if is_neg {
        n = -n;
    }
    while n > 0 {
        let remainder = n % 4;
        result.push_str(&remainder.to_string());
        n /= 4;
    }
    if is_neg {
        result.push('-');
    }
    result.chars().rev().collect()
}