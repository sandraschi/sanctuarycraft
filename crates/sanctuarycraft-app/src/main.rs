#![forbid(unsafe_code)]

use std::path::PathBuf;
use std::process::ExitCode;

use eframe::egui;
use sanctuarycraft_app::help::{HelpState, HelpTab};
use sanctuarycraft_app::skins::{Palette, SkinId};
use sanctuarycraft_app::{ActiveTab, RightPaneTab, SanctuaryCraftView};
use sanctuarycraft_core::default_db_path;
use sanctuarycraft_core::skills;

struct SanctuaryCraftApp {
    view: SanctuaryCraftView,
    help: HelpState,
}

impl eframe::App for SanctuaryCraftApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let (scroll_delta, ctrl_k, ctrl_j, ctrl_b, f1) = ctx.input(|i| {
            let scroll = if i.modifiers.ctrl {
                i.smooth_scroll_delta.y
            } else {
                0.0
            };
            (
                scroll,
                i.modifiers.ctrl && i.key_pressed(egui::Key::K),
                i.modifiers.ctrl && i.key_pressed(egui::Key::J),
                i.modifiers.ctrl && i.key_pressed(egui::Key::B),
                i.key_pressed(egui::Key::F1),
            )
        });
        if scroll_delta.abs() > 0.1 {
            let step = if scroll_delta > 0.0 {
                1.1_f32
            } else {
                1.0 / 1.1_f32
            };
            self.view.zoom = (self.view.zoom * step).clamp(0.75, 2.0);
        }
        if ctrl_k {
            self.help.show_palette = !self.help.show_palette;
        }
        if ctrl_j {
            self.view.show_right_sidebar = !self.view.show_right_sidebar;
            self.view.right_tab = RightPaneTab::AiChat;
        }
        if ctrl_b {
            self.view.show_tab_bar = !self.view.show_tab_bar;
        }
        if f1 {
            self.help.show_shortcuts = !self.help.show_shortcuts;
        }

        ctx.set_zoom_factor(self.view.zoom);
        Palette::apply_visuals(&ctx, self.view.skin);
        let pal = Palette::for_skin(self.view.skin);

        egui::Panel::top("menu_bar").show(ui, |ui| {
            egui::MenuBar::new().ui(ui, |ui| {
                ui.menu_button("File", |ui| {
                    if ui.button("Seed Demo Vault").clicked() {
                        self.view.seed_demo();
                        ui.close();
                    }
                    if ui.button("Export Atomic WAL Snapshot...").clicked() {
                        self.view.export_atomic_snapshot();
                        ui.close();
                    }
                    ui.separator();
                    if ui.button("Quit").clicked() {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                });
                ui.menu_button("Edit", |ui| {
                    if ui.button("Preferences / LLM Settings...").clicked() {
                        self.view.active_tab = ActiveTab::LlmSettings;
                        ui.close();
                    }
                });
                ui.menu_button("View", |ui| {
                    if ui
                        .checkbox(&mut self.view.show_left_sidebar, "Show Left Sidebar")
                        .clicked()
                    {
                        ui.close();
                    }
                    if ui
                        .checkbox(
                            &mut self.view.show_right_sidebar,
                            "Show Right Sidebar (Chat/Meta)",
                        )
                        .clicked()
                    {
                        ui.close();
                    }
                    if ui
                        .checkbox(&mut self.view.show_tab_bar, "Show Tab Bar (Ctrl+B)")
                        .clicked()
                    {
                        ui.close();
                    }
                    ui.separator();
                    ui.menu_button("Trade-Dress Skin", |ui| {
                        for skin in SkinId::ALL {
                            if ui
                                .selectable_label(self.view.skin == skin, skin.label())
                                .clicked()
                            {
                                self.view.skin = skin;
                                self.view.backdrop = skin.recommended_backdrop();
                                if !skin.is_light() {
                                    self.view.last_dark_skin = skin;
                                }
                                ui.close();
                            }
                        }
                    });
                    if ui.button("Reset Zoom (100%)").clicked() {
                        self.view.zoom = 1.0;
                        ui.close();
                    }
                });
                ui.menu_button("Commands", |ui| {
                    if ui.button("Refresh Vault").clicked() {
                        self.view.refresh();
                        ui.close();
                    }
                });
                ui.menu_button("Window", |ui| {
                    for (tab, label) in ActiveTab::ALL {
                        if ui
                            .selectable_label(self.view.active_tab == tab, label)
                            .clicked()
                        {
                            self.view.active_tab = tab;
                            ui.close();
                        }
                    }
                    ui.separator();
                    if ui.button("AI Chat Dock (Ctrl+J)").clicked() {
                        self.view.show_right_sidebar = true;
                        self.view.right_tab = RightPaneTab::AiChat;
                        ui.close();
                    }
                    if ui.button("Reset Panel Layout").clicked() {
                        self.view.show_left_sidebar = true;
                        self.view.show_right_sidebar = true;
                        self.view.show_tab_bar = true;
                        ui.close();
                    }
                });
                ui.menu_button("Help", |ui| {
                    if ui.button("Command Palette... (Ctrl+K)").clicked() {
                        self.help.show_palette = true;
                        ui.close();
                    }
                    if ui.button("Keyboard Shortcuts... (F1)").clicked() {
                        self.help.show_shortcuts = true;
                        ui.close();
                    }
                    ui.separator();
                    if ui.button("Getting Started...").clicked() {
                        self.help.open_tab(HelpTab::GetStarted);
                        ui.close();
                    }
                    if ui.button("Usage (GUI, CLI & MCP)...").clicked() {
                        self.help.open_tab(HelpTab::Usage);
                        ui.close();
                    }
                    if ui.button("Tips & Tricks...").clicked() {
                        self.help.open_tab(HelpTab::Tips);
                        ui.close();
                    }
                    if ui.button("Common Pitfalls & Safety...").clicked() {
                        self.help.open_tab(HelpTab::Safety);
                        ui.close();
                    }
                    if ui.button("Planned Extensions...").clicked() {
                        self.help.open_tab(HelpTab::Planned);
                        ui.close();
                    }
                    if ui.button("Bundled Skills...").clicked() {
                        self.help.open_tab(HelpTab::Skills);
                        ui.close();
                    }
                    if ui.button("Project Files & Docs...").clicked() {
                        self.help.open_tab(HelpTab::Docs);
                        ui.close();
                    }
                    ui.separator();
                    if ui.button("Licenses & Notices...").clicked() {
                        self.help.open_tab(HelpTab::Licenses);
                        ui.close();
                    }
                    if ui.button("About SanctuaryCraft").clicked() {
                        self.help.show_about = true;
                        ui.close();
                    }
                });
            });
        });

        if self.view.show_left_sidebar {
            egui::Panel::left("left_sidebar")
                .resizable(true)
                .default_size(210.0)
                .size_range(160.0..=380.0)
                .show(ui, |ui| {
                    self.view.show_left_sidebar(ui);
                });
        }
        if self.view.show_right_sidebar {
            egui::Panel::right("right_sidebar")
                .resizable(true)
                .default_size(340.0)
                .size_range(240.0..=640.0)
                .show(ui, |ui| {
                    self.view.show_right_sidebar(ui);
                });
        }

        egui::CentralPanel::default().show(ui, |ui| {
            let time_sec = ctx.input(|i| i.time as f32);
            sanctuarycraft_app::skins::paint_backdrop(
                ui.painter(),
                ui.max_rect(),
                pal,
                self.view.backdrop,
                time_sec,
            );
            self.view.show(ui);
        });

        let skills_text = skills::combined_skills_prompt();
        if let Some(cmd) = self.help.render_modals(
            &ctx,
            pal,
            "SanctuaryCraft",
            env!("CARGO_PKG_VERSION"),
            &skills_text,
        ) {
            match cmd {
                "seed_demo" => self.view.seed_demo(),
                "backup_snapshot" => self.view.export_atomic_snapshot(),
                "toggle_left" => self.view.show_left_sidebar = !self.view.show_left_sidebar,
                "toggle_right" => self.view.show_right_sidebar = !self.view.show_right_sidebar,
                "toggle_tabs" => self.view.show_tab_bar = !self.view.show_tab_bar,
                "cycle_skin" => self.view.cycle_skin(),
                "open_llm" => self.view.active_tab = ActiveTab::LlmSettings,
                _ => {}
            }
        }
    }
}

