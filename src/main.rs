use eframe::egui;

mod quat_engine;
mod quat_task_manager;
mod calculator;
mod terminal;
mod notepad;
mod audio_player;
mod video_player;
mod file_manager;
mod media_studio;
mod renderer_3d;
mod games;
mod audio_visualizer_3d;
mod quat_matrix;
mod backface_culling;
mod rasterization;
mod quat_asm;
mod virtual_disk;
mod chiptune;
mod window_manager;
mod bios;
mod defrag;
mod quat_paint;
mod regedit;
mod antivirus;
mod bbs;
mod converter;
mod quat_net;
mod file_associations;
mod quat_script;
mod quat_compiz;
mod quat_audio;
mod quat_fs;
mod quat_wm;
mod quat_browser;
mod quat_bus;
mod quat_doom;
mod quat_mesh;
mod quat_mod;
mod quat_synth;
mod quat_royalties;
mod quat_store;
mod quat_ai;
mod particle;

use quat_engine::QuatEngine;
use quat_task_manager::QuatTaskManagerApp;
use calculator::QuatCalculatorApp;
use terminal::TerminalApp;
use notepad::NotepadApp;
use audio_player::AudioPlayerApp;
use video_player::VideoPlayerApp;
use file_manager::FileManagerApp;
use media_studio::MediaStudioApp;
use renderer_3d::Renderer3DApp;
use games::GamesApp;
use audio_visualizer_3d::AudioVisualizer3DApp;
use quat_matrix::QuatMatrixApp;
use backface_culling::BackfaceCullingApp;
use rasterization::RasterizationApp;
use quat_asm::QuatAsmApp;
use virtual_disk::VirtualDiskApp;
use chiptune::ChiptuneApp;
use window_manager::WindowManagerApp;
use bios::BiosApp;
use defrag::DefragApp;
use quat_paint::QuatPaintApp;
use regedit::RegEditApp;
use antivirus::AntivirusApp;
use bbs::BbsApp;
use converter::ConverterApp;
use quat_net::QuatNetApp;
use file_associations::FileAssociationsApp;
use quat_script::QuatScriptApp;
use quat_compiz::QuatCompizApp;
use quat_fs::QuatFSApp;
use quat_audio::QuatAudioApp;
use quat_wm::QuatWMApp;
use quat_browser::QuatBrowserApp;
use quat_bus::QuatBusApp;
use quat_doom::QuatDoomApp;
use quat_mesh::QuatMeshApp;
use quat_mod::QuatModApp;
use quat_synth::QuatSynthApp;
use quat_royalties::QuatRoyaltiesApp;
use quat_store::QuatStoreApp;
use quat_ai::QuatAiApp;
use particle::ParticleApp;

