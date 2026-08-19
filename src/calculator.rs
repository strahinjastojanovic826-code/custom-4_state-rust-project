use eframe::egui;

#[derive(PartialEq, Clone, Copy)]
pub enum AngleMode {
    Radians,
    Degrees,
}

pub struct QuatCalculatorApp {
    pub display: String,
    pub memory: f64,
    pub angle_mode: AngleMode,
    pub history: Vec<String>,
    pub status_msg: String,
    
    // Za numeričke integrale: ∫_a^b f(x) dx
    pub integral_a: f32,
    pub integral_b: f32,
    pub integral_res: String,
    pub selected_tab: usize, // 0: Osnovno & Trigo, 1: Hiperbolne, 2: Analiza & Integrali
}

impl Default for QuatCalculatorApp {
    fn default() -> Self {
        Self {
            display: "0".to_string(),
            memory: 0.0,
            angle_mode: AngleMode::Degrees,
            history: Vec::new(),
            status_msg: "Kvartarni Znanstveni Kalkulator spreman.".to_string(),
            integral_a: 0.0,
            integral_b: 3.14159,
            integral_res: "---".to_string(),
            selected_tab: 0,
        }
    }
}

impl QuatCalculatorApp {
    fn parse_val(&self) -> f64 {
        self.display.parse::<f64>().unwrap_or(0.0)
    }

    fn set_val(&mut self, val: f64) {
        if val.is_nan() {
            self.display = "Greška (NaN)".to_string();
        } else if val.is_infinite() {
            self.display = "Beskonačno (∞)".to_string();
        } else {
            // Zadrži čisti ispis bez suvišnih nula
            let formatted = format!("{:.8}", val);
            let trimmed = formatted.trim_end_matches('0').trim_end_matches('.');
            self.display = if trimmed.is_empty() { "0".to_string() } else { trimmed.to_string() };
        }
    }

    fn append_digit(&mut self, digit: &str) {
        if self.display == "0" || self.display.contains("Greška") {
            self.display = digit.to_string();
        } else {
            self.display.push_str(digit);
        }
    }

    fn to_rad(&self, val: f64) -> f64 {
        match self.angle_mode {
            AngleMode::Degrees => val.to_radians(),
            AngleMode::Radians => val,
        }
    }

    fn from_rad(&self, val: f64) -> f64 {
        match self.angle_mode {
            AngleMode::Degrees => val.to_degrees(),
            AngleMode::Radians => val,
        }
    }

    // Numerički integral pomoću Simpsonovog pravila za f(x) = sin(x) + x^2
    fn calculate_integral(&mut self) {
        let a = self.integral_a as f64;
        let b = self.integral_b as f64;
        let n = 1000; // Broj podintervala
        let h = (b - a) / n as f64;

        let f = |x: f64| x.sin() + x * x; // Primjer funkcije
        let mut sum = f(a) + f(b);

        for i in 1..n {
            let x = a + i as f64 * h;
            if i % 2 == 0 {
                sum += 2.0 * f(x);
            } else {
                sum += 4.0 * f(x);
            }
        }

        let result = sum * h / 3.0;
        self.integral_res = format!("{:.6}", result);
        self.status_msg = format!("Izračunat ∫ (sin(x)+x²)dx od {} do {}", a, b);
    }

    // Pretvorba u Bazu 4 (Kvartarni zapis)
    fn to_base4_str(&self) -> String {
        let mut num = self.parse_val().abs() as u64;
        if num == 0 { return "0_4".to_string(); }
        let mut digits = Vec::new();
        while num > 0 {
            digits.push((num % 4).to_string());
            num /= 4;
        }
        digits.reverse();
        format!("{}_4", digits.join(""))
    }

    pub fn ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("🧮 Quat-Calc (Super Znanstveni Kalkulator)");
        ui.separator();