fn parse_args() -> (bool, Option<PathBuf>) {
    let mut smoke = false;
    let mut db_path: Option<PathBuf> = None;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--smoke" => smoke = true,
            "--db" => {
                if let Some(p) = args.next() {
                    db_path = Some(PathBuf::from(p));
                }
            }
            _ => {}
        }
    }
    (smoke, db_path)
}

fn main() -> ExitCode {
    let (smoke, db_override) = parse_args();
    if smoke {
        match SanctuaryCraftView::new_in_memory() {
            Ok(mut view) => {
                view.seed_demo();
                eprintln!(
                    "[sanctuarycraft] smoke ok: {} memories, {} exports, {} envelopes",
                    view.memories.len(),
                    view.exports.len(),
                    view.envelopes.len()
                );
                return ExitCode::SUCCESS;
            }
            Err(e) => {
                eprintln!("[sanctuarycraft] smoke failed: {e}");
                return ExitCode::FAILURE;
            }
        }
    }

    let db_path = db_override.unwrap_or_else(default_db_path);
    let view = match SanctuaryCraftView::from_db_path(db_path) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("[sanctuarycraft] open vault failed: {e}");
            return ExitCode::FAILURE;
        }
    };

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1360.0, 820.0])
            .with_title("SanctuaryCraft - Governed Memory Sanctuary"),
        ..Default::default()
    };

    match eframe::run_native(
        "SanctuaryCraft",
        options,
        Box::new(|_cc| {
            Ok(Box::new(SanctuaryCraftApp {
                view,
                help: HelpState::default(),
            }))
        }),
    ) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("[sanctuarycraft] eframe error: {e}");
            ExitCode::FAILURE
        }
    }
}