struct QuatOSApp {
    pub engine: QuatEngine,
    pub quat_task_manager_engine: QuatTaskManagerApp,
    pub calculator_app: QuatCalculatorApp,
    pub terminal_app: TerminalApp,
    pub notepad_app: NotepadApp,
    pub audio_player_app: AudioPlayerApp,
    pub video_player_app: VideoPlayerApp,
    pub file_manager_app: FileManagerApp,
    pub media_studio_app: MediaStudioApp,
    pub renderer_3d_app: Renderer3DApp,
    pub games_app: GamesApp,
    pub audio_visualizer_3d_app: AudioVisualizer3DApp,
    pub quat_matrix_app: QuatMatrixApp,
    pub backface_culling_app: BackfaceCullingApp,
    pub rasterization_app: RasterizationApp,
    pub quat_asm_app: QuatAsmApp,
    pub virtual_disk_app: VirtualDiskApp,
    pub chiptune_app: ChiptuneApp,
    pub window_manager_app: WindowManagerApp,
    pub bios_app: BiosApp,
    pub defrag_app: DefragApp,
    pub quat_paint_app: QuatPaintApp,
    pub regedit_app: RegEditApp,
    pub antivirus_app: AntivirusApp,
    pub bbs_app: BbsApp,
    pub converter_app: ConverterApp,
    pub quat_net_app: QuatNetApp,
    pub file_associations_app: FileAssociationsApp,
    pub quat_script_app: QuatScriptApp,
    pub quat_compiz_app: QuatCompizApp,
    pub quat_audio_app: QuatAudioApp,
    pub quat_fs_app: QuatFSApp,
    pub quat_wm_app: QuatWMApp,
    pub quat_browser_app: QuatBrowserApp,
    pub quat_bus_app: QuatBusApp,
    pub quat_doom_app: QuatDoomApp,
    pub quat_mesh_app: QuatMeshApp,
    pub quat_mod_app: QuatModApp,
    pub quat_synth_app: QuatSynthApp,
    pub quat_royalties_app: QuatRoyaltiesApp,
    pub quat_store_app: QuatStoreApp,
    pub quat_ai_app: QuatAiApp,
    pub particle_app: ParticleApp,
    pub show_quat_task_manager: bool,
    pub show_calculator: bool,
    pub show_terminal: bool,
    pub show_notepad: bool,
    pub show_audio_player: bool,
    pub show_video_player: bool,
    pub show_file_manager: bool,
    pub show_media_studio: bool,
    pub show_renderer_3d: bool,
    pub show_games: bool,
    pub show_audio_visualizer_3d: bool,
    pub show_quat_matrix: bool,
    pub show_backface_culling: bool,
    pub show_rasterization: bool,
    pub show_quat_asm: bool,
    pub show_virtual_disk: bool,
    pub show_chiptune: bool,
    pub show_window_manager: bool,
    pub show_bios: bool,
    pub show_defrag: bool,
    pub show_quat_paint: bool,
    pub show_regedit: bool,
    pub show_antivirus: bool,
    pub show_bbs: bool,
    pub show_converter: bool,
    pub show_quat_net: bool,
    pub show_file_associations: bool,
    pub show_quat_script: bool,
    pub show_quat_compiz: bool,
    pub show_quat_audio: bool,
    pub show_quat_fs: bool,
    pub show_quat_wm: bool,
    pub show_quat_browser: bool,
    pub show_quat_bus: bool,
    pub show_quat_doom: bool,
    pub show_quat_mesh: bool,
    pub show_quat_mod: bool,
    pub show_quat_synth: bool,
    pub show_quat_royalties: bool,
    pub show_quat_store: bool,
    pub show_quat_ai: bool,
    pub show_particle: bool,
}

