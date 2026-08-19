use eframe::egui;
use std::collections::VecDeque;

#[derive(Clone, Copy, PartialEq)]
pub enum TaskTab {
    Overview,
    CpuDetails,
    RamDetails,
    GpuDetails,
    StorageDetails,
    Processes,
    Services,
}

#[derive(Clone)]
pub struct QuatProcess {
    pub pid: u32,
    pub name: String,
    pub user: String,
    pub state: String,
    pub base4_core: u8,
    pub q_cpu_usage: f32,
    pub memory_qbytes: u32,
    pub disk_io: f32,
    pub priority: String,
}

pub struct QuatTaskManagerApp {
    pub active_tab: TaskTab,
    
    // Core metrics history for charts (base-4 cores C0, C1, C2, C3)
    pub core_0_history: VecDeque<f32>,
    pub core_1_history: VecDeque<f32>,
    pub core_2_history: VecDeque<f32>,
    pub core_3_history: VecDeque<f32>,
    
    // RAM history
    pub ram_history: VecDeque<f32>,
    
    // GPU & VRAM history
    pub gpu_load_history: VecDeque<f32>,
    pub vram_history: VecDeque<f32>,
    
    // Storage metrics
    pub read_speed_history: VecDeque<f32>,
    pub write_speed_history: VecDeque<f32>,
    
    // Processes list
    pub processes: Vec<QuatProcess>,
    pub selected_pid: Option<u32>,
    pub process_search: String,
    
    // Hardware specs detail
    pub tick_counter: u64,
    pub simulated_temperature: f32,
    pub total_q_cores: u8,
    pub base_clock_ghz: f32,
    pub l4_cache_size_kb: u32,
    pub shaki_accelerator_active: bool,
}

impl Default for QuatTaskManagerApp {
    fn default() -> Self {
        let mut core_0_history = VecDeque::with_capacity(60);
        let mut core_1_history = VecDeque::with_capacity(60);
        let mut core_2_history = VecDeque::with_capacity(60);
        let mut core_3_history = VecDeque::with_capacity(60);
        let mut ram_history = VecDeque::with_capacity(60);
        let mut gpu_load_history = VecDeque::with_capacity(60);
        let mut vram_history = VecDeque::with_capacity(60);
        let mut read_speed_history = VecDeque::with_capacity(60);
        let mut write_speed_history = VecDeque::with_capacity(60);

        for _ in 0..60 {
            core_0_history.push_back(15.0);
            core_1_history.push_back(22.0);
            core_2_history.push_back(8.0);
            core_3_history.push_back(45.0);
            ram_history.push_back(54.2);
            gpu_load_history.push_back(30.0);
            vram_history.push_back(42.5);
            read_speed_history.push_back(1.2);
            write_speed_history.push_back(0.8);
        }

        let processes = vec![
            QuatProcess { pid: 1001, name: "quat_kernel_core4".into(), user: "root".into(), state: "Running".into(), base4_core: 0, q_cpu_usage: 12.4, memory_qbytes: 16384, disk_io: 0.2, priority: "Realtime".into() },
            QuatProcess { pid: 1042, name: "quat_desktop_wm".into(), user: "user".into(), state: "Running".into(), base4_core: 1, q_cpu_usage: 24.1, memory_qbytes: 32768, disk_io: 0.0, priority: "High".into() },
            QuatProcess { pid: 1105, name: "shakira_hips_daemon".into(), user: "root".into(), state: "Sleeping".into(), base4_core: 2, q_cpu_usage: 4.2, memory_qbytes: 8192, disk_io: 1.5, priority: "Normal".into() },
            QuatProcess { pid: 1280, name: "quat_synth_engine".into(), user: "user".into(), state: "Running".into(), base4_core: 3, q_cpu_usage: 35.8, memory_qbytes: 65536, disk_io: 3.2, priority: "High".into() },
            QuatProcess { pid: 1402, name: "quat_store_daemon".into(), user: "user".into(), state: "Sleeping".into(), base4_core: 0, q_cpu_usage: 0.5, memory_qbytes: 4096, disk_io: 0.1, priority: "Low".into() },
            QuatProcess { pid: 1555, name: "quat_ai_neural_net".into(), user: "user".into(), state: "Running".into(), base4_core: 2, q_cpu_usage: 48.9, memory_qbytes: 131072, disk_io: 5.4, priority: "Realtime".into() },
            QuatProcess { pid: 1900, name: "quat_vfs_service".into(), user: "system".into(), state: "Sleeping".into(), base4_core: 1, q_cpu_usage: 1.1, memory_qbytes: 2048, disk_io: 0.0, priority: "Normal".into() },
        ];

        Self {
            active_tab: TaskTab::Overview,
            core_0_history,
            core_1_history,
            core_2_history,
            core_3_history,
            ram_history,
            gpu_load_history,
            vram_history,
            read_speed_history,
            write_speed_history,
            processes,
            selected_pid: None,
            process_search: String::new(),
            tick_counter: 0,
            simulated_temperature: 42.5,
            total_q_cores: 4,
            base_clock_ghz: 4.44,
            l4_cache_size_kb: 1024,
            shaki_accelerator_active: true,
        }
    }
}

