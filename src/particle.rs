use egui::{ColorImage, Pos2, TextureOptions, Ui, Vec2};
use rayon::prelude::*;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Instant;

#[derive(PartialEq, Clone, Copy)]
pub enum SimMode {
    Bounce,      // Klasično odbijanje
    BlackHoles,  // Gravitacija i N-Body
    VectorField, // Turbulencija i Perlin/Simplex buka
    LifeCycle,   // Rađanje i umiranje (Heap Stress)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Particle {
    pub pos: Pos2,
    pub vel: Vec2,
    pub life: f32,     // Preostali život (0.0 do 1.0)
    pub max_life: f32, // Ukupni život
}

pub struct BlackHole {
    pub pos: Pos2,
    pub mass: f32,
}

pub struct ParticleApp {
    pub count: usize,
    pub particles: Vec<Particle>,
    pub mode: SimMode,
    pub chaos_mode: bool,
    pub frame_time_ms: f32,
    pub fps: f32,
    last_frame: Instant,
    start_time: Instant,

    width: usize,
    height: usize,
    pixel_buffer: Vec<AtomicU32>,
    texture: Option<egui::TextureHandle>,
}

impl ParticleApp {
    pub fn new(count: usize) -> Self {
        let width = 800;
        let height = 500;

        let pixel_buffer = (0..width * height)
            .map(|_| AtomicU32::new(0xFF000000))
            .collect();

        let mut app = Self {
            count: 0,
            particles: Vec::new(),
            mode: SimMode::Bounce,
            chaos_mode: false,
            frame_time_ms: 0.0,
            fps: 0.0,
            last_frame: Instant::now(),
            start_time: Instant::now(),
            width,
            height,
            pixel_buffer,
            texture: None,
        };
        app.resize(count);
        app
    }

    pub fn resize(&mut self, new_count: usize) {
        self.count = new_count;
        let _w = self.width as f32;
        let _h = self.height as f32;

        self.particles = (0..new_count)
            .map(|i| {
                let life = 1.0 + (i % 100) as f32 * 0.05;
                Particle {
                    pos: Pos2::new((i % 700) as f32 + 10.0, ((i / 700) % 480) as f32 + 10.0),
                    vel: Vec2::new(((i % 11) as f32 - 5.5) * 1.5, (((i * 3) % 11) as f32 - 5.5) * 1.5),
                    life,
                    max_life: life,
                }
            })
            .collect();
    }