impl Default for QuatOSApp {
    fn default() -> Self {
        Self {
            engine: QuatEngine::default(),
            quat_task_manager_engine: QuatTaskManagerApp::default(),
            calculator_app: QuatCalculatorApp::default(),
            terminal_app: TerminalApp::default(),
            notepad_app: NotepadApp::default(),
            audio_player_app: AudioPlayerApp::default(),
            video_player_app: VideoPlayerApp::default(),
            file_manager_app: FileManagerApp::default(),
            media_studio_app: MediaStudioApp::default(),
            renderer_3d_app: Renderer3DApp::default(),
            games_app: GamesApp::default(),
            audio_visualizer_3d_app: AudioVisualizer3DApp::default(),
            quat_matrix_app: QuatMatrixApp::default(),
            backface_culling_app: BackfaceCullingApp::default(),
            rasterization_app: RasterizationApp::default(),
            quat_asm_app: QuatAsmApp::default(),
            virtual_disk_app: VirtualDiskApp::default(),
            chiptune_app: ChiptuneApp::default(),
            window_manager_app: WindowManagerApp::default(),
            bios_app: BiosApp::default(),
            defrag_app: DefragApp::default(),
            quat_paint_app: QuatPaintApp::default(),
            regedit_app: RegEditApp::default(),
            antivirus_app: AntivirusApp::default(),
            bbs_app: BbsApp::default(),
            converter_app: ConverterApp::default(),
            quat_net_app: QuatNetApp::default(),
            file_associations_app: FileAssociationsApp::default(),
            quat_script_app: QuatScriptApp::default(),
            quat_compiz_app: QuatCompizApp::default(),
            quat_audio_app: QuatAudioApp::default(),
            quat_fs_app: QuatFSApp::default(),
            quat_wm_app: QuatWMApp::default(),
            quat_browser_app: QuatBrowserApp::default(),
            quat_bus_app: QuatBusApp::default(),
            quat_doom_app: QuatDoomApp::default(),
            quat_mesh_app: QuatMeshApp::default(),
            quat_mod_app: QuatModApp::default(),
            quat_synth_app: QuatSynthApp::default(),
            quat_royalties_app: QuatRoyaltiesApp::default(),
            quat_store_app: QuatStoreApp::default(),
            quat_ai_app: QuatAiApp::default(),
            particle_app: ParticleApp::default(),
            show_quat_task_manager: false,
            show_calculator: false,
            show_terminal: false,
            show_notepad: false,
            show_audio_player: false,
            show_video_player: false,
            show_file_manager: false,
            show_media_studio: false,
            show_renderer_3d: false,
            show_games: false,
            show_audio_visualizer_3d: false,
            show_quat_matrix: false,
            show_backface_culling: false,
            show_rasterization: false,
            show_quat_asm: false,
            show_virtual_disk: false,
            show_chiptune: false,
            show_window_manager: false,
            show_bios: false,
            show_defrag: false,
            show_quat_paint: false,
            show_regedit: false,
            show_antivirus: false,
            show_bbs: false,
            show_converter: false,
            show_quat_net: false,
            show_file_associations: false,
            show_quat_script: false,
            show_quat_compiz: false,
            show_quat_audio: false,
            show_quat_fs: false,
            show_quat_wm: false,
            show_quat_browser: false,
            show_quat_bus: false,
            show_quat_doom: false,
            show_quat_mesh: false,
            show_quat_mod: false,
            show_quat_synth: false,
            show_quat_royalties: false,
            show_quat_store: false,
            show_quat_ai: false,
            show_particle: false,
        }
    }
}