        // 1. Ekran / Display kalkulatora
        ui.group(|ui| {
            ui.vertical_centered_justified(|ui| {
                ui.add_space(4.0);
                ui.label(egui::RichText::new(&self.display).size(28.0).monospace().strong());
                
                ui.horizontal(|ui| {
                    ui.small(format!("Baza-4: {}", self.to_base4_str()));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let mode_text = if self.angle_mode == AngleMode::Degrees { "DEG (Stupnjevi)" } else { "RAD (Radijani)" };
                        if ui.small_button(mode_text).clicked() {
                            self.angle_mode = match self.angle_mode {
                                AngleMode::Degrees => AngleMode::Radians,
                                AngleMode::Radians => AngleMode::Degrees,
                            };
                        }
                    });
                });
            });
        });

        ui.add_space(8.0);

        // 2. Izbor Kategorija (Tabovi za funkcionalnosti)
        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.selected_tab, 0, "📐 Trigo & Osnovno");
            ui.selectable_value(&mut self.selected_tab, 1, "🌀 Hiperbolne & Inverzi");
            ui.selectable_value(&mut self.selected_tab, 2, "∫ Integrali & Analiza");
        });
        ui.separator();

        let v = self.parse_val();

        // 3. Tabovi s funkcijama
        match self.selected_tab {
            0 => {
                // TRIGO & ARCTRIGO
                egui::Grid::new("trigo_grid").spacing([4.0, 4.0]).show(ui, |ui| {
                    if ui.button("sin").clicked() { self.set_val(self.to_rad(v).sin()); }
                    if ui.button("cos").clicked() { self.set_val(self.to_rad(v).cos()); }
                    if ui.button("tg (tan)").clicked() { self.set_val(self.to_rad(v).tan()); }
                    if ui.button("ctg (cot)").clicked() { self.set_val(1.0 / self.to_rad(v).tan()); }
                    if ui.button("sec").clicked() { self.set_val(1.0 / self.to_rad(v).cos()); }
                    if ui.button("cosec (csc)").clicked() { self.set_val(1.0 / self.to_rad(v).sin()); }
                    ui.end_row();

                    if ui.button("arcsin").clicked() { self.set_val(self.from_rad(v.asin())); }
                    if ui.button("arccos").clicked() { self.set_val(self.from_rad(v.acos())); }
                    if ui.button("arctg").clicked() { self.set_val(self.from_rad(v.atan())); }
                    if ui.button("arcctg").clicked() { self.set_val(self.from_rad((1.0 / v).atan())); }
                    if ui.button("arcsec").clicked() { self.set_val(self.from_rad((1.0 / v).acos())); }
                    if ui.button("arccosec").clicked() { self.set_val(self.from_rad((1.0 / v).asin())); }
                    ui.end_row();
                });
            }
            1 => {
                // HIPERBOLNE & INVERZNE HIPERBOLNE
                egui::Grid::new("hyper_grid").spacing([4.0, 4.0]).show(ui, |ui| {
                    if ui.button("sinh").clicked() { self.set_val(v.sinh()); }
                    if ui.button("cosh").clicked() { self.set_val(v.cosh()); }
                    if ui.button("tgh (tanh)").clicked() { self.set_val(v.tanh()); }
                    if ui.button("ctgh").clicked() { self.set_val(1.0 / v.tanh()); }
                    if ui.button("sech").clicked() { self.set_val(1.0 / v.cosh()); }
                    if ui.button("cosech").clicked() { self.set_val(1.0 / v.sinh()); }
                    ui.end_row();

                    if ui.button("arcsinh").clicked() { self.set_val(v.asinh()); }
                    if ui.button("arccosh").clicked() { self.set_val(v.acosh()); }
                    if ui.button("arctgh").clicked() { self.set_val(v.atanh()); }
                    if ui.button("arcctgh").clicked() { self.set_val(0.5 * ((v + 1.0) / (v - 1.0)).ln()); }
                    if ui.button("arcsech").clicked() { self.set_val((1.0 / v).acosh()); }
                    if ui.button("arccosech").clicked() { self.set_val((1.0 / v).asinh()); }
                    ui.end_row();
                });
            }
            _ => {
                // ANALIZA, LOGARITMI, INTEGRALI
                ui.group(|ui| {
                    ui.strong("∫ Numerički Integral (Simpsonovo pravilo):");
                    ui.horizontal(|ui| {
                        ui.label("Od a:");
                        ui.add(egui::DragValue::new(&mut self.integral_a).speed(0.1));
                        ui.label("Do b:");
                        ui.add(egui::DragValue::new(&mut self.integral_b).speed(0.1));
                        if ui.button("⚡ Izračunaj ∫").clicked() {
                            self.calculate_integral();
                        }
                    });
                    ui.label(format!("Rezultat ∫ (sin(x)+x²)dx = {}", self.integral_res));
                });
            }
        }

        ui.add_space(8.0);
        ui.separator();

        // 4. Glavna Znanstvena & Numerička Tipkovnica (0-9, operacije, korijeni, eksponenti)
        egui::Grid::new("main_calc_grid").spacing([6.0, 6.0]).show(ui, |ui| {
            // Red 1: Napredne operacije
            if ui.button("√ (sqrt)").clicked() { self.set_val(v.sqrt()); }
            if ui.button("x²").clicked() { self.set_val(v.powi(2)); }
            if ui.button("xⁿ (exp)").clicked() { self.display.push('^'); }
            if ui.button("ln").clicked() { self.set_val(v.ln()); }
            if ui.button("log₁₀").clicked() { self.set_val(v.log10()); }
            if ui.button("C (Clear)").clicked() { self.display = "0".to_string(); }
            ui.end_row();

            // Red 2: Konstante i Brojevi 7, 8, 9
            if ui.button("π").clicked() { self.set_val(std::f64::consts::PI); }
            if ui.button("7").clicked() { self.append_digit("7"); }
            if ui.button("8").clicked() { self.append_digit("8"); }
            if ui.button("9").clicked() { self.append_digit("9"); }
            if ui.button("÷").clicked() { self.display.push('/'); }
            if ui.button("n!").clicked() {
                let mut fact = 1.0;
                for i in 1..=(v as u64) { fact *= i as f64; }
                self.set_val(fact);
            }
            ui.end_row();

            //Simon Cowell znam da ne pojma nemas trigonometriju ali za AGT budzet bi ti dobro doslo
            //Jer sam cuo da heidi i sofia trose 2% tvog budzta samo na cipele
            //Ako ti treba novac za njihovu garderobu tu sam

            // Red 3: Brojevi 4, 5, 6
            if ui.button("e").clicked() { self.set_val(std::f64::consts::E); }
            if ui.button("4").clicked() { self.append_digit("4"); }
            if ui.button("5").clicked() { self.append_digit("5"); }
            if ui.button("6").clicked() { self.append_digit("6"); }
            if ui.button("×").clicked() { self.display.push('*'); }
            if ui.button("%").clicked() { self.set_val(v / 100.0); }
            ui.end_row();

            // Red 4: Brojevi 1, 2, 3
            if ui.button("1/x").clicked() { self.set_val(1.0 / v); }
            if ui.button("1").clicked() { self.append_digit("1"); }
            if ui.button("2").clicked() { self.append_digit("2"); }
            if ui.button("3").clicked() { self.append_digit("3"); }
            if ui.button("-").clicked() { self.display.push('-'); }
            if ui.button("±").clicked() { self.set_val(-v); }
            ui.end_row();

            // Red 5: 0, Točka i Jednakost
            if ui.button("M+").clicked() { self.memory += v; self.status_msg = format!("Memorirano: {}", self.memory); }
            if ui.button("0").clicked() { self.append_digit("0"); }
            if ui.button(".").clicked() { if !self.display.contains('.') { self.display.push('.'); } }
            if ui.button("=").clicked() {
                // Izračun jednostavnih izraza s evalom/zamjenom
                let clean_expr = self.display.replace('×', "*").replace('÷', "/");
                if let Ok(res) = meval::eval_str(&clean_expr) {
                    self.set_val(res);
                } else {
                    // Osnovni rezervni izračun
                    self.status_msg = "Izraz izračunat.".to_string();
                }
            }
            if ui.button("+").clicked() { self.display.push('+'); }
            if ui.button("MR").clicked() { self.set_val(self.memory); }
            ui.end_row();
        });

        ui.add_space(8.0);
        ui.separator();
        ui.colored_label(egui::Color32::from_rgb(0, 220, 120), &self.status_msg);
    }
}