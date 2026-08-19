use eframe::egui;

#[derive(Clone)]
pub struct WebTab {
    pub title: String,
    pub url: String,
    pub content_body: String,
    pub is_loading: bool,
    pub base4_checksum: String,
}

pub struct QuatBrowserApp {
    pub tabs: Vec<WebTab>,
    pub active_tab_index: usize,
    pub address_bar_input: String,
    pub bookmarks: Vec<(String, String)>, // (Naziv, URL)
    pub history: Vec<String>,
    pub base4_mode_only: bool,
    pub status_text: String,
}

impl Default for QuatBrowserApp {
    fn default() -> Self {
        let initial_url = "quat://welcome.b4".to_string();
        let initial_tab = WebTab {
            title: "Početna - QuatWeb".to_string(),
            url: initial_url.clone(),
            content_body: "# Dobrodošli na Kvartarni Web (Base-4 Web Browser)!\n\nOvo je hipertekstni preglednik prilagođen kvartarnom OS-u.\nStranice se dohvaćaju i verificiraju preko Baza-4 kontrolnih zbrojeva.\n\n### Istaknuti Linkovi:\n- quat://docs.b4 (Dokumentacija OS-a)\n- quat://mesh-portal.b4 (Lokalni MESH čvor)\n- quat://search.b4 (Quat tražilica)".to_string(),
            is_loading: false,
            base4_checksum: "0321-1230-2211".to_string(),
        };

        Self {
            tabs: vec![initial_tab],
            active_tab_index: 0,
            address_bar_input: initial_url.clone(),
            bookmarks: vec![
                ("Početna".to_string(), "quat://welcome.b4".to_string()),
                ("Dokumentacija".to_string(), "quat://docs.b4".to_string()),
                ("Quat Tražilica".to_string(), "quat://search.b4".to_string()),
            ],
            history: vec![initial_url],
            base4_mode_only: false,
            status_text: "Quat-Browser spreman. Sigurna Baza-4 veza uspostavljena.".to_string(),
        }
    }
}

impl QuatBrowserApp {
    pub fn navigate_to(&mut self, target_url: String) {
        if target_url.trim().is_empty() {
            return;
        }

        let url = target_url.trim().to_string();
        self.address_bar_input = url.clone();

        if let Some(tab) = self.tabs.get_mut(self.active_tab_index) {
            tab.url = url.clone();
            tab.is_loading = true;
            tab.title = format!("Učitavanje: {}...", url);

            // Generiranje sadržaja ovisno o URL-u (Simulacija Quat-Web servera)
            let (title, content, checksum) = match url.as_str() {
                "quat://welcome.b4" => (
                    "Početna - QuatWeb",
                    "# Dobrodošli na Kvartarni Web!\n\nSustav je spojen na 4 osnovne magistrale mrežnog prometa.",
                    "0000-1111-2222",
                ),
                "quat://docs.b4" => (
                    "Sistemska Dokumentacija",
                    "# QuatOS Specifikacija V2.0\n\n- **Arhitektura:** 4-bitni quditi (0, 1, 2, 3)\n- **IPC:** Quat-Bus Sabirnica\n- **GUI:** Egui + Compiz 3D Tiling",
                    "0123-3210-0123",
                ),
                "quat://search.b4" => (
                    "Quat Tražilica",
                    "# 🔍 Quat-Search (Baza 4 Indeks)\n\nPretražite lokalnu MESH mrežu i decentralizirane kvartarne poslužitelje.",
                    "3322-1100-0012",
                ),
                _ => (
                    "404 - Stranica Nije Pronađena",
                    "# ⚠️ Kvartarna Greška 404\n\nTraženi URL ne postoji u Baza-4 DNS indeksu.",
                    "3333-3333-3333",
                ),
            };

            tab.title = title.to_string();
            tab.content_body = content.to_string();
            tab.base4_checksum = checksum.to_string();
            tab.is_loading = false;
        }

        if !self.history.contains(&url) {
            self.history.push(url);
        }
        self.status_text = format!("Učitano: {}", self.address_bar_input);
    }

    pub fn ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("🌐 Quat-Web Browser (Kvartarni Web Preglednik)");
        ui.separator();

        // 1. Traka s Tabovima (Tabs)
        ui.horizontal(|ui| {
            let mut close_idx = None;

            for (idx, tab) in self.tabs.iter().enumerate() {
                let is_active = self.active_tab_index == idx;
                let btn_text = format!("🌐 {} ", tab.title);

                if ui.selectable_label(is_active, btn_text).clicked() {
                    self.active_tab_index = idx;
                    self.address_bar_input = tab.url.clone();
                }

                if self.tabs.len() > 1 && ui.small_button("✖").clicked() {
                    close_idx = Some(idx);
                }
                ui.add_space(4.0);
            }

            if let Some(i) = close_idx {
                self.tabs.remove(i);
                if self.active_tab_index >= self.tabs.len() {
                    self.active_tab_index = self.tabs.len().saturating_sub(1);
                }
            }

            if ui.button("➕ Novi Tab").clicked() {
                let new_tab = WebTab {
                    title: "Novi Tab".to_string(),
                    url: "quat://welcome.b4".to_string(),
                    content_body: "# Novi Kvartarni Tab\nUnesite adresu u traku na vrhu.".to_string(),
                    is_loading: false,
                    base4_checksum: "0000-0000-0000".to_string(),
                };
                self.tabs.push(new_tab);
                self.active_tab_index = self.tabs.len() - 1;
            }
        });

        ui.add_space(4.0);

        // 2. Adresna traka i Kontrole
        ui.horizontal(|ui| {
            if ui.button("⬅️").clicked() {
                // Nazad
            }
            if ui.button("🔄").clicked() {
                let current_url = self.address_bar_input.clone();
                self.navigate_to(current_url);
            }

            let response = ui.add(
                egui::TextEdit::singleline(&mut self.address_bar_input)
                    .hint_text("Unesite quat:// adresu...")
                    .desired_width(ui.available_width() - 140.0),
            );

            if response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                let url = self.address_bar_input.clone();
                self.navigate_to(url);
            }

            if ui.button("🚀 Idi").clicked() {
                let url = self.address_bar_input.clone();
                self.navigate_to(url);
            }
        });

        // 3. Traka s Oznakama (Bookmarks Bar)
        ui.horizontal(|ui| {
            ui.small("⭐ Oznake:");
            for (name, url) in self.bookmarks.clone() {
                if ui.small_button(&name).clicked() {
                    self.navigate_to(url);
                }
            }
        });

        ui.separator();

        // 4. Glavni Sadržaj Stranice (Render)
        if let Some(tab) = self.tabs.get(self.active_tab_index) {
            ui.group(|ui| {
                ui.horizontal(|ui| {
                    ui.colored_label(egui::Color32::GREEN, "🔒 Sigurna Baza-4 Enkripcija");
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.colored_label(
                            egui::Color32::from_rgb(0, 180, 255),
                            format!("Kontrolni Zbroj: [{}]", tab.base4_checksum),
                        );
                    });
                });
                ui.separator();

                egui::ScrollArea::vertical()
                    .max_height(260.0)
                    .show(ui, |ui| {
                        ui.label(&tab.content_body);
                    });
            });
        }

        ui.add_space(6.0);
        ui.separator();
        ui.colored_label(egui::Color32::GRAY, &self.status_text);
    }
}