#![forbid(unsafe_code)]

pub mod help;
pub mod llm;
pub mod skins;

use std::path::PathBuf;

use egui::{RichText, ScrollArea, Ui};

use sanctuarycraft_core::bus::{Command, dispatch};
use sanctuarycraft_core::envelope::HandoffEnvelope;
use sanctuarycraft_core::model::{
    ExportStagingRecord, ExportStatus, MemoryRecord, MutationRecord, PrivacyTier, RecallQuery,
};
use sanctuarycraft_core::skills;
use sanctuarycraft_core::store::SanctuaryStore;

use crate::llm::{ChatPersonality, ChatSession, LlmProvider, default_models_for_provider};
use crate::skins::{BackdropStyle, Palette, SkinId};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveTab {
    Vault,
    EgressQueue,
    Envelopes,
    Mutations,
    LlmSettings,
}

impl ActiveTab {
    pub const ALL: [(Self, &'static str); 5] = [
        (Self::Vault, "Sanctuary Vault"),
        (Self::EgressQueue, "Egress Diff Queue"),
        (Self::Envelopes, "Handoff Envelopes"),
        (Self::Mutations, "Mutation Ledger"),
        (Self::LlmSettings, "LLM & Settings"),
    ];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RightPaneTab {
    AiChat,
    Metadata,
}

/// Embeddable Sanctuary Vault & Egress Diff Console widget for standalone or host Craft apps.
pub struct SanctuaryCraftView {
    store: SanctuaryStore,
    pub db_label: String,
    pub active_tab: ActiveTab,
    pub right_tab: RightPaneTab,
    pub skin: SkinId,
    pub backdrop: BackdropStyle,
    pub last_dark_skin: SkinId,
    pub show_left_sidebar: bool,
    pub show_right_sidebar: bool,
    pub show_tab_bar: bool,
    pub zoom: f32,
    pub view_max_tier: PrivacyTier,
    pub include_tainted: bool,
    pub fts_query: String,
    pub selected_memory: Option<MemoryRecord>,
    pub memories: Vec<MemoryRecord>,
    pub exports: Vec<ExportStagingRecord>,
    pub envelopes: Vec<HandoffEnvelope>,
    pub mutations: Vec<MutationRecord>,
    pub chat: ChatSession,
    pub status_line: String,
}

impl SanctuaryCraftView {
    pub fn from_db_path(path: PathBuf) -> Result<Self, String> {
        let label = path.display().to_string();
        let store = SanctuaryStore::open(&path).map_err(|e| format!("open vault: {e}"))?;
        let mut view = Self::new_with_store(store, label);
        view.refresh();
        Ok(view)
    }

    pub fn new_in_memory() -> Result<Self, String> {
        let store = SanctuaryStore::open_in_memory().map_err(|e| format!("memory vault: {e}"))?;
        let mut view = Self::new_with_store(store, ":memory:".to_string());
        view.refresh();
        Ok(view)
    }

    fn new_with_store(store: SanctuaryStore, db_label: String) -> Self {
        Self {
            store,
            db_label,
            active_tab: ActiveTab::Vault,
            right_tab: RightPaneTab::AiChat,
            skin: SkinId::BattleConsole,
            backdrop: SkinId::BattleConsole.recommended_backdrop(),
            last_dark_skin: SkinId::BattleConsole,
            show_left_sidebar: true,
            show_right_sidebar: true,
            show_tab_bar: true,
            zoom: 1.0,
            view_max_tier: PrivacyTier::PrivateSanctuary,
            include_tainted: true,
            fts_query: String::new(),
            selected_memory: None,
            memories: Vec::new(),
            exports: Vec::new(),
            envelopes: Vec::new(),
            mutations: Vec::new(),
            chat: ChatSession::new("SanctuaryCraft"),
            status_line: "Ready".to_string(),
        }
    }

    pub fn toggle_light_dark(&mut self) {
        if self.skin.is_light() {
            self.skin = self.last_dark_skin;
        } else {
            self.last_dark_skin = self.skin;
            self.skin = SkinId::DaylightStudio;
        }
    }

    pub fn cycle_skin(&mut self) {
        self.skin = self.skin.next();
        if !self.skin.is_light() {
            self.last_dark_skin = self.skin;
        }
    }

    pub fn seed_demo(&mut self) {
        let val = dispatch(&mut self.store, Command::SeedDemo);
        let inserted = val.get("inserted").and_then(|v| v.as_u64()).unwrap_or(0);
        self.status_line = format!("Seeded {inserted} demo sanctuary memories");
        self.refresh();
    }

    pub fn export_atomic_snapshot(&mut self) {
        let ts = chrono::Utc::now().format("%Y%m%d_%H%M%S");
        let dest = std::env::temp_dir().join(format!("sanctuarycraft-snapshot-{ts}.db"));
        match self.store.backup_snapshot(&dest) {
            Ok(p) => self.status_line = format!("Atomic WAL snapshot written: {p}"),
            Err(e) => self.status_line = format!("Snapshot failed: {e}"),
        }
    }

    pub fn refresh(&mut self) {
        let q = RecallQuery {
            caller_max_tier: self.view_max_tier,
            scope_prefix: None,
            fts_query: if self.fts_query.trim().is_empty() {
                None
            } else {
                Some(self.fts_query.clone())
            },
            include_tainted: self.include_tainted,
            include_redacted: false,
            limit: Some(500),
        };
        self.memories = self.store.recall(&q).unwrap_or_default();
        self.exports = self.store.list_exports().unwrap_or_default();
        self.envelopes = self.store.list_envelopes().unwrap_or_default();
        self.mutations = self.store.list_mutations(200).unwrap_or_default();
    }

    pub fn decide_export_human(&mut self, staging_id: &str, approve: bool) {
        match self
            .store
            .decide_export(staging_id, approve, "sandra", true)
        {
            Ok(rec) => {
                self.status_line = format!("Export {} -> {}", rec.staging_id, rec.status.as_str());
                self.refresh();
            }
            Err(e) => {
                self.status_line = format!("Export decision failed: {e}");
            }
        }
    }

    fn current_preprompt(&self) -> String {
        let live = serde_json::json!({
            "visible_memories": self.memories.len(),
            "pending_exports": self.exports.iter().filter(|e| e.status == ExportStatus::Pending).count(),
            "envelopes": self.envelopes.len(),
        })
        .to_string();
        let sel = self
            .selected_memory
            .as_ref()
            .and_then(|m| serde_json::to_string_pretty(m).ok())
            .unwrap_or_default();
        self.chat.build_preprompt(
            "SanctuaryCraft",
            &skills::combined_skills_prompt(),
            &live,
            &sel,
        )
    }

    pub fn show_left_sidebar(&mut self, ui: &mut Ui) {
        let pal = Palette::for_skin(self.skin);
        ui.heading(RichText::new("SanctuaryCraft").color(pal.accent));
        ui.label(RichText::new("Memory & Egress Vault").color(pal.text_muted));
        ui.separator();
        let pending = self
            .exports
            .iter()
            .filter(|e| e.status == ExportStatus::Pending)
            .count();
        for (tab, label) in ActiveTab::ALL {
            let text = if tab == ActiveTab::EgressQueue && pending > 0 {
                format!("{label} ({pending})")
            } else {
                label.to_string()
            };
            ui.selectable_value(&mut self.active_tab, tab, text);
        }
        ui.separator();
        ui.label(
            RichText::new("Quick Actions")
                .strong()
                .color(pal.text_muted),
        );
        if ui.button("Seed Demo").clicked() {
            self.seed_demo();
        }
        if ui.button("Atomic Snapshot").clicked() {
            self.export_atomic_snapshot();
        }
    }

    pub fn show_right_sidebar(&mut self, ui: &mut Ui) {
        let pal = Palette::for_skin(self.skin);
        self.chat.poll();

        ui.horizontal(|ui| {
            ui.selectable_value(
                &mut self.right_tab,
                RightPaneTab::AiChat,
                "AI Chat (Ctrl+J)",
            );
            ui.selectable_value(&mut self.right_tab, RightPaneTab::Metadata, "Metadata");
        });
        ui.separator();

        match self.right_tab {
            RightPaneTab::AiChat => {
                if !self
                    .chat
                    .settings
                    .provider
                    .is_local(&self.chat.settings.endpoint)
                {
                    ui.label(
                        RichText::new(format!("Cloud provider: {}", self.chat.settings.endpoint))
                            .strong()
                            .color(pal.warn),
                    );
                }
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        RichText::new(format!(
                            "{} / {}",
                            self.chat.settings.provider.label(),
                            self.chat.settings.model
                        ))
                        .color(pal.accent),
                    );
                    if ui.small_button("View Prompt").clicked() {
                        self.chat.show_prompt_modal = !self.chat.show_prompt_modal;
                    }
                    if ui.small_button("Clear").clicked() {
                        self.chat.messages.clear();
                    }
                });
                if self.chat.show_prompt_modal {
                    ui.group(|ui| {
                        ScrollArea::vertical().max_height(120.0).show(ui, |ui| {
                            ui.code(self.current_preprompt());
                        });
                    });
                }
                ui.horizontal_wrapped(|ui| {
                    egui::ComboBox::from_id_salt("sanc_chat_personality")
                        .selected_text(self.chat.settings.personality.label())
                        .width(148.0)
                        .show_ui(ui, |ui| {
                            for persona in ChatPersonality::ALL {
                                ui.selectable_value(
                                    &mut self.chat.settings.personality,
                                    persona,
                                    persona.label(),
                                );
                            }
                        });
                    if ui.small_button("Export .md").clicked() {
                        match self.chat.export_to_file("SanctuaryCraft", "SanctuaryCraft") {
                            Ok(p) => self.status_line = format!("Exported chat: {}", p.display()),
                            Err(e) => self.status_line = format!("Export failed: {e}"),
                        }
                    }
                    if ui.small_button("Copy MD").clicked() {
                        ui.ctx()
                            .copy_text(self.chat.export_markdown("SanctuaryCraft"));
                        self.status_line = "Copied chat Markdown to clipboard".to_string();
                    }
                });
                ui.separator();
                let mut copy_msg: Option<String> = None;
                let scroll_h = (ui.available_height() - 150.0).max(160.0);
                ScrollArea::vertical()
                    .id_salt("sanc_chat_scroll")
                    .max_height(scroll_h)
                    .stick_to_bottom(true)
                    .show(ui, |ui| {
                        if self.chat.messages.is_empty() {
                            ui.label(
                                RichText::new("Ask about privacy tiers, taint inheritance, or pending egress diffs.")
                                    .color(pal.text_muted),
                            );
                        }
                        for msg in &self.chat.messages {
                            let color = if msg.is_error {
                                pal.danger
                            } else if msg.role == "user" {
                                pal.accent
                            } else {
                                pal.text_primary
                            };
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(format!("{}:", msg.role))
                                        .strong()
                                        .color(color),
                                );
                                if msg.role == "assistant"
                                    && !msg.is_error
                                    && ui.small_button("Copy").clicked()
                                {
                                    copy_msg = Some(msg.content.clone());
                                }
                            });
                            ui.label(RichText::new(&msg.content).color(color));
                            ui.add_space(4.0);
                        }
                        if self.chat.busy {
                            ui.horizontal(|ui| {
                                ui.spinner();
                                ui.label(RichText::new("Querying LLM...").color(pal.warn));
                            });
                        }
                    });
                if let Some(txt) = copy_msg {
                    ui.ctx().copy_text(txt);
                }
                ui.separator();
                let resp = ui.add(
                    egui::TextEdit::multiline(&mut self.chat.draft)
                        .desired_rows(3)
                        .hint_text("Ask SanctuaryCraft (Ctrl+Enter to send)..."),
                );
                let ctrl_enter = resp.has_focus()
                    && ui
                        .ctx()
                        .input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::Enter));
                ui.horizontal(|ui| {
                    let can_send = !self.chat.busy && !self.chat.draft.trim().is_empty();
                    if ui
                        .add_enabled(can_send, egui::Button::new("Send"))
                        .clicked()
                        || (ctrl_enter && can_send)
                    {
                        let pre = self.current_preprompt();
                        self.chat.send(pre);
                    }
                    let can_retry =
                        !self.chat.busy && self.chat.messages.iter().any(|m| m.role == "user");
                    if ui
                        .add_enabled(can_retry, egui::Button::new("Retry"))
                        .clicked()
                    {
                        let pre = self.current_preprompt();
                        self.chat.retry_last(pre);
                    }
                    if ui.button("LLM Settings").clicked() {
                        self.active_tab = ActiveTab::LlmSettings;
                    }
                });
            }
            RightPaneTab::Metadata => {
                if let Some(ref m) = self.selected_memory {
                    ui.label(
                        RichText::new("Memory Provenance")
                            .strong()
                            .color(pal.accent),
                    );
                    ui.label(format!("ID: {}", m.memory_id));
                    ui.label(format!("Tier: {}", m.tier.as_str()));
                    ui.label(format!("Scope: {}", m.scope_path));
                    ui.label(format!("Trust: {}", m.trust_tier.as_str()));
                    ui.label(format!("Actor: {}", m.source_actor));
                    ui.label(format!("Confidence: {:.2}", m.confidence));
                    ui.label(
                        RichText::new(format!("BLAKE3: {}", m.blake3_hash)).color(pal.text_muted),
                    );
                    ui.separator();
                    ui.code(&m.content);
                } else {
                    ui.label(
                        RichText::new("Click a memory in the Vault to inspect provenance.")
                            .color(pal.text_muted),
                    );
                }
            }
        }
    }

    pub fn show(&mut self, ui: &mut Ui) {
        let pal = Palette::for_skin(self.skin);

        if self.show_tab_bar {
            ui.horizontal_wrapped(|ui| {
                for (tab, label) in ActiveTab::ALL {
                    ui.selectable_value(&mut self.active_tab, tab, label);
                }
                ui.separator();
                if ui.button(format!("Skin: {}", self.skin.label())).clicked() {
                    self.cycle_skin();
                }
                let mode_btn = if self.skin.is_light() {
                    "Dark"
                } else {
                    "Light"
                };
                if ui.button(mode_btn).clicked() {
                    self.toggle_light_dark();
                }
                if ui.button("Refresh").clicked() {
                    self.refresh();
                }
            });
            ui.separator();
        }

        match self.active_tab {
            ActiveTab::Vault => self.show_vault(ui, pal),
            ActiveTab::EgressQueue => self.show_egress(ui, pal),
            ActiveTab::Envelopes => self.show_envelopes(ui, pal),
            ActiveTab::Mutations => self.show_mutations(ui, pal),
            ActiveTab::LlmSettings => self.show_llm_settings(ui, pal),
        }

        ui.separator();
        ui.horizontal(|ui| {
            ui.label(RichText::new(&self.status_line).color(pal.text_muted));
            ui.separator();
            ui.label(RichText::new(format!("Vault: {}", self.db_label)).color(pal.text_muted));
            ui.separator();
            ui.label(
                RichText::new(format!("Zoom: {}%", (self.zoom * 100.0).round() as i32))
                    .color(pal.text_muted),
            );
        });
    }

    fn show_llm_settings(&mut self, ui: &mut Ui, pal: Palette) {
        ScrollArea::vertical().show(ui, |ui| {
            ui.heading("Appearance, Trade Dress & AI Chat Settings");
            ui.separator();
            ui.label(RichText::new("Studio Skin (9 DJCraft Presets)").strong());
            ui.horizontal_wrapped(|ui| {
                for skin in SkinId::ALL {
                    if ui
                        .selectable_label(self.skin == skin, skin.label())
                        .clicked()
                    {
                        self.skin = skin;
                        self.backdrop = skin.recommended_backdrop();
                        if !skin.is_light() {
                            self.last_dark_skin = skin;
                        }
                    }
                }
            });
            ui.add_space(4.0);
            ui.label(RichText::new("Backdrop Pattern (7 Procedural Patterns)").strong());
            ui.horizontal_wrapped(|ui| {
                for bg in BackdropStyle::ALL {
                    if ui
                        .selectable_label(self.backdrop == bg, bg.label())
                        .clicked()
                    {
                        self.backdrop = bg;
                    }
                }
            });
            ui.separator();
            ui.label(RichText::new("AI Chat Personality").strong());
            ui.horizontal_wrapped(|ui| {
                for persona in ChatPersonality::ALL {
                    if ui
                        .selectable_label(
                            self.chat.settings.personality == persona,
                            persona.label(),
                        )
                        .clicked()
                    {
                        self.chat.settings.personality = persona;
                    }
                }
            });
            ui.label(
                RichText::new(self.chat.settings.personality.prompt_directive())
                    .color(pal.text_muted),
            );
            ui.separator();
            ui.label(
                RichText::new("Local Ollama is default. API keys stay in environment variables.")
                    .color(pal.text_muted),
            );
            ui.horizontal(|ui| {
                ui.label("Provider:");
                if ui
                    .selectable_value(
                        &mut self.chat.settings.provider,
                        LlmProvider::Ollama,
                        "Ollama (Local)",
                    )
                    .clicked()
                {
                    self.chat.available_models =
                        default_models_for_provider(LlmProvider::Ollama, &self.chat.settings.model);
                }
                if ui
                    .selectable_value(
                        &mut self.chat.settings.provider,
                        LlmProvider::OpenAiCompatible,
                        "OpenAI-Compatible",
                    )
                    .clicked()
                {
                    self.chat.available_models = default_models_for_provider(
                        LlmProvider::OpenAiCompatible,
                        &self.chat.settings.model,
                    );
                }
            });
            ui.horizontal(|ui| {
                ui.label("Endpoint URL:");
                ui.text_edit_singleline(&mut self.chat.settings.endpoint);
            });
            ui.horizontal(|ui| {
                ui.label("Model Selector:");
                egui::ComboBox::from_id_salt("sanc_model_selector")
                    .selected_text(&self.chat.settings.model)
                    .width(240.0)
                    .show_ui(ui, |ui| {
                        for m in &self.chat.available_models {
                            ui.selectable_value(&mut self.chat.settings.model, m.clone(), m);
                        }
                    });
                if ui.button("Refresh Models").clicked() {
                    match self.chat.refresh_models() {
                        Ok(n) => self.status_line = format!("Loaded {n} models"),
                        Err(e) => self.status_line = e,
                    }
                }
            });
            ui.horizontal(|ui| {
                ui.label("Custom Model Override:");
                ui.text_edit_singleline(&mut self.chat.settings.model);
            });
            ui.horizontal(|ui| {
                ui.label("Temperature:");
                ui.add(egui::Slider::new(
                    &mut self.chat.settings.temperature,
                    0.0..=1.5,
                ));
            });
            ui.horizontal(|ui| {
                ui.label("Context (num_ctx):");
                ui.add(egui::DragValue::new(&mut self.chat.settings.num_ctx).range(2048..=131072));
            });
            ui.horizontal(|ui| {
                ui.label("API Key Env Var:");
                ui.text_edit_singleline(&mut self.chat.settings.api_key_env);
            });
            ui.label("Extra User Instructions:");
            ui.text_edit_multiline(&mut self.chat.settings.extra_instructions);
            if ui.button("Save LLM Settings").clicked() {
                match self.chat.settings.save("SanctuaryCraft") {
                    Ok(()) => self.status_line = "Saved LLM settings".to_string(),
                    Err(e) => self.status_line = format!("Save failed: {e}"),
                }
            }
        });
    }

    fn show_vault(&mut self, ui: &mut Ui, pal: Palette) {
        let mut changed = false;
        ui.horizontal_wrapped(|ui| {
            ui.label("Caller Tier View:");
            changed |= ui
                .selectable_value(
                    &mut self.view_max_tier,
                    PrivacyTier::PrivateSanctuary,
                    "private_sanctuary",
                )
                .changed();
            changed |= ui
                .selectable_value(
                    &mut self.view_max_tier,
                    PrivacyTier::SwarmShared,
                    "swarm_shared",
                )
                .changed();
            changed |= ui
                .selectable_value(
                    &mut self.view_max_tier,
                    PrivacyTier::ExportCandidate,
                    "export_candidate",
                )
                .changed();
            changed |= ui
                .checkbox(&mut self.include_tainted, "Show tainted")
                .changed();
            ui.label("FTS5:");
            changed |= ui.text_edit_singleline(&mut self.fts_query).changed();
        });
        if changed {
            self.refresh();
        }
        ui.separator();

        ScrollArea::vertical().show(ui, |ui| {
            if self.memories.is_empty() {
                ui.label(
                    RichText::new("No visible memories. Click 'Seed Demo' to populate.")
                        .color(pal.text_muted),
                );
            }
            let list = self.memories.clone();
            for m in list {
                ui.group(|ui| {
                    ui.horizontal_wrapped(|ui| {
                        let tier_color = match m.tier {
                            PrivacyTier::PrivateSanctuary => pal.danger,
                            PrivacyTier::SwarmShared => pal.accent,
                            PrivacyTier::ExportCandidate => pal.ok,
                        };
                        ui.label(
                            RichText::new(format!("[{}]", m.tier.as_str()))
                                .strong()
                                .color(tier_color),
                        );
                        if ui
                            .selectable_label(
                                self.selected_memory
                                    .as_ref()
                                    .is_some_and(|s| s.memory_id == m.memory_id),
                                RichText::new(&m.scope_path)
                                    .strong()
                                    .color(pal.text_primary),
                            )
                            .clicked()
                        {
                            self.selected_memory = Some(m.clone());
                            self.right_tab = RightPaneTab::Metadata;
                        }
                        let trust_color = if m.trust_tier.is_tainted() {
                            pal.warn
                        } else {
                            pal.ok
                        };
                        ui.label(
                            RichText::new(format!("trust={}", m.trust_tier.as_str()))
                                .color(trust_color),
                        );
                        ui.label(
                            RichText::new(format!("actor={}", m.source_actor))
                                .color(pal.text_muted),
                        );
                    });
                    ui.label(RichText::new(&m.content).color(pal.text_primary));
                });
            }
        });
    }

    fn show_egress(&mut self, ui: &mut Ui, pal: Palette) {
        let mut decision: Option<(String, bool)> = None;
        ScrollArea::vertical().show(ui, |ui| {
            if self.exports.is_empty() {
                ui.label(RichText::new("No staged exports.").color(pal.text_muted));
            }
            for e in &self.exports {
                ui.group(|ui| {
                    ui.horizontal_wrapped(|ui| {
                        let color = match e.status {
                            ExportStatus::Pending => pal.warn,
                            ExportStatus::Approved => pal.ok,
                            ExportStatus::Rejected => pal.danger,
                        };
                        ui.label(
                            RichText::new(format!("[{}]", e.status.as_str()))
                                .strong()
                                .color(color),
                        );
                        ui.label(
                            RichText::new(format!(
                                "peer={} | proposer={}",
                                e.target_peer, e.proposer
                            ))
                            .color(pal.text_primary),
                        );
                    });
                    ui.code(&e.proposed_diff);
                    if e.status == ExportStatus::Pending {
                        ui.horizontal(|ui| {
                            if ui.button("Approve Egress (Human)").clicked() {
                                decision = Some((e.staging_id.clone(), true));
                            }
                            if ui.button("Reject Egress").clicked() {
                                decision = Some((e.staging_id.clone(), false));
                            }
                        });
                    }
                });
            }
        });
        if let Some((sid, approve)) = decision {
            self.decide_export_human(&sid, approve);
        }
    }

    fn show_envelopes(&self, ui: &mut Ui, pal: Palette) {
        ScrollArea::vertical().show(ui, |ui| {
            if self.envelopes.is_empty() {
                ui.label(RichText::new("No handoff envelopes issued.").color(pal.text_muted));
            }
            for env in &self.envelopes {
                ui.group(|ui| {
                    ui.label(
                        RichText::new(format!(
                            "Envelope {} -> {} (hops {}/{}, budget {} uUSD)",
                            env.envelope_id,
                            env.peer_node_id,
                            env.hop_count,
                            env.capability_scope.max_hops,
                            env.capability_scope.budget_cap_micro_usd
                        ))
                        .strong()
                        .color(pal.text_primary),
                    );
                    ui.label(
                        RichText::new(format!(
                            "Allowed tools: {} | sig: {}",
                            env.capability_scope.allowed_tools.join(", "),
                            env.signature_digest.chars().take(20).collect::<String>()
                        ))
                        .color(pal.text_muted),
                    );
                });
            }
        });
    }

    fn show_mutations(&self, ui: &mut Ui, pal: Palette) {
        ScrollArea::vertical().show(ui, |ui| {
            for m in &self.mutations {
                ui.label(
                    RichText::new(format!(
                        "[{}] {} by {} ({})",
                        m.action_type, m.memory_id, m.actor, m.reason
                    ))
                    .color(pal.text_primary),
                );
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn app_view_in_process_parity_and_human_egress_approval() {
        let mut view = SanctuaryCraftView::new_in_memory()
            .ok()
            .unwrap_or_else(|| std::process::abort());
        view.seed_demo();
        assert_eq!(view.memories.len(), 3);
        assert_eq!(view.exports.len(), 1);
        assert_eq!(view.envelopes.len(), 1);

        let sid = view.exports[0].staging_id.clone();
        view.decide_export_human(&sid, true);
        assert_eq!(view.exports[0].status, ExportStatus::Approved);
    }

    #[test]
    fn all_nine_trade_dress_skins_maintain_high_contrast() {
        let light = Palette::for_skin(SkinId::DaylightStudio);
        let lsum = u16::from(light.text_primary.r())
            + u16::from(light.text_primary.g())
            + u16::from(light.text_primary.b());
        assert!(lsum < 150);
        for skin in SkinId::ALL {
            if !skin.is_light() {
                let p = Palette::for_skin(skin);
                let sum = u16::from(p.text_primary.r())
                    + u16::from(p.text_primary.g())
                    + u16::from(p.text_primary.b());
                assert!(sum > 600);
            }
        }
    }
}