impl QuatTaskManagerApp {
    pub fn update_metrics(&mut self) {
        self.tick_counter += 1;
        
        let c0 = 15.0 + ((self.tick_counter as f32 * 0.3).sin() * 10.0).abs() + (self.tick_counter % 3) as f32 * 2.0;
        let c1 = 25.0 + ((self.tick_counter as f32 * 0.5).cos() * 15.0).abs();
        let c2 = 10.0 + ((self.tick_counter as f32 * 0.2).sin() * 8.0).abs() + (self.tick_counter % 5) as f32 * 3.0;
        let c3 = 40.0 + ((self.tick_counter as f32 * 0.4).cos() * 20.0).abs();

        if self.core_0_history.len() >= 60 { self.core_0_history.pop_front(); }
        if self.core_1_history.len() >= 60 { self.core_1_history.pop_front(); }
        if self.core_2_history.len() >= 60 { self.core_2_history.pop_front(); }
        if self.core_3_history.len() >= 60 { self.core_3_history.pop_front(); }
        
        self.core_0_history.push_back(c0);
        self.core_1_history.push_back(c1);
        self.core_2_history.push_back(c2);
        self.core_3_history.push_back(c3);

        let ram = 52.0 + ((self.tick_counter as f32 * 0.1).sin() * 4.0);
        if self.ram_history.len() >= 60 { self.ram_history.pop_front(); }
        self.ram_history.push_back(ram);

        let gpu = 30.0 + ((self.tick_counter as f32 * 0.35).cos() * 25.0).abs();
        if self.gpu_load_history.len() >= 60 { self.gpu_load_history.pop_front(); }
        self.gpu_load_history.push_back(gpu);

        let vram = 42.0 + ((self.tick_counter as f32 * 0.15).sin() * 3.0);
        if self.vram_history.len() >= 60 { self.vram_history.pop_front(); }
        self.vram_history.push_back(vram);

        let r_spd = 1.0 + ((self.tick_counter as f32 * 0.4).sin() * 0.8).abs();
        let w_spd = 0.5 + ((self.tick_counter as f32 * 0.6).cos() * 0.4).abs();
        if self.read_speed_history.len() >= 60 { self.read_speed_history.pop_front(); }
        if self.write_speed_history.len() >= 60 { self.write_speed_history.pop_front(); }
        self.read_speed_history.push_back(r_spd);
        self.write_speed_history.push_back(w_spd);

        self.simulated_temperature = 42.0 + (c3 * 0.05) + ((self.tick_counter as f32 * 0.05).sin() * 1.2);
    }

