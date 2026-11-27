//! Standard 10-Item Help Center, Command Palette (Ctrl+K), and Keyboard Shortcuts (F1).

use egui::{Context, RichText, ScrollArea};

use crate::skins::Palette;

pub const HELP_MD: &str = include_str!("../../../HELP.md");
pub const PRD_MD: &str = include_str!("../../../docs/PRD.md");
pub const NOTICE_TXT: &str = include_str!("../../../NOTICE");
pub const ATTRIBUTION_MD: &str = include_str!("../../../ATTRIBUTION.md");

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum HelpTab {
    #[default]
    GetStarted,
    Usage,
    Tips,
    Safety,
    Planned,
    Skills,
    Docs,
    Licenses,
}

#[derive(Default)]
pub struct HelpState {
    pub show_help: bool,
    pub help_tab: HelpTab,
    pub show_palette: bool,
    pub palette_query: String,
    pub show_shortcuts: bool,
    pub show_about: bool,
}

impl HelpState {
    pub fn open_tab(&mut self, tab: HelpTab) {
        self.help_tab = tab;
        self.show_help = true;
    }

    pub fn render_modals(
        &mut self,
        ctx: &Context,
        pal: Palette,
        app_name: &str,
        version: &str,
        skills_text: &str,
    ) -> Option<&'static str> {
        let mut chosen_cmd: Option<&'static str> = None;

        if self.show_palette {
            egui::Window::new("Command Palette (Ctrl+K)")
                .open(&mut self.show_palette)
                .collapsible(false)
                .default_width(420.0)
                .show(ctx, |ui| {
                    ui.text_edit_singleline(&mut self.palette_query);
                    ui.separator();
                    let q = self.palette_query.to_ascii_lowercase();
                    let cmds = [
                        ("seed_demo", "Seed Demo Vault"),
                        (
                            "backup_snapshot",
                            "Export Atomic WAL Snapshot (VACUUM INTO)",
                        ),
                        ("toggle_left", "Toggle Left Sidebar"),
                        (
                            "toggle_right",
                            "Toggle Right AI Chat / Metadata Sidebar (Ctrl+J)",
                        ),
                        ("toggle_tabs", "Toggle Horizontal Tab Bar (Ctrl+B)"),
                        ("cycle_skin", "Cycle Trade-Dress Skin"),
                        ("open_llm", "Open LLM & Settings"),
                    ];
                    for (id, label) in cmds {
                        if (q.is_empty() || label.to_ascii_lowercase().contains(&q))
                            && ui.button(label).clicked()
                        {
                            chosen_cmd = Some(id);
                        }
                    }
                });
            if chosen_cmd.is_some() {
                self.show_palette = false;
            }
        }

        if self.show_shortcuts {
            egui::Window::new("Keyboard Shortcuts")
                .open(&mut self.show_shortcuts)
                .collapsible(false)
                .show(ctx, |ui| {
                    ui.label("Ctrl + K          : Command Palette");
                    ui.label("Ctrl + J          : Toggle Right AI Chat / Metadata Sidebar");
                    ui.label("Ctrl + B          : Toggle Horizontal Tab Bar");
                    ui.label("Ctrl + Wheel      : Zoom UI in/out");
                    ui.label("F1                : Keyboard Shortcuts");
                });
        }

        if self.show_help {
            egui::Window::new(format!("{app_name} Help & Docs"))
                .open(&mut self.show_help)
                .default_size([740.0, 520.0])
                .show(ctx, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.selectable_value(&mut self.help_tab, HelpTab::GetStarted, "Get Started");
                        ui.selectable_value(&mut self.help_tab, HelpTab::Usage, "Usage");
                        ui.selectable_value(&mut self.help_tab, HelpTab::Tips, "Tips & Tricks");
                        ui.selectable_value(
                            &mut self.help_tab,
                            HelpTab::Safety,
                            "Pitfalls & Safety",
                        );
                        ui.selectable_value(&mut self.help_tab, HelpTab::Planned, "Planned");
                        ui.selectable_value(&mut self.help_tab, HelpTab::Skills, "Bundled Skills");
                        ui.selectable_value(&mut self.help_tab, HelpTab::Docs, "PRD & Docs");
                        ui.selectable_value(&mut self.help_tab, HelpTab::Licenses, "Licenses");
                    });
                    ui.separator();
                    ScrollArea::vertical().show(ui, |ui| {
                        let body = match self.help_tab {
                            HelpTab::GetStarted
                            | HelpTab::Usage
                            | HelpTab::Tips
                            | HelpTab::Safety
                            | HelpTab::Planned => HELP_MD,
                            HelpTab::Skills => skills_text,
                            HelpTab::Docs => PRD_MD,
                            HelpTab::Licenses => ATTRIBUTION_MD,
                        };
                        ui.label(RichText::new(body).color(pal.text_primary));
                        if self.help_tab == HelpTab::Licenses {
                            ui.separator();
                            ui.label(RichText::new(NOTICE_TXT).color(pal.text_muted));
                        }
                    });
                });
        }

        if self.show_about {
            egui::Window::new(format!("About {app_name}"))
                .open(&mut self.show_about)
                .collapsible(false)
                .show(ctx, |ui| {
                    ui.heading(format!("{app_name} v{version}"));
                    ui.label("Pure-Rust Sovereign Craft Suite (#![forbid(unsafe_code)]).");
                    ui.label("License: MIT OR Apache-2.0");
                });
        }

        chosen_cmd
    }
}