    pub fn ui(&mut self, ui: &mut Ui) {
        let now = Instant::now();
        let dt = now.duration_since(self.last_frame).as_secs_f32();
        self.frame_time_ms = dt * 1000.0;
        self.fps = if dt > 0.0 { 1.0 / dt } else { 0.0 };
        self.last_frame = now;

        let elapsed = self.start_time.elapsed().as_secs_f32();

        // --- UI KONTROLE ---
        ui.horizontal(|ui| {
            ui.heading("⚡ Ultimate Particle Benchmark Engine");
            ui.separator();
            ui.label(format!("FPS: {:.1}", self.fps));
            ui.label(format!("Frame Time: {:.2} ms", self.frame_time_ms));
        });

        ui.horizontal(|ui| {
            ui.label("Broj:");
            if ui.button("10k").clicked() { self.resize(10_000); }
            if ui.button("100k").clicked() { self.resize(100_000); }
            if ui.button("1M 🚀").clicked() { self.resize(1_000_000); }

            ui.separator();
            ui.label("Režim:");
            ui.selectable_value(&mut self.mode, SimMode::Bounce, "⚽ Bounce");
            ui.selectable_value(&mut self.mode, SimMode::BlackHoles, "🕳️ Crne Rupe");
            ui.selectable_value(&mut self.mode, SimMode::VectorField, "🌊 Turbulencija");
            ui.selectable_value(&mut self.mode, SimMode::LifeCycle, "💀 Rađanje/Smrt");

            ui.separator();
            let chaos_btn = if self.chaos_mode { "🔥 CHAOS: ON" } else { "❄️ Chaos: OFF" };
            if ui.button(chaos_btn).clicked() {
                self.chaos_mode = !self.chaos_mode;
            }
        });

        ui.separator();

        // --- CHAOS RESIZE METODA ---
        if self.chaos_mode {
            let dynamic_w = (500.0 + (elapsed * 8.0).sin() * 300.0) as usize;
            let dynamic_h = (350.0 + (elapsed * 11.0).cos() * 200.0) as usize;

            self.width = dynamic_w.max(100);
            self.height = dynamic_h.max(100);

            // Alokacija novog bafera svake sekunde
            self.pixel_buffer = (0..self.width * self.height)
                .map(|_| AtomicU32::new(0xFF000000))
                .collect();

            ui.collapsing("⚡ UI Flood Stress", |ui| {
                ui.horizontal_wrapped(|ui| {
                    for i in 0..100 {
                        ui.button(format!("Btn #{}", i));
                    }
                });
            });
        }

        let w_f32 = (self.width - 1) as f32;
        let h_f32 = (self.height - 1) as f32;

        // --- 1. SIMULACIJA FIZIKE PO IZABRANOM MODU ---
        match self.mode {
            SimMode::Bounce => {
                self.particles.par_iter_mut().for_each(|p| {
                    p.pos.x += p.vel.x;
                    p.pos.y += p.vel.y;

                    if p.pos.x <= 0.0 || p.pos.x >= w_f32 { p.vel.x *= -1.0; }
                    if p.pos.y <= 0.0 || p.pos.y >= h_f32 { p.vel.y *= -1.0; }
                });
            }

            SimMode::BlackHoles => {
                let cx = w_f32 / 2.0;
                let cy = h_f32 / 2.0;
                let black_holes = [
                    BlackHole { pos: Pos2::new(cx + (elapsed * 1.2).cos() * 200.0, cy + (elapsed * 0.8).sin() * 140.0), mass: 3500.0 },
                    BlackHole { pos: Pos2::new(cx + (elapsed * -0.9).sin() * 160.0, cy + (elapsed * 1.5).cos() * 110.0), mass: 2800.0 },
                    BlackHole { pos: Pos2::new(cx + (elapsed * 2.0).cos() * 90.0, cy + (elapsed * -1.8).sin() * 160.0), mass: 2000.0 },
                ];

                self.particles.par_iter_mut().for_each(|p| {
                    let mut ax = 0.0;
                    let mut ay = 0.0;
                    for bh in &black_holes {
                        let dx = bh.pos.x - p.pos.x;
                        let dy = bh.pos.y - p.pos.y;
                        let dist_sq = dx * dx + dy * dy + 400.0;
                        let dist = dist_sq.sqrt();
                        let force = bh.mass / dist_sq;
                        ax += (dx / dist) * force;
                        ay += (dy / dist) * force;
                    }
                    p.vel.x = (p.vel.x + ax) * 0.992;
                    p.vel.y = (p.vel.y + ay) * 0.992;
                    p.pos.x += p.vel.x;
                    p.pos.y += p.vel.y;
                });
            }

            SimMode::VectorField => {
                // Proceduralna Perlin/Simplex šum vektorska matrica
                self.particles.par_iter_mut().for_each(|p| {
                    let scale = 0.008;
                    // Višeslojni sinusni harmonici glume tečnu turbulenciju
                    let angle = ((p.pos.x * scale).sin() + (p.pos.y * scale).cos() + elapsed * 1.5) * std::f32::consts::PI;
                    
                    let force_x = angle.cos() * 0.8;
                    let force_y = angle.sin() * 0.8;

                    p.vel.x = (p.vel.x + force_x) * 0.95;
                    p.vel.y = (p.vel.y + force_y) * 0.95;

                    p.pos.x += p.vel.x;
                    p.pos.y += p.vel.y;

                    // Teleportuj čestice s kraja na početak za neprekidni tok
                    if p.pos.x < 0.0 { p.pos.x = w_f32; }
                    if p.pos.x > w_f32 { p.pos.x = 0.0; }
                    if p.pos.y < 0.0 { p.pos.y = h_f32; }
                    if p.pos.y > h_f32 { p.pos.y = 0.0; }
                });
            }

            SimMode::LifeCycle => {
                // HEAP STRESS: Smanjujemo život česticama
                let dt_life = dt * 2.0;
                self.particles.par_iter_mut().for_each(|p| {
                    p.life -= dt_life;
                    p.pos.x += p.vel.x;
                    p.pos.y += p.vel.y;
                });

                // Uništavamo mrtve čestice (Primorava Vec da pravi realokacije u RAM-u!)
                self.particles.retain(|p| p.life > 0.0);

                // Nadoknađujemo mrtve čestice novim alokacijama
                let missing = self.count.saturating_sub(self.particles.len());
                if missing > 0 {
                    let cx = w_f32 / 2.0;
                    let cy = h_f32 / 2.0;
                    let new_particles: Vec<Particle> = (0..missing)
                        .map(|i| {
                            let angle = (i as f32) * 0.1 + elapsed;
                            let speed = 2.0 + (i % 5) as f32;
                            Particle {
                                pos: Pos2::new(cx, cy),
                                vel: Vec2::new(angle.cos() * speed, angle.sin() * speed),
                                life: 1.0 + (i % 10) as f32 * 0.2,
                                max_life: 2.0,
                            }
                        })
                        .collect();
                    self.particles.extend(new_particles); // Heap Allocator Stress!
                }
            }
        }

        // --- 2. PARALELNO ČIŠĆENJE BAFERA ---
        self.pixel_buffer.par_iter().for_each(|pixel| {
            pixel.store(0xFF000000, Ordering::Relaxed);
        });

        // --- 3. PARALELNO UCRTAVANJE ČESTICA ---
        let width = self.width;
        let height = self.height;

        // Dinamička boja u zavisnosti od izabranog moda
        let color_val: u32 = match self.mode {
            SimMode::Bounce => 0xFF00FF7F,     // Neon Zelena
            SimMode::BlackHoles => 0xFF00E6FF, // Zlatno-žuta
            SimMode::VectorField => 0xFFFF007F,// Plavo-ljubičasta
            SimMode::LifeCycle => 0xFF0000FF,  // Crvena
        };

        self.particles.par_iter().for_each(|p| {
            let x = p.pos.x as usize;
            let y = p.pos.y as usize;

            if x < width && y < height {
                let idx = y * width + x;
                self.pixel_buffer[idx].store(color_val, Ordering::Relaxed);
            }
        });

        // --- 4. RENDER NA EKRAN ---
        let pixels_u8 = unsafe {
            std::slice::from_raw_parts(
                self.pixel_buffer.as_ptr() as *const u8,
                self.pixel_buffer.len() * 4,
            )
        };

        let color_image = ColorImage::from_rgba_unmultiplied(
            [self.width, self.height],
            pixels_u8,
        );

        if self.chaos_mode {
            let texture = ui.ctx().load_texture(
                "chaos_canvas",
                color_image,
                TextureOptions::NEAREST,
            );
            ui.image(&texture);
            self.texture = Some(texture);
        } else {
            if let Some(texture) = &mut self.texture {
                texture.set(color_image, TextureOptions::NEAREST);
                ui.image(texture as &egui::TextureHandle);
            } else {
                let texture = ui.ctx().load_texture(
                    "particle_canvas",
                    color_image,
                    TextureOptions::NEAREST,
                );
                ui.image(&texture);
                self.texture = Some(texture);
            }
        }

        ui.ctx().request_repaint();
    }
}

impl Default for ParticleApp {
    fn default() -> Self {
        Self::new(10_000)
    }
}