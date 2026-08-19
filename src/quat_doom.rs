use eframe::egui;

pub struct QuatDoomApp {
    pub player_x: f32,
    pub player_y: f32,
    pub player_angle: f32,
    pub player_z: f32, // Za skok
    pub is_jumping: bool,
    pub jump_velocity: f32,
    
    pub health: i32,
    pub ammo: i32,
    pub score: i32,
    pub shooting_flash: bool,
    pub map: Vec<Vec<i32>>,
    pub status_text: String,
}

impl Default for QuatDoomApp {
    fn default() -> Self {
        let map = vec![
            vec![1, 1, 1, 1, 1, 1, 1, 1],
            vec![1, 0, 0, 0, 0, 0, 0, 1],
            vec![1, 0, 1, 1, 0, 2, 0, 1],
            vec![1, 0, 0, 0, 0, 0, 0, 1],
            vec![1, 0, 2, 0, 1, 1, 0, 1],
            vec![1, 0, 0, 0, 0, 0, 0, 1],
            vec![1, 1, 1, 1, 1, 1, 1, 1],
        ];

        Self {
            player_x: 3.5,
            player_y: 3.5,
            player_angle: 0.0,
            player_z: 0.0,
            is_jumping: false,
            jump_velocity: 0.0,
            health: 100,
            ammo: 44,
            score: 0,
            shooting_flash: false,
            map,
            status_text: "Quat-DOOM 3D pokrenut. Koristi W,A,S,D za kretanje, Space za skok, Miš za rotaciju i pucanje!".to_string(),
        }
    }
}

