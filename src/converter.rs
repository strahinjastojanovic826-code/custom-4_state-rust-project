use eframe::egui;

pub struct ConverterApp {
    pub quat_input: String,
    pub dec_input: String,
    pub bin_input: String,
    pub hex_input: String,
    pub error_msg: Option<String>,
}

impl Default for ConverterApp {
    fn default() -> Self {
        let mut app = Self {
            quat_input: "1230".to_string(),
            dec_input: "".to_string(),
            bin_input: "".to_string(),
            hex_input: "".to_string(),
            error_msg: None,
        };
        app.update_from_quat("1230");
        app
    }
}

impl ConverterApp {
    pub fn update_from_quat(&mut self, s: &str) {
        self.quat_input = s.to_string();
        match i64::from_str_radix(s.trim(), 4) {
            Ok(val) => {
                self.dec_input = val.to_string();
                self.bin_input = format!("{:b}", val);
                self.hex_input = format!("{:X}", val);
                self.error_msg = None;
            }
            Err(_) => {
                self.error_msg = Some("Neispravne kvartarne znamenke (dozvoljene isključivo: 0, 1, 2, 3)".to_string());
            }
        }
    }

    pub fn update_from_dec(&mut self, s: &str) {
        self.dec_input = s.to_string();
        match s.trim().parse::<i64>() {
            Ok(val) => {
                self.quat_input = to_base(val, 4);
                self.bin_input = format!("{:b}", val);
                self.hex_input = format!("{:X}", val);
                self.error_msg = None;
            }
            Err(_) => {
                self.error_msg = Some("Neispravan decimalni broj".to_string());
            }
        }
    }

    pub fn update_from_bin(&mut self, s: &str) {
        self.bin_input = s.to_string();
        match i64::from_str_radix(s.trim(), 2) {
            Ok(val) => {
                self.quat_input = to_base(val, 4);
                self.dec_input = val.to_string();
                self.hex_input = format!("{:X}", val);
                self.error_msg = None;
            }
            Err(_) => {
                self.error_msg = Some("Neispravan binarni broj (dozvoljene: 0, 1)".to_string());
            }
        }
    }

    pub fn update_from_hex(&mut self, s: &str) {
        self.hex_input = s.to_string();
        match i64::from_str_radix(s.trim(), 16) {
            Ok(val) => {
                self.quat_input = to_base(val, 4);
                self.dec_input = val.to_string();
                self.bin_input = format!("{:b}", val);
                self.error_msg = None;
            }
            Err(_) => {
                self.error_msg = Some("Neispravan heksadekadski broj".to_string());
            }
        }
    }

    pub fn ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("🔄 Kvartarni Konverter Baza");
        ui.separator();
        ui.label("Pretvaraj brojeve u hodu između kvartarnog (baza 4), decimalnog, binarnog i heksadekadskog sustava.");
        ui.add_space(10.0);

        ui.horizontal(|ui| {
            ui.label("Kvartarni (Baza 4):    ");
            let resp = ui.text_edit_singleline(&mut self.quat_input);
            if resp.changed() {
                let val = self.quat_input.clone();
                self.update_from_quat(&val);
            }
        });

        ui.horizontal(|ui| {
            ui.label("Decimalni (Baza 10):");
            let resp = ui.text_edit_singleline(&mut self.dec_input);
            if resp.changed() {
                let val = self.dec_input.clone();
                self.update_from_dec(&val);
            }
        });

        ui.horizontal(|ui| {
            ui.label("Binarni (Baza 2):       ");
            let resp = ui.text_edit_singleline(&mut self.bin_input);
            if resp.changed() {
                let val = self.bin_input.clone();
                self.update_from_bin(&val);
            }
        });

        ui.horizontal(|ui| {
            ui.label("Heksadekadski (16):  ");
            let resp = ui.text_edit_singleline(&mut self.hex_input);
            if resp.changed() {
                let val = self.hex_input.clone();
                self.update_from_hex(&val);
            }
        });

        ui.add_space(10.0);

        if let Some(err) = &self.error_msg {
            ui.colored_label(egui::Color32::LIGHT_RED, err);
        } else {
            ui.colored_label(egui::Color32::from_rgb(0, 220, 120), "✓ Konverzija stabilna u svim bazama.");
        }

        ui.add_space(15.0);
        ui.separator();
        ui.heading("Brzi kvartarni predlošci:");
        ui.horizontal(|ui| {
            if ui.button("0").clicked() { self.update_from_quat("0"); }
            if ui.button("1").clicked() { self.update_from_quat("1"); }
            if ui.button("2").clicked() { self.update_from_quat("2"); }
            if ui.button("3").clicked() { self.update_from_quat("3"); }
            if ui.button("10 (dec 4)").clicked() { self.update_from_quat("10"); }
            if ui.button("33 (dec 15)").clicked() { self.update_from_quat("33"); }
            if ui.button("100 (dec 16)").clicked() { self.update_from_quat("100"); }
            if ui.button("1230 (dec 108)").clicked() { self.update_from_quat("1230"); }
        });
    }
}

fn to_base(mut n: i64, b: i64) -> String {
    if n == 0 {
        return "0".to_string();
    }
    let mut digits = Vec::new();
    let negative = n < 0;
    if negative {
        n = -n;
    }
    while n > 0 {
        digits.push((n % b) as u8);
        n /= b;
    }
    if negative {
        digits.push(b'-');
    }
    digits.reverse();
    digits.iter().map(|&d| if d == b'-' { '-' } else { (b'0' + d) as char }).collect()
}