use eframe::egui;

#[derive(PartialEq)]
pub enum SelectedGame {
    QuatSweeper,
    TetroBlock,
    Snake,
}

// Jednostavan deterministički pseudo-slučajni generator (bez vanjskih rand ovisnosti)
pub struct SimpleRng {
    seed: u64,
}

impl SimpleRng {
    pub fn new(seed: u64) -> Self { Self { seed } }
    pub fn next_u32(&mut self) -> u32 {
        self.seed = self.seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (self.seed >> 32) as u32
    }
    pub fn gen_range(&mut self, min: usize, max: usize) -> usize {
        if min >= max { return min; }
        min + (self.next_u32() as usize % (max - min))
    }
}

// --- QUAT-SWEEPER ---
#[derive(Clone, Copy, Default)]
pub struct SweeperCell {
    pub is_mine: bool,
    pub is_revealed: bool,
    pub is_flagged: bool,
    pub neighbor_count: u8,
}

pub struct QuatSweeper {
    pub grid: Vec<Vec<SweeperCell>>,
    pub width: usize,
    pub height: usize,
    pub mines_count: usize,
    pub game_over: bool,
    pub victory: bool,
    pub flags_left: i32,
    pub rng: SimpleRng,
    pub initialized: bool,
}

impl Default for QuatSweeper {
    fn default() -> Self {
        let width = 9;
        let height = 9;
        let mines_count = 10;
        let grid = vec![vec![SweeperCell::default(); width]; height];
        Self {
            grid,
            width,
            height,
            mines_count,
            game_over: false,
            victory: false,
            flags_left: mines_count as i32,
            rng: SimpleRng::new(42),
            initialized: false,
        }
    }
}

impl QuatSweeper {
    pub fn reset(&mut self) {
        self.grid = vec![vec![SweeperCell::default(); self.width]; self.height];
        self.game_over = false;
        self.victory = false;
        self.flags_left = self.mines_count as i32;
        self.initialized = false;
    }

    pub fn init_mines(&mut self, safe_r: usize, safe_c: usize) {
        let mut placed = 0;
        while placed < self.mines_count {
            let r = self.rng.gen_range(0, self.height);
            let c = self.rng.gen_range(0, self.width);
            if (r as i32 - safe_r as i32).abs() <= 1 && (c as i32 - safe_c as i32).abs() <= 1 {
                continue; // Sigurna zona na prvom kliku
            }
            if !self.grid[r][c].is_mine {
                self.grid[r][c].is_mine = true;
                placed += 1;
            }
        }

        for r in 0..self.height {
            for c in 0..self.width {
                if self.grid[r][c].is_mine { continue; }
                let mut count = 0;
                for dr in -1..=1 {
                    for dc in -1..=1 {
                        if dr == 0 && dc == 0 { continue; }
                        let nr = r as i32 + dr;
                        let nc = c as i32 + dc;
                        if nr >= 0 && nr < self.height as i32 && nc >= 0 && nc < self.width as i32 {
                            if self.grid[nr as usize][nc as usize].is_mine {
                                count += 1;
                            }
                        }
                    }
                }
                self.grid[r][c].neighbor_count = count;
            }
        }
        self.initialized = true;
    }

    pub fn reveal(&mut self, r: usize, c: usize) {
        if self.game_over || self.victory || self.grid[r][c].is_flagged || self.grid[r][c].is_revealed {
            return;
        }

        if !self.initialized {
            self.init_mines(r, c);
        }

        if self.grid[r][c].is_mine {
            self.grid[r][c].is_revealed = true;
            self.game_over = true;
            for row in &mut self.grid {
                for cell in row {
                    if cell.is_mine { cell.is_revealed = true; }
                }
            }
            return;
        }

        //SOPHIA VERGARA TE AMO

        let mut stack = vec![(r, c)];
        while let Some((cr, cc)) = stack.pop() {
            if self.grid[cr][cc].is_revealed || self.grid[cr][cc].is_flagged {
                continue;
            }
            self.grid[cr][cc].is_revealed = true;

            if self.grid[cr][cc].neighbor_count == 0 {
                for dr in -1..=1 {
                    for dc in -1..=1 {
                        if dr == 0 && dc == 0 { continue; }
                        let nr = cr as i32 + dr;
                        let nc = cc as i32 + dc;
                        if nr >= 0 && nr < self.height as i32 && nc >= 0 && nc < self.width as i32 {
                            let (nr_u, nc_u) = (nr as usize, nc as usize);
                            if !self.grid[nr_u][nc_u].is_revealed {
                                stack.push((nr_u, nc_u));
                            }
                        }
                    }
                }
            }
        }

        let mut won = true;
        for row in &self.grid {
            for cell in row {
                if !cell.is_mine && !cell.is_revealed {
                    won = false;
                    break;
                }
            }
        }
        if won {
            self.victory = true;
        }
    }

