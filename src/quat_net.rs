use eframe::egui;

pub struct QuatNetApp {
    pub url_input: String,
    pub current_page: String,
    pub history: Vec<String>,
    pub history_index: usize,
    pub search_query: String,
}

impl Default for QuatNetApp {
    fn default() -> Self {
        Self {
            url_input: "quat://home".to_string(),
            current_page: "quat://home".to_string(),
            history: vec!["quat://home".to_string()],
            history_index: 0,
            search_query: "".to_string(),
        }
    }
}

impl QuatNetApp {
    pub fn navigate(&mut self, url: &str) {
        let clean_url = url.trim().to_string();
        if clean_url != self.current_page {
            self.history.truncate(self.history_index + 1);
            self.history.push(clean_url.clone());
            self.history_index = self.history.len() - 1;
            self.current_page = clean_url.clone();
            self.url_input = clean_url;
        }
    }

    pub fn ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("🌐 Quat-Net (Kvartarni Web Preglednik)");
        ui.separator();

        // Navigacijska traka
        ui.horizontal(|ui| {
            if ui.button("⬅️").clicked() && self.history_index > 0 {
                self.history_index -= 1;
                self.current_page = self.history[self.history_index].clone();
                self.url_input = self.current_page.clone();
            }
            if ui.button("➡️").clicked() && self.history_index + 1 < self.history.len() {
                self.history_index += 1;
                self.current_page = self.history[self.history_index].clone();
                self.url_input = self.current_page.clone();
            }
            if ui.button("🔄").clicked() {
                // Osvježi stranicu
            }
            if ui.button("🏠 Početna").clicked() {
                self.navigate("quat://home");
            }

            ui.label("URL:");
            let resp = ui.add_sized([280.0, 20.0], egui::TextEdit::singleline(&mut self.url_input));
            if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                let target = self.url_input.clone();
                self.navigate(&target);
            }
            if ui.button("Idi").clicked() {
                let target = self.url_input.clone();
                self.navigate(&target);
            }
        });

        ui.add_space(8.0);
        ui.separator();
        ui.add_space(8.0);

        // Prikaz sadržaja stranice
        egui::ScrollArea::vertical().show(ui, |ui| {
            match self.current_page.as_str() {
                "quat://home" => {
                    ui.heading("🏠 Dobrodošli na Quat-Net!");
                    ui.label("Globalna mreža bazirana na kvartarnim kvaditima (Baza 4). Brzo, stabilno, bez kolačića treće strane!");
                    ui.add_space(10.0);
                    ui.label("Popularne kvartarne stranice:");

                    if ui.link("📰 Quat-News (Najnovije vijesti iz Baze 4)").clicked() {
                        self.navigate("quat://news");
                    }
                    if ui.link("🛒 Quat-Shop (Kupi nove tranzistore i čipove)").clicked() {
                        self.navigate("quat://shop");
                    }
                    if ui.link("📚 Quat-Wiki (Sve o kvartarnoj matematici)").clicked() {
                        self.navigate("quat://wiki");
                    }
                    if ui.link("🔍 Quat-Search (Kvartarna tražilica)").clicked() {
                        self.navigate("quat://search");
                    }
                }
                "quat://news" => {
                    ui.heading("📰 Quat-News — Dnevne Kvartarne Novosti");
                    ui.label("Datum: Kvartalni Ciklus #1042 | Urednik: Glavni Registar");
                    ui.separator();
                    ui.heading("🔴 Veliki proboj: Otkrivena baza 5 u paralelnom svemiru?!");
                    ui.label("Znanstvenici u Quat-Laboratoriju demantiraju glasine: 'Baza 4 je jedina stabilna istina za naše tranzistore!' Cijene silicija u bazi 4 pale za 12% nakon jučerašnjeg clock ticka.");
                    ui.add_space(10.0);
                    ui.heading("🟡 Defrag skandal: Tko je pomaknuo sektore na disku?");
                    ui.label("Korisnici diljem OS-a prijavljuju misteriozno premještanje bitova tijekom noći. Sumnja se na stare viruse iz baze 2.");
                    ui.add_space(15.0);
                    if ui.link("⬅️ Natrag na Početnu").clicked() {
                        self.navigate("quat://home");
                    }
                }
                "quat://shop" => {
                    ui.heading("🛒 Quat-Shop — Kvartarna Trgovina Hardverom");
                    ui.label("Nabavite najbolju opremu za vaš Kvartarni OS!");
                    ui.separator();
                    ui.group(|ui| {
                        ui.heading("⚡ Kvartarni Kvadit Pro v2");
                        ui.label("Cijena: 1333 Q-novčića (baza 4)");
                        ui.label("Opis: Povećava propusnost registra za 300% uz nulto rasipanje topline.");
                        if ui.button("🛒 Kupi odmah").clicked() {
                            self.navigate("quat://shop/success");
                        }
                    });
                    ui.add_space(10.0);
                    if ui.link("⬅️ Natrag na Početnu").clicked() {
                        self.navigate("quat://home");
                    }
                }
                "quat://shop/success" => {
                    ui.heading("🎉 Kupnja uspješna!");
                    ui.label("Vaš Kvartarni Kvadit Pro v2 uspješno je naručen! Čestitamo na investiciji.");
                    ui.add_space(10.0);
                    if ui.link("⬅️ Povratak u Shop").clicked() {
                        self.navigate("quat://shop");
                    }
                }
                "quat://wiki" => {
                    ui.heading("📚 Quat-Wiki — Enciklopedija Baze 4");
                    ui.separator();
                    ui.label("Što je Kvartarni Brojevni Sustav?");
                    ui.label("Kvartarni brojevni sustav koristi bazu 4, a znamenke su 0, 1, 2 i 3. Svaka znamenka se naziva kvadit (qudit) ili kvartarni bit.");
                    ui.label("Zašto baza 4? Zato što savršeno odgovara kvantnim stanjima s 4 stupnja slobode i grije srce svakog pravog kvartarnog inženjera.");
                    ui.add_space(10.0);
                    if ui.link("⬅️ Natrag na Početnu").clicked() {
                        self.navigate("quat://home");
                    }
                }
                "quat://search" => {
                    ui.heading("🔍 Quat-Search");
                    ui.label("Pretražite cijelu kvartarnu mrežu:");
                    ui.horizontal(|ui| {
                        ui.text_edit_singleline(&mut self.search_query);
                        if ui.button("Traži").clicked() {
                            // Simulacija pretrage
                        }
                    });
                    ui.add_space(10.0);
                    if !self.search_query.is_empty() {
                        ui.label(format!("Rezultati pretrage za '{}':", self.search_query));
                        if ui.link("🔗 1. Kvartarni vodič kroz preživljavanje u bazi 4").clicked() {
                            self.navigate("quat://wiki");
                        }
                        if ui.link("🔗 2. Kako popraviti oštećeni registar (Defrag vodič)").clicked() {
                            self.navigate("quat://news");
                        }
                    }
                    ui.add_space(15.0);
                    if ui.link("⬅️ Natrag na Početnu").clicked() {
                        self.navigate("quat://home");
                    }
                }
                _ => {
                    ui.heading("❌ 404 — Stranica nije pronađena");
                    ui.label(format!("Adresa '{}' ne postoji u Kvartarnoj Mreži (Quat-Net).", self.current_page));
                    ui.add_space(10.0);
                    if ui.link("🏠 Vrati se na početnu stranicu").clicked() {
                        self.navigate("quat://home");
                    }
                }
            }
        });
    }
}