impl QuatDoomApp {
    pub fn update(&mut self, ui: &mut egui::Ui) {
        ui.heading("💀 Quat-DOOM (Retro 3D Raycaster u Bazi 4)");
        ui.separator();

        let mut move_forward = 0.0;
        let mut move_strafe = 0.0;
        let mut rotate_delta = 0.0;
        let _do_shoot = false;

        // 1. Kontrola tipkovnicom (W, A, S, D, Strelice, Space)
        ui.input(|i| {
            if i.key_down(egui::Key::W) || i.key_down(egui::Key::ArrowUp) {
                move_forward += 1.0;
            }
            if i.key_down(egui::Key::S) || i.key_down(egui::Key::ArrowDown) {
                move_forward -= 1.0;
            }
            if i.key_down(egui::Key::A) {
                move_strafe -= 1.0;
            }
            if i.key_down(egui::Key::D) {
                move_strafe += 1.0;
            }
            if i.key_down(egui::Key::ArrowLeft) {
                rotate_delta -= 0.04;
            }
            if i.key_down(egui::Key::ArrowRight) {
                rotate_delta += 0.04;
            }
            if i.key_pressed(egui::Key::Space) && !self.is_jumping {
                self.is_jumping = true;
                self.jump_velocity = 0.15;
            }
        });

        // Obrada skoka (gravitacija)
        if self.is_jumping {
            self.player_z += self.jump_velocity;
            self.jump_velocity -= 0.02;
            if self.player_z <= 0.0 {
                self.player_z = 0.0;
                self.is_jumping = false;
            }
        }

        // Ažuriranje kuta rotacije tipkovnicom ako treba
        self.player_angle += rotate_delta;

        // 2. Crtanje 3D svijeta (Raycasting Engine)
        let screen_size = egui::vec2(520.0, 320.0);
        let (response, painter) = ui.allocate_painter(screen_size, egui::Sense::click_and_drag());
        let rect = response.rect;

        // Rotacija i pucanje mišem
        self.shooting_flash = false;
        if response.dragged() {
            let drag_delta = response.drag_delta();
            self.player_angle += drag_delta.x * 0.008;
        }
        if response.clicked() {
            if self.ammo > 0 {
                self.ammo -= 1;
                self.shooting_flash = true;
                self.score += 10;
                self.status_text = "PUM! Kvartarni metak ispaljen!".to_string();
            } else {
                self.status_text = "Nema municije! Pokupi Q-Paket!".to_string();
            }
        }

        // Pozadina (Nebo i Pod)
        painter.rect_filled(
            egui::Rect::from_min_max(rect.min, egui::pos2(rect.max.x, rect.min.y + rect.height() / 2.0)),
            0.0,
            egui::Color32::from_rgb(15, 10, 25), // Tamno nebo
        );
        painter.rect_filled(
            egui::Rect::from_min_max(egui::pos2(rect.min.x, rect.min.y + rect.height() / 2.0), rect.max),
            0.0,
            egui::Color32::from_rgb(40, 40, 45), // Industrijski pod
        );

        // Kretanje naprijed/nazad i strafe s obzirom na kut kamere
        let move_speed = 0.04;
        let cos_a = self.player_angle.cos();
        let sin_a = self.player_angle.sin();

        let nx = self.player_x + (move_forward * cos_a - move_strafe * sin_a) * move_speed;
        let ny = self.player_y + (move_forward * sin_a + move_strafe * cos_a) * move_speed;

        // Kolizija sa zidovima mape
        let map_x = nx as usize;
        let map_y = ny as usize;
        if map_y < self.map.len() && map_x < self.map[0].len() && self.map[map_y][map_x] == 0 {
            self.player_x = nx;
            self.player_y = ny;
        }

        // Raycasting petlja po vertikalnim stupcima ekrana
        let num_rays = 60;
        let fov = std::f32::consts::FRAC_PI_3;
        let strip_width = rect.width() / num_rays as f32;

        for i in 0..num_rays {
            let camera_x = 2.0 * i as f32 / num_rays as f32 - 1.0;
            let ray_angle = self.player_angle + camera_x * (fov / 2.0);

            let mut distance = 0.0;
            let mut hit_wall = false;
            let mut wall_type = 1;

            let eye_x = ray_angle.cos();
            let eye_y = ray_angle.sin();

            while !hit_wall && distance < 16.0 {
                distance += 0.08;
                let test_x = (self.player_x + eye_x * distance) as usize;
                let test_y = (self.player_y + eye_y * distance) as usize;

                if test_y >= self.map.len() || test_x >= self.map[0].len() {
                    hit_wall = true;
                    distance = 16.0;
                } else if self.map[test_y][test_x] > 0 {
                    hit_wall = true;
                    wall_type = self.map[test_y][test_x];
                }
            }

            // Korekcija ribljeg oka (fish-eye correction)
            let corrected_dist = distance * (ray_angle - self.player_angle).cos();
            let height_factor = (rect.height() / (corrected_dist + 0.0001)) * (1.0 + self.player_z * 0.5);
            
            let wall_top = (rect.height() / 2.0) - (height_factor / 2.0) + (self.player_z * 40.0);
            let wall_bottom = (rect.height() / 2.0) + (height_factor / 2.0) + (self.player_z * 40.0);

            let base_color = match wall_type {
                1 => egui::Color32::from_rgb(0, 180, 200), // Kvartarni plavi zid
                _ => egui::Color32::from_rgb(200, 80, 50),  // Crveni stup
            };

            // Sjenčanje prema udaljenosti
            let shade = (1.0 - (corrected_dist / 16.0)).clamp(0.1, 1.0);
            let final_color = egui::Color32::from_rgb(
                (base_color.r() as f32 * shade) as u8,
                (base_color.g() as f32 * shade) as u8,
                (base_color.b() as f32 * shade) as u8,
            );

            let strip_rect = egui::Rect::from_min_max(
                egui::pos2(rect.min.x + i as f32 * strip_width, wall_top.clamp(rect.min.y, rect.max.y)),
                egui::pos2(rect.min.x + (i + 1) as f32 * strip_width, wall_bottom.clamp(rect.min.y, rect.max.y)),
            );
            painter.rect_filled(strip_rect, 0.0, final_color);
        }

        // Crtanje oružja u donjem dijelu ekrana (HUD / Pištolj)
        let gun_center = egui::pos2(rect.center().x, rect.max.y - 40.0);
        let gun_color = if self.shooting_flash { egui::Color32::YELLOW } else { egui::Color32::from_rgb(80, 90, 100) };
        painter.circle_filled(gun_center, 18.0, gun_color);
        painter.rect_filled(
            egui::Rect::from_min_size(egui::pos2(gun_center.x - 6.0, gun_center.y), egui::vec2(12.0, 45.0)),
            2.0,
            gun_color,
        );

        ui.add_space(8.0);
        ui.separator();

        // Donja status traka (Health, Ammo, Score)
        ui.horizontal(|ui| {
            ui.colored_label(egui::Color32::RED, format!("❤️ Zdravlje: {}%", self.health));
            ui.add_space(15.0);
            ui.colored_label(egui::Color32::YELLOW, format!("🔋 Municija: {}", self.ammo));
            ui.add_space(15.0);
            ui.colored_label(egui::Color32::GREEN, format!("🏆 Bodovi: {}", self.score));
            
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("🔄 Resetiraj Poziciju").clicked() {
                    self.player_x = 3.5;
                    self.player_y = 3.5;
                    self.player_angle = 0.0;
                }
            });
        });

        ui.add_space(4.0);
        ui.colored_label(egui::Color32::GRAY, &self.status_text);
    }
}