impl eframe::App for QuatOSApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ctx.request_repaint();

        // Zasto hoce file a ne task pojma nemam 
        //Ako rade, sta? Bas nas briga 
        //Ne diramo ako radi

        if self.show_file_manager {
            self.quat_task_manager_engine.update_metrics();
            egui::Window::new("📊 Task Manager").open(&mut self.show_file_manager).default_size([650.0, 450.0]).show(ctx, |ui| {
                self.quat_task_manager_engine.ui(ui);
            });
        }

        if self.show_calculator {
            egui::Window::new("🧮 Kalkulator").open(&mut self.show_calculator).default_size([400.0, 350.0]).show(ctx, |ui| {
                self.calculator_app.ui(ui);
            });
        }

        if self.show_terminal {
            egui::Window::new("💻 Terminal").open(&mut self.show_terminal).default_size([550.0, 400.0]).show(ctx, |ui| {
                self.terminal_app.ui(ui);
            });
        }

        if self.show_notepad {
            egui::Window::new("📝 Notepad Pro").open(&mut self.show_notepad).default_size([600.0, 450.0]).show(ctx, |ui| {
                self.notepad_app.ui(ui);
            });
        }

        if self.show_audio_player {
            egui::Window::new("🎵 Audio Plejer").open(&mut self.show_audio_player).default_size([450.0, 300.0]).show(ctx, |ui| {
                self.audio_player_app.ui(ui);
            });
        }

        if self.show_video_player {
            egui::Window::new("🎬 Video Plejer").open(&mut self.show_video_player).default_size([550.0, 420.0]).show(ctx, |ui| {
                self.video_player_app.ui(ui);
            });
        }

        if self.show_file_manager {
            egui::Window::new("📂 File Manager").open(&mut self.show_file_manager).default_size([550.0, 400.0]).show(ctx, |ui| {
                self.file_manager_app.ui(ui);
            });
        }

        if self.show_media_studio {
            egui::Window::new("🎛️ Multimedijalni Studio").open(&mut self.show_media_studio).default_size([600.0, 480.0]).show(ctx, |ui| {
                self.media_studio_app.ui(ui);
            });
        }

        if self.show_renderer_3d {
            egui::Window::new("🧊 3D Kvantni Studio").open(&mut self.show_renderer_3d).default_size([500.0, 450.0]).show(ctx, |ui| {
                self.renderer_3d_app.ui(ui);
            });
        }

        if self.show_games {
            egui::Window::new("🕹️ Arkadni Centar").open(&mut self.show_games).default_size([420.0, 450.0]).show(ctx, |ui| {
                self.games_app.ui(ui);
            });
        }

        if self.show_audio_visualizer_3d {
            let normalized_bass = (self.media_studio_app.bass + 12.0) / 24.0 * 1.5;
            self.audio_visualizer_3d_app.bass = normalized_bass;
            self.audio_visualizer_3d_app.volume = self.media_studio_app.volume;

            egui::Window::new("🔊 3D Vizualizator (Sinkroniziran)").open(&mut self.show_audio_visualizer_3d).default_size([500.0, 450.0]).show(ctx, |ui| {
                self.audio_visualizer_3d_app.ui(ui);
            });
        }

        if self.show_quat_matrix {
            egui::Window::new("📐 Matrični Studio").open(&mut self.show_quat_matrix).default_size([480.0, 420.0]).show(ctx, |ui| {
                self.quat_matrix_app.ui(ui, &self.engine);
            });
        }

        if self.show_backface_culling {
            egui::Window::new("🕶️ Backface Culling Studio").open(&mut self.show_backface_culling).default_size([500.0, 450.0]).show(ctx, |ui| {
                self.backface_culling_app.ui(ui);
            });
        }

        if self.show_rasterization {
            egui::Window::new("🎨 Rasterizacija Poligona").open(&mut self.show_rasterization).default_size([500.0, 450.0]).show(ctx, |ui| {
                self.rasterization_app.ui(ui);
            });
        }

        if self.show_quat_asm {
            egui::Window::new("📜 Kvartarni Asembler").open(&mut self.show_quat_asm).default_size([520.0, 450.0]).show(ctx, |ui| {
                self.quat_asm_app.ui(ui, &mut self.engine);
            });
        }

        if self.show_virtual_disk {
            egui::Window::new("💾 Virtualni Disk").open(&mut self.show_virtual_disk).default_size([550.0, 430.0]).show(ctx, |ui| {
                self.virtual_disk_app.ui(ui);
            });
        }

        if self.show_chiptune {
            egui::Window::new("🎵 Chiptune Zvučni Čip").open(&mut self.show_chiptune).default_size([500.0, 450.0]).show(ctx, |ui| {
                self.chiptune_app.ui(ui);
            });
        }

        if self.show_window_manager {
            egui::Window::new("🪟 Window Manager").open(&mut self.show_window_manager).default_size([550.0, 460.0]).show(ctx, |ui| {
                self.window_manager_app.ui(ui);
            });
        }

        if self.show_bios {
            let mut boot_to_os = false;
            egui::Window::new("🖥️ Kvartarni BIOS").open(&mut self.show_bios).default_size([520.0, 380.0]).show(ctx, |ui| {
                self.bios_app.ui(ui, &mut boot_to_os);
            });
            if boot_to_os {
                self.show_bios = false;
            }
        }

        if self.show_defrag {
            egui::Window::new("🧩 Quat-Defrag").open(&mut self.show_defrag).default_size([500.0, 420.0]).show(ctx, |ui| {
                self.defrag_app.ui(ui);
            });
        }

        if self.show_quat_paint {
            egui::Window::new("🎨 QuatPaint").open(&mut self.show_quat_paint).default_size([400.0, 420.0]).show(ctx, |ui| {
                self.quat_paint_app.ui(ui);
            });
        }

        if self.show_regedit {
            egui::Window::new("🛠️ Quat-RegEdit").open(&mut self.show_regedit).default_size([550.0, 420.0]).show(ctx, |ui| {
                self.regedit_app.ui(ui);
            });
        }

        if self.show_antivirus {
            egui::Window::new("🛡️ Quat-Guard").open(&mut self.show_antivirus).default_size([520.0, 420.0]).show(ctx, |ui| {
                self.antivirus_app.ui(ui);
            });
        }

        if self.show_bbs {
            egui::Window::new("📞 Quat-BBS").open(&mut self.show_bbs).default_size([520.0, 420.0]).show(ctx, |ui| {
                self.bbs_app.ui(ui);
            });
        }

        if self.show_converter {
            egui::Window::new("🔄 Kvartarni Konverter").open(&mut self.show_converter).default_size([480.0, 380.0]).show(ctx, |ui| {
                self.converter_app.ui(ui);
            });
        }

        if self.show_quat_net {
            egui::Window::new("🌐 Quat-Net").open(&mut self.show_quat_net).default_size([600.0, 480.0]).show(ctx, |ui| {
               self.quat_net_app.ui(ui);
           });
        }

        if self.show_file_associations {
           egui::Window::new("🔗 Povezivanje Datoteka").open(&mut self.show_file_associations).default_size([520.0, 420.0]).show(ctx, |ui| {
               self.file_associations_app.ui(ui);
           });
        }  
        
        if self.show_quat_script {
           egui::Window::new("📜 Quat-Script").open(&mut self.show_quat_script).default_size([680.0, 480.0]).show(ctx, |ui| {
               self.quat_script_app.ui(ui);
           });
        }

        if self.show_quat_compiz {
           egui::Window::new("🧊 Kvartarni Compiz").open(&mut self.show_quat_compiz).default_size([540.0, 480.0]).show(ctx, |ui| {
               self.quat_compiz_app.ui(ui);
           });
        }

        if self.show_quat_audio {
           egui::Window::new("🔊 Quat-Audio").open(&mut self.show_quat_audio).default_size([500.0, 380.0]).show(ctx, |ui| {
               self.quat_audio_app.ui(ui);
           });
        }

        if self.show_quat_fs {
            egui::Window::new("💾 Quat-FS (Perzistentni Disk)").open(&mut self.show_quat_fs).default_size([650.0, 450.0]).show(ctx, |ui| {
                 self.quat_fs_app.ui(ui);
           });
        }

        if self.show_quat_wm {
            egui::Window::new("🪟 Kvartarni Window Manager").open(&mut self.show_quat_wm).default_size([580.0, 480.0]).show(ctx, |ui| {
                 self.quat_wm_app.ui(ui);
           });
        }

        if self.show_quat_browser {
            egui::Window::new("🌐 Quat-Web Browser").open(&mut self.show_quat_browser).default_size([620.0, 480.0]).show(ctx, |ui| {
                self.quat_browser_app.ui(ui);
           });
        }  

        if self.show_quat_bus {
            egui::Window::new("🚌 Quat-Bus IPC").open(&mut self.show_quat_bus).default_size([580.0, 460.0]).show(ctx, |ui| {
                    self.quat_bus_app.ui(ui);
           });
        }

        if self.show_quat_doom {
            egui::Window::new("💀 Quat-DOOM 3D").open(&mut self.show_quat_doom).default_size([560.0, 460.0]).show(ctx, |ui| {
               self.quat_doom_app.update(ui);
          });
        }

        if self.show_quat_mesh {
            egui::Window::new("📡 Quat-Mesh Chat").open(&mut self.show_quat_mesh).default_size([540.0, 420.0]).show(ctx, |ui| {
               self.quat_mesh_app.ui(ui);
          });
        }

        if self.show_quat_mod {
            egui::Window::new("🧩 Quat-Mod System").open(&mut self.show_quat_mod).default_size([580.0, 440.0]).show(ctx, |ui| {
                self.quat_mod_app.ui(ui);
          });
        }

        if self.show_quat_synth {
            egui::Window::new("🎵 Quat-Synth & Tracker").open(&mut self.show_quat_synth).default_size([580.0, 420.0]).show(ctx, |ui| {
             self.quat_synth_app.ui(ui);
         });
        }

        if self.show_quat_royalties {
            egui::Window::new("💃 Quat-Royalties").open(&mut self.show_quat_royalties).default_size([580.0, 420.0]).show(ctx, |ui| {
             self.quat_royalties_app.ui(ui);
         });
        }

        if self.show_quat_store {
            egui::Window::new("🛒 Quat-Store").open(&mut self.show_quat_store).default_size([580.0, 420.0]).show(ctx, |ui| {
             self.quat_store_app.ui(ui);
         });
        }

        if self.show_quat_ai {
            egui::Window::new("🧠 Quat-Ai").open(&mut self.show_quat_ai).default_size([580.0, 420.0]).show(ctx, |ui| {
             self.quat_ai_app.ui(ui);
         });
        }

        if self.show_particle {
            egui::Window::new("⚛️ Particle").open(&mut self.show_particle).default_size([580.0, 420.0]).show(ctx, |ui| {
             self.particle_app.ui(ui);
         });
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("🖥️ Kvartarni OS (Baza 4)");
            ui.separator();

            ui.label("Glavni radni prostor. Pokrenite aplikacije:");
            ui.add_space(10.0);

           ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = egui::vec2(8.0, 8.0);
                if ui.button("📊\nTask Man").clicked() { self.show_file_manager = !self.show_file_manager; }
                ui.add_space(2.0);
                if ui.button("🧮\nKalkulator").clicked() { self.show_calculator = !self.show_calculator; }
                ui.add_space(2.0);
                if ui.button("💻\nTerminal").clicked() { self.show_terminal = !self.show_terminal; }
                ui.add_space(2.0);
                if ui.button("📝\nNotepad").clicked() { self.show_notepad = !self.show_notepad; }
                ui.add_space(2.0);
                if ui.button("🎵\nAudio").clicked() { self.show_audio_player = !self.show_audio_player; }
                ui.add_space(2.0);
                if ui.button("🎬\nVideo").clicked() { self.show_video_player = !self.show_video_player; }
                ui.add_space(2.0);
                if ui.button("📂\nFiles").clicked() { self.show_file_manager = !self.show_file_manager; }
                ui.add_space(2.0);
                if ui.button("🎛️\nStudio").clicked() { self.show_media_studio = !self.show_media_studio; }
                ui.add_space(2.0);
                if ui.button("🧊\n3D Render").clicked() { self.show_renderer_3d = !self.show_renderer_3d; }
                ui.add_space(2.0);
                if ui.button("🕹️\nIgrice").clicked() { self.show_games = !self.show_games; }
                ui.add_space(2.0);
                if ui.button("🔊\nVizualizator").clicked() { self.show_audio_visualizer_3d = !self.show_audio_visualizer_3d; }
                ui.add_space(2.0);
                if ui.button("📐\nMatrice").clicked() { self.show_quat_matrix = !self.show_quat_matrix; }
                ui.add_space(2.0);
                if ui.button("🕶️\nCulling").clicked() { self.show_backface_culling = !self.show_backface_culling; }
                ui.add_space(2.0);
                if ui.button("🎨\nRaster").clicked() { self.show_rasterization = !self.show_rasterization; }
                ui.add_space(2.0);
                if ui.button("📜\nAsm").clicked() { self.show_quat_asm = !self.show_quat_asm; }
                ui.add_space(2.0);
                if ui.button("💾\nDisk").clicked() { self.show_virtual_disk = !self.show_virtual_disk; }
                ui.add_space(2.0);
                if ui.button("🎶\nChiptune").clicked() { self.show_chiptune = !self.show_chiptune; }
                ui.add_space(2.0);
                if ui.button("🪟\nWinMan").clicked() { self.show_window_manager = !self.show_window_manager; }
                ui.add_space(2.0);
                if ui.button("🖥️\nBIOS").clicked() { self.show_bios = !self.show_bios; }
                ui.add_space(2.0);
                if ui.button("🧩\nDefrag").clicked() { self.show_defrag = !self.show_defrag; }
                ui.add_space(2.0);
                if ui.button("🎨\nPaint").clicked() { self.show_quat_paint = !self.show_quat_paint; }
                ui.add_space(2.0);
                if ui.button("🛠️\nRegEdit").clicked() { self.show_regedit = !self.show_regedit; }
                ui.add_space(2.0);
                if ui.button("🛡️\nGuard").clicked() { self.show_antivirus = !self.show_antivirus; }
                ui.add_space(2.0);
                if ui.button("📞\nBBS").clicked() { self.show_bbs = !self.show_bbs; }
                ui.add_space(2.0);
                if ui.button("🔄\nKonverter").clicked() { self.show_converter = !self.show_converter; }
                ui.add_space(2.0);
                if ui.button("🌐\nQuat-Net").clicked() { self.show_quat_net = !self.show_quat_net; }
                ui.add_space(2.0);
                if ui.button("🔗\nAssoc").clicked() { self.show_file_associations = !self.show_file_associations; }
                ui.add_space(2.0);
                if ui.button("📜\nScript").clicked() { self.show_quat_script = !self.show_quat_script; }
                ui.add_space(2.0);
                if ui.button("🧊\nCompiz").clicked() { self.show_quat_compiz = !self.show_quat_compiz; }
                ui.add_space(2.0);
                if ui.button("🔊\nAudio").clicked() { self.show_quat_audio = !self.show_quat_audio; }
                ui.add_space(2.0);
                if ui.button("💾\nQuat-FS").clicked() { self.show_quat_fs = !self.show_quat_fs; }
                ui.add_space(2.0);
                if ui.button("🪟\nWM").clicked() { self.show_quat_wm = !self.show_quat_wm; }
                ui.add_space(2.0);
                if ui.button("🌐\nBrowser").clicked() { self.show_quat_browser = !self.show_quat_browser; }
                ui.add_space(2.0);
                if ui.button("🚌\nQuat-Bus").clicked() { self.show_quat_bus = !self.show_quat_bus; }
                ui.add_space(2.0);
                if ui.button("💀\nDOOM").clicked() { self.show_quat_doom = !self.show_quat_doom; }
                ui.add_space(2.0);
                if ui.button("💬\nQuat-Mesh").clicked() { self.show_quat_mesh = !self.show_quat_mesh; }
                ui.add_space(2.0);
                if ui.button("🧩\nModuli").clicked() { self.show_quat_mod = !self.show_quat_mod; }
                ui.add_space(2.0);
                if ui.button("🎵\nSynth").clicked() { self.show_quat_synth = !self.show_quat_synth; }
                ui.add_space(2.0);
                if ui.button("💃\nQuat-Royalties").clicked() { self.show_quat_royalties = !self.show_quat_royalties; }
                ui.add_space(2.0);
                if ui.button("🛒\nQuat_Store").clicked() { self.show_quat_store = !self.show_quat_store; }
                ui.add_space(2.0);
                if ui.button("🧠\nQuat_Ai").clicked() { self.show_quat_ai = !self.show_quat_ai; }
                ui.add_space(2.0);
                if ui.button("⚛️\nParticle").clicked() { self.show_particle = !self.show_particle; }
            });

            ui.add_space(20.0);
            ui.separator();
            ui.heading("Kvartarni Registri OS-a:");
            ui.label(format!("Trenutni ciklus OS-a: {}", self.engine.cycle_count));
            
            if ui.button("Izvrši OS Ciklus (Clock Tick)").clicked() {
                self.engine.tick();
            }

            ui.add_space(10.0);

            ui.horizontal(|ui| {
                for (i, reg) in self.engine.registers.iter_mut().enumerate() {
                    ui.group(|ui| {
                        ui.vertical(|ui| {
                            ui.label(format!("Registar {}", i));
                            let text = format!("{:?} ({})", reg, reg.as_bits());
                            if ui.button(text).clicked() {
                                *reg = reg.next();
                            }
                        });
                    });
                }
            });
        });
    }
}

fn main() -> Result<(), eframe::Error> {
    let options = eframe::NativeOptions::default();
    eframe::run_native(
        "Kvartarni OS",
        options,
        Box::new(|_cc| Ok(Box::new(QuatOSApp::default()))),
    )
}

//Jel ti se srednji prst umorio od rotiranja tockica?
//Mislim da je vreme da odmoris od programiranja i skuvas kafu 