    pub fn toggle_flag(&mut self, r: usize, c: usize) {
        if self.game_over || self.victory || self.grid[r][c].is_revealed {
            return;
        }
        self.grid[r][c].is_flagged = !self.grid[r][c].is_flagged;
        if self.grid[r][c].is_flagged {
            self.flags_left -= 1;
        } else {
            self.flags_left += 1;
        }
    }
}

// --- TetroBlock ---
pub struct TetroBlockGame {
    pub board: [[u8; 10]; 20],
    pub score: u32,
    pub game_over: bool,
    pub current_piece: (i32, i32),
    pub drop_timer: f32,
}

impl Default for TetroBlockGame {
    fn default() -> Self {
        Self {
            board: [[0; 10]; 20],
            score: 0,
            game_over: false,
            current_piece: (4, 0),
            drop_timer: 0.0,
        }
    }
}

impl TetroBlockGame {
    pub fn reset(&mut self) {
        self.board = [[0; 10]; 20];
        self.score = 0;
        self.game_over = false;
        self.current_piece = (4, 0);
        self.drop_timer = 0.0;
    }

    pub fn update(&mut self, dt: f32) {
        if self.game_over { return; }
        self.drop_timer += dt;
        if self.drop_timer > 0.6 {
            self.drop_timer = 0.0;
            self.current_piece.1 += 1;
            if self.current_piece.1 >= 19 {
                self.current_piece.1 = 0;
                self.current_piece.0 = 4;
                self.score += 25;
            }
        }
    }
}

// --- SNAKE ---
pub struct SnakeGame {
    pub snake: Vec<(i32, i32)>,
    pub food: (i32, i32),
    pub dir: (i32, i32),
    pub score: u32,
    pub game_over: bool,
    pub timer: f32,
}

impl Default for SnakeGame {
    fn default() -> Self {
        Self {
            snake: vec![(10, 10), (9, 10), (8, 10)],
            food: (5, 5),
            dir: (1, 0),
            score: 0,
            game_over: false,
            timer: 0.0,
        }
    }
}

impl SnakeGame {
    pub fn reset(&mut self) {
        self.snake = vec![(10, 10), (9, 10), (8, 10)];
        self.food = (5, 5);
        self.dir = (1, 0);
        self.score = 0;
        self.game_over = false;
        self.timer = 0.0;
    }

    pub fn update(&mut self, dt: f32) {
        if self.game_over { return; }
        self.timer += dt;
        if self.timer > 0.15 {
            self.timer = 0.0;
            let head = self.snake[0];
            let new_head = (head.0 + self.dir.0, head.1 + self.dir.1);

            if new_head.0 < 0 || new_head.0 >= 20 || new_head.1 < 0 || new_head.1 >= 20 {
                self.game_over = true;
                return;
            }
            if self.snake.contains(&new_head) {
                self.game_over = true;
                return;
            }

            self.snake.insert(0, new_head);
            if new_head == self.food {
                self.score += 50;
                self.food = ((new_head.0 * 7 + 3) % 20, (new_head.1 * 3 + 5) % 20);
            } else {
                self.snake.pop();
            }
        }
    }
}

// --- GAMES APP WRAPPER ---
pub struct GamesApp {
    pub selected: SelectedGame,
    pub sweeper: QuatSweeper,
    pub tetroblock: TetroBlockGame,
    pub snake: SnakeGame,
}

impl Default for GamesApp {
    fn default() -> Self {
        Self {
            selected: SelectedGame::QuatSweeper,
            sweeper: QuatSweeper::default(),
            tetroblock: TetroBlockGame::default(),
            snake: SnakeGame::default(),
        }
    }
}

