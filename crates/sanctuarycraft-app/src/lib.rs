#![forbid(unsafe_code)]

use std::path::PathBuf;

use egui::{Color32, RichText, ScrollArea, Ui};

use sanctuarycraft_core::bus::{Command, dispatch};
use sanctuarycraft_core::envelope::HandoffEnvelope;
use sanctuarycraft_core::model::{
    ExportStagingRecord, ExportStatus, MemoryRecord, MutationRecord, PrivacyTier, RecallQuery,
};
use sanctuarycraft_core::store::SanctuaryStore;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveTab {
    Vault,
    EgressQueue,
    Envelopes,
    Mutations,
}

#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub text_primary: Color32,
    pub text_muted: Color32,
    pub accent: Color32,
    pub danger: Color32,
    pub warn: Color32,
    pub ok: Color32,
}

impl Palette {
    pub fn for_theme(dark: bool) -> Self {
        if dark {
            Self {
                text_primary: Color32::from_rgb(235, 240, 248),
                text_muted: Color32::from_rgb(165, 178, 198),
                accent: Color32::from_rgb(96, 165, 250),
                danger: Color32::from_rgb(248, 113, 113),
                warn: Color32::from_rgb(251, 191, 36),
                ok: Color32::from_rgb(74, 222, 128),
            }
        } else {
            Self {
                text_primary: Color32::from_rgb(17, 24, 39),
                text_muted: Color32::from_rgb(55, 65, 81),
                accent: Color32::from_rgb(29, 78, 216),
                danger: Color32::from_rgb(185, 28, 28),
                warn: Color32::from_rgb(161, 98, 7),
                ok: Color32::from_rgb(21, 128, 61),
            }
        }
    }
}

/// Embeddable Sanctuary Vault & Egress Diff Console widget for standalone or host Craft apps.
pub struct SanctuaryCraftView {
    store: SanctuaryStore,
    pub db_label: String,
    pub active_tab: ActiveTab,
    pub dark_mode: bool,
    pub zoom: f32,
    pub view_max_tier: PrivacyTier,
    pub include_tainted: bool,
    pub fts_query: String,
    pub memories: Vec<MemoryRecord>,
    pub exports: Vec<ExportStagingRecord>,
    pub envelopes: Vec<HandoffEnvelope>,
    pub mutations: Vec<MutationRecord>,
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
            dark_mode: true,
            zoom: 1.0,
            view_max_tier: PrivacyTier::PrivateSanctuary,
            include_tainted: true,
            fts_query: String::new(),
            memories: Vec::new(),
            exports: Vec::new(),
            envelopes: Vec::new(),
            mutations: Vec::new(),
            status_line: "Ready".to_string(),
        }
    }

    pub fn seed_demo(&mut self) {
        let val = dispatch(&mut self.store, Command::SeedDemo);
        let inserted = val.get("inserted").and_then(|v| v.as_u64()).unwrap_or(0);
        self.status_line = format!("Seeded {inserted} demo sanctuary memories");
        self.refresh();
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

    pub fn show(&mut self, ui: &mut Ui) {
        let pal = Palette::for_theme(self.dark_mode);
        let pending_count = self
            .exports
            .iter()
            .filter(|e| e.status == ExportStatus::Pending)
            .count();

        ui.horizontal_wrapped(|ui| {
            ui.selectable_value(&mut self.active_tab, ActiveTab::Vault, "Sanctuary Vault");
            ui.selectable_value(
                &mut self.active_tab,
                ActiveTab::EgressQueue,
                format!("Egress Diff Queue ({pending_count} pending)"),
            );
            ui.selectable_value(
                &mut self.active_tab,
                ActiveTab::Envelopes,
                format!("Handoff Envelopes ({})", self.envelopes.len()),
            );
            ui.selectable_value(
                &mut self.active_tab,
                ActiveTab::Mutations,
                "Mutation Ledger",
            );
            ui.separator();
            if ui.button("Refresh").clicked() {
                self.refresh();
            }
            if ui.button("Seed Demo").clicked() {
                self.seed_demo();
            }
            ui.separator();
            ui.label(
                RichText::new(format!("Zoom: {}%", (self.zoom * 100.0).round() as i32))
                    .color(pal.text_muted),
            );
        });
        ui.separator();

        match self.active_tab {
            ActiveTab::Vault => self.show_vault(ui, pal),
            ActiveTab::EgressQueue => self.show_egress(ui, pal),
            ActiveTab::Envelopes => self.show_envelopes(ui, pal),
            ActiveTab::Mutations => self.show_mutations(ui, pal),
        }

        ui.separator();
        ui.horizontal(|ui| {
            ui.label(RichText::new(&self.status_line).color(pal.text_muted));
            ui.separator();
            ui.label(RichText::new(format!("Vault: {}", self.db_label)).color(pal.text_muted));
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
                        ui.label(
                            RichText::new(&m.scope_path)
                                .strong()
                                .color(pal.text_primary),
                        );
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
    fn light_and_dark_palettes_maintain_high_contrast() {
        let light = Palette::for_theme(false);
        let dark = Palette::for_theme(true);
        let lsum = u16::from(light.text_primary.r())
            + u16::from(light.text_primary.g())
            + u16::from(light.text_primary.b());
        let dsum = u16::from(dark.text_primary.r())
            + u16::from(dark.text_primary.g())
            + u16::from(dark.text_primary.b());
        assert!(lsum < 150);
        assert!(dsum > 600);
    }
}