    pub fn ui(&mut self, ui: &mut egui::Ui) {
        self.update_metrics();

        ui.heading("📊 Quat-Task-Manager (Enterprise System Monitor v4.4)");
        ui.label("Dubinski nadzor sistema, hardverskih registara, kvartarnih jezgara i procesa u bazi 4.");
        ui.separator();

        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.active_tab, TaskTab::Overview, "🌐 Pregled Sistema");
            ui.selectable_value(&mut self.active_tab, TaskTab::CpuDetails, "💻 CPU (4x Q-Cores)");
            ui.selectable_value(&mut self.active_tab, TaskTab::RamDetails, "🧠 RAM (Kvartarna Memorija)");
            ui.selectable_value(&mut self.active_tab, TaskTab::GpuDetails, "🎮 GPU / Raster 4^2");
            ui.selectable_value(&mut self.active_tab, TaskTab::StorageDetails, "💾 Storage & VFS");
            ui.selectable_value(&mut self.active_tab, TaskTab::Processes, "⚙️ Procesi");
            ui.selectable_value(&mut self.active_tab, TaskTab::Services, "🔌 Usluge & Demoni");
        });
        ui.separator();

        if self.active_tab == TaskTab::Overview {
            ui.columns(2, |columns| {
                columns[0].vertical(|ui| {
                    ui.heading("📈 Sistemski Resursi u Realnom Vremenu");
                    ui.add_space(5.0);

                    ui.group(|ui| {
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new("💻 Ukupno CPU Opterećenje (Base-4):").strong());
                            let avg_cpu = (self.core_0_history.back().unwrap_or(&0.0) 
                                         + self.core_1_history.back().unwrap_or(&0.0) 
                                         + self.core_2_history.back().unwrap_or(&0.0) 
                                         + self.core_3_history.back().unwrap_or(&0.0)) / 4.0;
                            ui.label(egui::RichText::new(format!("{:.1}%", avg_cpu)).color(egui::Color32::GREEN).strong());
                        });
                        self.render_sparkline(ui, &self.core_3_history, "C3 Core Activity", egui::Color32::LIGHT_GREEN);
                    });

                    ui.add_space(5.0);

                    ui.group(|ui| {
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new("🧠 RAM Zauzeće:").strong());
                            let current_ram = self.ram_history.back().unwrap_or(&50.0);
                            ui.label(egui::RichText::new(format!("{:.1}% (13.2 / 256 Q-MB)", current_ram)).color(egui::Color32::LIGHT_BLUE).strong());
                        });
                        self.render_sparkline(ui, &self.ram_history, "RAM Usage Trend", egui::Color32::LIGHT_BLUE);
                    });

                    ui.add_space(5.0);

                    ui.group(|ui| {
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new("💾 Disk I/O Protok:").strong());
                            ui.label(egui::RichText::new("R: 1.4 Q-MB/s | W: 0.9 Q-MB/s").color(egui::Color32::GOLD));
                        });
                        self.render_sparkline(ui, &self.read_speed_history, "Disk Read IOPS", egui::Color32::GOLD);
                    });
                });

                columns[1].vertical(|ui| {
                    ui.heading("🌡️ Hardverski Status i Termalika");
                    ui.add_space(5.0);

                    ui.group(|ui| {
                        ui.label(egui::RichText::new("Sistemski Parametri").strong());
                        ui.separator();
                        ui.horizontal(|ui| {
                            ui.label("Temperatura APU-a:");
                            ui.label(egui::RichText::new(format!("{:.1} °C", self.simulated_temperature)).color(
                                if self.simulated_temperature > 50.0 { egui::Color32::RED } else { egui::Color32::GREEN }
                            ).strong());
                        });
                        ui.horizontal(|ui| {
                            ui.label("Osnovni Clock Takt:");
                            ui.label(format!("{} GHz (Base-4 Multiplier)", self.base_clock_ghz));
                        });
                        ui.horizontal(|ui| {
                            ui.label("Aktivna Kvartarna Jezgra:");
                            ui.label(format!("{} Cores (C0, C1, C2, C3)", self.total_q_cores));
                        });
                        ui.horizontal(|ui| {
                            ui.label("L4 Keš Memorija:");
                            ui.label(format!("{} Q-KB", self.l4_cache_size_kb));
                        });
                        ui.horizontal(|ui| {
                            ui.label("Shakira Hips Akcelerator:");
                            ui.label(if self.shaki_accelerator_active { "🟢 Aktivan (99.8% preciznost)" } else { "🔴 Isključen" });
                        });
                    });

                    ui.add_space(10.0);

                    ui.group(|ui| {
                        ui.label(egui::RichText::new("⚡ Brza Kontrola Sistema").strong());
                        ui.separator();
                        if ui.button("🧹 Osveži sve keš memorije sistema").clicked() {}
                        if ui.button("🔄 Restartuj Kvartarni Window Manager").clicked() {}
                        if ui.button("⚠️ Izvrši Hard Reset Kvantnih Registara").clicked() {}
                    });
                });
            });
        }
        else if self.active_tab == TaskTab::CpuDetails {
            ui.heading("💻 Detaljan Pregled 4 Kvartarna Jezgra (C0 - C3)");
            ui.label("Svako jezgro koristi nativnu bazu 4 za paralelnu obradu simbola |0⟩, |1⟩, |2⟩, |3⟩.");
            ui.separator();

            let cores = [
                ("C0 - Kontrolni / Sistem", &self.core_0_history),
                ("C1 - Aplikativni I/O", &self.core_1_history),
                ("C2 - Neuronski Qudit Engine", &self.core_2_history),
                ("C3 - Grafički i Raster Render", &self.core_3_history),
            ];

            for (name, history) in cores {
                ui.group(|ui| {
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new(name).strong());
                        let latest = history.back().unwrap_or(&0.0);
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(egui::RichText::new(format!("{:.1}%", latest)).color(egui::Color32::GREEN).strong());
                        });
                    });
                    self.render_sparkline(ui, history, name, egui::Color32::LIGHT_BLUE);
                    ui.horizontal(|ui| {
                        ui.label("Napon: 1.14V | Frekvencija: 4.44 GHz | Status: Aktivan (C-State 4)");
                    });
                });
                ui.add_space(5.0);
            }
        }
        else if self.active_tab == TaskTab::RamDetails {
            ui.heading("🧠 Kvartarna Memorija (RAM Subsystem)");
            ui.label("Upravljanje blokovima memorije sa 4-bitnim adresiranjem.");
            ui.separator();

            ui.columns(2, |columns| {
                columns[0].vertical(|ui| {
                    ui.group(|ui| {
                        ui.label(egui::RichText::new("📊 Memorijska Statistika").strong());
                        ui.separator();
                        ui.label("Ukupno dodeljeno: 256.0 Q-MB");
                        ui.label("Iskorišćeno: 13.2 Q-MB (54.2%)");
                        ui.label("Slobodno: 242.8 Q-MB");
                        ui.label("Keširano od strane aplikacija: 4.1 Q-MB");
                        ui.label("Kvarovi na stranici (Page Faults): 0 / sec");
                        ui.label("Memorijska propusna moć: 64.8 GB/s (Base-4 Quad-Channel)");
                    });
                });

                columns[1].vertical(|ui| {
                    ui.group(|ui| {
                        ui.label(egui::RichText::new("🗺️ Mapa Memorijskih Blokova (Base-4)").strong());
                        ui.separator();
                        ui.label("Blok 00: [Kernel Space] - Zauzeto (4MB)");
                        ui.label("Blok 01: [QuatStore & QPM] - Zauzeto (2MB)");
                        ui.label("Blok 02: [QuatAI Qudit Engine] - Zauzeto (4.5MB)");
                        ui.label("Blok 03: [Free Heap Pool] - Slobodno (245.5MB)");
                        ui.add_space(5.0);
                        self.render_sparkline(ui, &self.ram_history, "Memorijski pritisak", egui::Color32::GOLD);
                    });
                });
            });
        }
        else if self.active_tab == TaskTab::GpuDetails {
            ui.heading("🎮 GPU & Raster 4^2 Visual Engine");
            ui.label("Hardversko ubrzanje za iscrtavanje egui prozora i 4-bitnih DOOM tekstura.");
            ui.separator();

            ui.columns(2, |columns| {
                columns[0].vertical(|ui| {
                    ui.group(|ui| {
                        ui.label(egui::RichText::new("🎨 Grafički Procesor (GPU)").strong());
                        ui.separator();
                        ui.label("Model: Quat-Rasterizer 4^2 Ultra");
                        ui.label("VRAM Količina: 64.0 Q-MB");
                        let gpu_val = self.gpu_load_history.back().unwrap_or(&0.0);
                        ui.label(format!("Opterećenje GPU-a: {:.1}%", gpu_val));
                        let vram_val = self.vram_history.back().unwrap_or(&0.0);
                        ui.label(format!("Iskorišćenost VRAM-a: {:.1} Q-MB", vram_val));
                        ui.label("Rendering API: eGui Native Painter / Base-4 Pipeline");
                    });
                });

                columns[1].vertical(|ui| {
                    ui.group(|ui| {
                        ui.label(egui::RichText::new("📈 GPU Performanse").strong());
                        ui.separator();
                        self.render_sparkline(ui, &self.gpu_load_history, "GPU Load %", egui::Color32::LIGHT_GREEN);
                        ui.add_space(5.0);
                        self.render_sparkline(ui, &self.vram_history, "VRAM Usage Q-MB", egui::Color32::LIGHT_BLUE);
                    });
                });
            });
        }
        else if self.active_tab == TaskTab::StorageDetails {
            ui.heading("💾 Skladištenje i Virtuelni Fajl Sistem (VFS)");
            ui.label("Struktura čuvanja podataka u kvartarnim sektorima.");
            ui.separator();

            ui.columns(2, |columns| {
                columns[0].vertical(|ui| {
                    ui.group(|ui| {
                        ui.label(egui::RichText::new("📁 VFS Particije").strong());
                        ui.separator();
                        ui.label("Particija /root/ (System): 500 MB (32% puno)");
                        ui.label("Particija /store/ (Packages): 2 GB (12% puno)");
                        ui.label("Particija /home/ (User Data): 10 GB (5% puno)");
                        ui.label("Fajl sistem tip: QFS-4 (Kvartarni Journaling FS)");
                        ui.label("Integritet baze: 100% OK (Checksum SHA-4 verified)");
                    });
                });

                columns[1].vertical(|ui| {
                    ui.group(|ui| {
                        ui.label(egui::RichText::new("⚡ Disk I/O Brzine (Q-MB/s)").strong());
                        ui.separator();
                        self.render_sparkline(ui, &self.read_speed_history, "Read Speed", egui::Color32::GOLD);
                        ui.add_space(5.0);
                        self.render_sparkline(ui, &self.write_speed_history, "Write Speed", egui::Color32::LIGHT_RED);
                    });
                });
            });
        }
        else if self.active_tab == TaskTab::Processes {
            ui.heading("⚙️ Upravljanje Procesima (Process Manager)");
            ui.label("Pregled aktivnih sistemskih procesa i demona u Kvartarnom OS-u.");
            ui.separator();

            ui.horizontal(|ui| {
                ui.label("🔍 Pretraga procesa:");
                ui.text_edit_singleline(&mut self.process_search);
            });
            ui.add_space(5.0);

            egui::ScrollArea::vertical().max_height(280.0).show(ui, |ui| {
                egui::Grid::id_salt("process_table")
                    .striped(true)
                    .spacing([20.0, 4.0])
                    .show(ui, |ui| {
                        ui.strong("PID");
                        ui.strong("Naziv Procesa");
                        ui.strong("Korisnik");
                        ui.strong("Stanje");
                        ui.strong("Core");
                        ui.strong("CPU %");
                        ui.strong("RAM (Q-KB)");
                        ui.strong("Prioritet");
                        ui.strong("Akcija");
                        ui.end_row();

                        let mut index_to_kill = None;

                        for (i, p) in self.processes.iter().enumerate() {
                            if !self.process_search.is_empty() && !p.name.to_lowercase().contains(&self.process_search.to_lowercase()) {
                                continue;
                            }

                            ui.label(format!("{}", p.pid));
                            ui.label(egui::RichText::new(&p.name).strong());
                            ui.label(&p.user);
                            ui.label(if p.state == "Running" {
                                egui::RichText::new(&p.state).color(egui::Color32::GREEN)
                            } else {
                                egui::RichText::new(&p.state).color(egui::Color32::YELLOW)
                            });
                            ui.label(format!("C{}", p.base4_core));
                            ui.label(format!("{:.1}%", p.q_cpu_usage));
                            ui.label(format!("{}", p.memory_qbytes));
                            ui.label(&p.priority);

                            if ui.button("❌ Ugasi").clicked() {
                                index_to_kill = Some(i);
                            }
                            ui.end_row();
                        }

                        if let Some(idx) = index_to_kill {
                            self.processes.remove(idx);
                        }
                    });
            });
        }
        else if self.active_tab == TaskTab::Services {
            ui.heading("🔌 Sistemske Usluge & Demoni (Quat-Services)");
            ui.label("Pozadinski servisi koji pokreću Kvartarni ekosistem.");
            ui.separator();

            let services = vec![
                ("quat-kernel-daemon.service", "Pokrenut", "Upravlja bazom 4 i hardverskim prekidima"),
                ("shakira-hips-sync.service", "Pokrenut", "Sinhronizuje detekciju pokreta kuka u realnom vremenu"),
                ("quat-store-update.service", "U stanju mirovanja", "Proverava nove pakete na qpm:// netu"),
                ("quat-ai-inference.service", "Aktivan", "Izvršava qudit neuronsku mrežu 4^2"),
                ("quat-audio-synth.service", "Pokrenut", "Generiše chiptune talase preko 4 kanala"),
            ];

            egui::ScrollArea::vertical().max_height(250.0).show(ui, |ui| {
                for (name, status, desc) in services {
                    ui.group(|ui| {
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new(name).strong());
                            ui.label(if status == "Pokrenut" || status == "Aktivan" {
                                egui::RichText::new(format!("[{}]", status)).color(egui::Color32::GREEN)
                            } else {
                                egui::RichText::new(format!("[{}]", status)).color(egui::Color32::YELLOW)
                            });
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.button("🔄 Restartuj").clicked() {}
                            });
                        });
                        ui.label(desc);
                    });
                }
            });
        }
    }

    fn render_sparkline(&self, ui: &mut egui::Ui, data: &VecDeque<f32>, label: &str, color: egui::Color32) {
        let des_size = egui::vec2(ui.available_width(), 40.0);
        let (response, painter) = ui.allocate_painter(des_size, egui::Sense::hover());
        let rect = response.rect;

        painter.rect_filled(rect, 4.0, egui::Color32::from_black_alpha(100));

        if data.len() < 2 {
            return;
        }

        let max_val = 100.0;
        let min_val = 0.0;
        let range = max_val - min_val;

        let points: Vec<egui::Pos2> = data.iter().enumerate().map(|(i, &val)| {
            let x = rect.left() + (i as f32 / (data.len() - 1) as f32) * rect.width();
            let normalized = (val - min_val) / range;
            let y = rect.bottom() - normalized * rect.height();
            egui::pos2(x, y.clamp(rect.top(), rect.bottom()))
        }).collect();

        let stroke = egui::Stroke::new(2.0, color);
        painter.add(egui::Shape::line(points, stroke));
    }
}