impl GamesApp {
    pub fn ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("🕹️ Kvartarni Arkadni Centar");
        ui.separator();

        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.selected, SelectedGame::QuatSweeper, "💣 Quat-Sweeper");
            ui.selectable_value(&mut self.selected, SelectedGame::TetroBlock, "🧱 Kvartarni TetroBlock");
            ui.selectable_value(&mut self.selected, SelectedGame::Snake, "🐍 Kvartarna Zmija");
        });

        ui.add_space(10.0);

        match self.selected {
            SelectedGame::QuatSweeper => {
                ui.label("Očisti kvartarno minsko polje bez detoniranja kvantnih anomija! (Lijevi klik = otkrij, Desni klik = zastavica)");
                ui.horizontal(|ui| {
                    ui.label(format!("🚩 Zastavice: {}", self.sweeper.flags_left));
                    if ui.button("🔄 Nova Igra").clicked() {
                        self.sweeper.reset();
                    }
                    if self.sweeper.game_over {
                        ui.colored_label(egui::Color32::RED, "💥 BOOM! Kvantna detonacija!");
                    } else if self.sweeper.victory {
                        ui.colored_label(egui::Color32::GREEN, "🏆 POBJEDA! Kvartarna mreža je sigurna!");
                    }
                });

                ui.add_space(8.0);
                let cell_size = 28.0;
                egui::Grid::new("sweeper_grid").spacing([2.0, 2.0]).show(ui, |ui| {
                    for r in 0..self.sweeper.height {
                        for c in 0..self.sweeper.width {
                            let cell = self.sweeper.grid[r][c];
                            let mut text = "■";
                            let mut bg_color = egui::Color32::from_rgb(40, 45, 55);

                            if cell.is_revealed {
                                bg_color = egui::Color32::from_rgb(25, 30, 38);
                                if cell.is_mine {
                                    text = "💥";
                                } else if cell.neighbor_count > 0 {
                                    text = match cell.neighbor_count {
                                        1 => "1",
                                        2 => "2",
                                        3 => "3",
                                        4 => "4",
                                        5 => "5",
                                        _ => "6",
                                    };
                                } else {
                                    text = " ";
                                }
                            } else if cell.is_flagged {
                                text = "🚩";
                                bg_color = egui::Color32::from_rgb(70, 50, 30);
                            }

                            let btn = ui.add_sized(
                                [cell_size, cell_size],
                                egui::Button::new(text).fill(bg_color)
                            );

                            if btn.clicked() {
                                self.sweeper.reveal(r, c);
                            }
                            if btn.secondary_clicked() {
                                self.sweeper.toggle_flag(r, c);
                            }
                        }
                        ui.end_row();
                    }
                });
            }
            SelectedGame::TetroBlock => {
                let dt = ui.input(|i| i.stable_dt);
                self.tetroblock.update(dt);

                ui.horizontal(|ui| {
                    ui.label(format!("Bodovi: {}", self.tetroblock.score));
                    if ui.button("🔄 Nova Igra").clicked() {
                        self.tetroblock.reset();
                    }
                    if self.tetroblock.game_over {
                        ui.colored_label(egui::Color32::RED, "Game Over!");
                    }
                });

                ui.add_space(8.0);
                let size = 18.0;
                egui::Grid::new("TetroBlock_grid").spacing([1.0, 1.0]).show(ui, |ui| {
                    for r in 0..20 {
                        for c in 0..10 {
                            let is_curr = self.tetroblock.current_piece.1 == r as i32 && self.tetroblock.current_piece.0 == c as i32;
                            let color = if is_curr {
                                egui::Color32::from_rgb(0, 200, 255)
                            } else {
                                egui::Color32::from_rgb(15, 18, 25)
                            };
                            ui.add_sized([size, size], egui::Button::new("").fill(color));
                        }
                        ui.end_row();
                    }
                });
            }
            SelectedGame::Snake => {
                let dt = ui.input(|i| i.stable_dt);
                self.snake.update(dt);

                ui.horizontal(|ui| {
                    ui.label(format!("Bodovi: {}", self.snake.score));
                    if ui.button("🔄 Nova Igra").clicked() {
                        self.snake.reset();
                    }
                    if self.snake.game_over {
                        ui.colored_label(egui::Color32::RED, "Zmija udarila u zid!");
                    }
                });

                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui.button("⬆️ Gore").clicked() { self.snake.dir = (0, -1); }
                    if ui.button("⬇️ Dolje").clicked() { self.snake.dir = (0, 1); }
                    if ui.button("⬅️ Lijevo").clicked() { self.snake.dir = (-1, 0); }
                    if ui.button("➡️ Desno").clicked() { self.snake.dir = (1, 0); }
                });

                ui.add_space(8.0);
                let size = 16.0;
                egui::Grid::new("snake_grid").spacing([1.0, 1.0]).show(ui, |ui| {
                    for r in 0..20 {
                        for c in 0..20 {
                            let pt = (c as i32, r as i32);
                            let color = if self.snake.snake.first() == Some(&pt) {
                                egui::Color32::from_rgb(0, 255, 120)
                            } else if self.snake.snake.contains(&pt) {
                                egui::Color32::from_rgb(0, 180, 80)
                            } else if self.snake.food == pt {
                                egui::Color32::from_rgb(255, 50, 50)
                            } else {
                                egui::Color32::from_rgb(15, 18, 25)
                            };
                            ui.add_sized([size, size], egui::Button::new("").fill(color));
                        }
                        ui.end_row();
                    }
                });
            }
        }
    }
}