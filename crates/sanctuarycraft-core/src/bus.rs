use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::envelope::{HandoffEnvelope, IssueEnvelopeInput, verify_envelope};
use crate::model::{ExportProposalInput, RecallQuery, StoreMemoryInput};
use crate::store::SanctuaryStore;

pub const CMD_STORE_MEMORY: &str = "sanctuary_store_memory";
pub const CMD_RECALL: &str = "sanctuary_recall";
pub const CMD_REDACT_MEMORY: &str = "sanctuary_redact_memory";
pub const CMD_PROPOSE_EXPORT: &str = "sanctuary_propose_export";
pub const CMD_LIST_EXPORTS: &str = "sanctuary_list_exports";
pub const CMD_ISSUE_ENVELOPE: &str = "handoff_issue_envelope";
pub const CMD_VERIFY_RECEIPT: &str = "handoff_verify_receipt";
pub const CMD_SEED_DEMO: &str = "sanctuary_seed_demo";
pub const CMD_BACKUP_SNAPSHOT: &str = "sanctuary_backup_snapshot";
pub const CMD_SKILL_READ: &str = "sanctuary_skill_read";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "command", content = "args", rename_all = "snake_case")]
pub enum Command {
    StoreMemory(StoreMemoryInput),
    Recall(RecallQuery),
    RedactMemory {
        memory_id: String,
        actor: String,
        reason: String,
    },
    ProposeExport(ExportProposalInput),
    DecideExport {
        staging_id: String,
        approve: bool,
        reviewer: String,
        is_human: bool,
    },
    ListExports,
    IssueEnvelope(IssueEnvelopeInput),
    VerifyEnvelopeId {
        envelope_id: String,
    },
    VerifyEnvelopeObject {
        envelope: HandoffEnvelope,
        now_ms: i64,
    },
    SeedDemo,
    BackupSnapshot {
        dest_path: String,
    },
    SkillRead {
        name: Option<String>,
    },
}

pub fn dispatch(store: &mut SanctuaryStore, cmd: Command) -> Value {
    let result: Result<Value, String> = match cmd {
        Command::StoreMemory(inp) => store
            .store_memory(inp)
            .map_err(|e| e.to_string())
            .and_then(|v| serde_json::to_value(v).map_err(|e| e.to_string())),
        Command::Recall(q) => store
            .recall(&q)
            .map_err(|e| e.to_string())
            .and_then(|v| serde_json::to_value(v).map_err(|e| e.to_string())),
        Command::RedactMemory {
            memory_id,
            actor,
            reason,
        } => store
            .redact_memory(&memory_id, &actor, &reason)
            .map_err(|e| e.to_string())
            .and_then(|v| serde_json::to_value(v).map_err(|e| e.to_string())),
        Command::ProposeExport(inp) => store
            .propose_export(inp)
            .map_err(|e| e.to_string())
            .and_then(|v| serde_json::to_value(v).map_err(|e| e.to_string())),
        Command::DecideExport {
            staging_id,
            approve,
            reviewer,
            is_human,
        } => store
            .decide_export(&staging_id, approve, &reviewer, is_human)
            .map_err(|e| e.to_string())
            .and_then(|v| serde_json::to_value(v).map_err(|e| e.to_string())),
        Command::ListExports => store
            .list_exports()
            .map_err(|e| e.to_string())
            .and_then(|v| serde_json::to_value(v).map_err(|e| e.to_string())),
        Command::IssueEnvelope(inp) => store
            .issue_envelope(inp)
            .map_err(|e| e.to_string())
            .and_then(|v| serde_json::to_value(v).map_err(|e| e.to_string())),
        Command::VerifyEnvelopeId { envelope_id } => store
            .verify_stored_envelope(&envelope_id)
            .map_err(|e| e.to_string())
            .and_then(|v| serde_json::to_value(v).map_err(|e| e.to_string())),
        Command::VerifyEnvelopeObject { envelope, now_ms } => {
            serde_json::to_value(verify_envelope(&envelope, now_ms)).map_err(|e| e.to_string())
        }
        Command::SeedDemo => store
            .seed_demo()
            .map_err(|e| e.to_string())
            .map(|inserted| json!({ "inserted": inserted, "data_origin": "demo" })),
        Command::BackupSnapshot { dest_path } => store
            .backup_snapshot(std::path::Path::new(&dest_path))
            .map_err(|e| e.to_string())
            .map(|path| json!({ "snapshot_path": path, "method": "VACUUM INTO" })),
        Command::SkillRead { name } => match name {
            None => serde_json::to_value(crate::skills::list_skills()).map_err(|e| e.to_string()),
            Some(ref n) => match crate::skills::read_skill_by_name(n) {
                Some(body) => Ok(json!({ "name": n, "content": body })),
                None => Err(format!("unknown skill: {n}")),
            },
        },
    };

    match result {
        Ok(val) => val,
        Err(msg) => json!({ "error": msg }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::envelope::CapabilityScope;
    use crate::model::{ExportStatus, PrivacyTier, TrustTier};
    use crate::store::sanitize_fts_query;

    fn mem_store() -> SanctuaryStore {
        SanctuaryStore::open_in_memory()
            .ok()
            .unwrap_or_else(|| std::process::abort())
    }

    #[test]
    fn privacy_tier_isolation_blocks_private_from_swarm_caller() {
        let mut s = mem_store();
        let _ = s.seed_demo();

        let swarm_view = s
            .recall(&RecallQuery {
                caller_max_tier: PrivacyTier::SwarmShared,
                include_tainted: true,
                ..RecallQuery::default()
            })
            .unwrap_or_default();
        assert!(
            swarm_view
                .iter()
                .all(|m| m.tier != PrivacyTier::PrivateSanctuary)
        );
        assert_eq!(swarm_view.len(), 2);

        let priv_view = s
            .recall(&RecallQuery {
                caller_max_tier: PrivacyTier::PrivateSanctuary,
                include_tainted: true,
                ..RecallQuery::default()
            })
            .unwrap_or_default();
        assert_eq!(priv_view.len(), 3);
    }

    #[test]
    fn tainted_memories_excluded_by_default_and_taint_inherits_lowest() {
        assert_eq!(
            TrustTier::combine(TrustTier::HumanVerified, TrustTier::UntrustedExternal),
            TrustTier::UntrustedExternal
        );
        assert_eq!(
            TrustTier::combine(TrustTier::LocalAgent, TrustTier::RemotePeer),
            TrustTier::RemotePeer
        );

        let mut s = mem_store();
        let _ = s.seed_demo();
        let clean = s
            .recall(&RecallQuery {
                caller_max_tier: PrivacyTier::SwarmShared,
                include_tainted: false,
                ..RecallQuery::default()
            })
            .unwrap_or_default();
        assert_eq!(clean.len(), 1);
        assert_eq!(clean[0].scope_path, "fleet/standards/rust");
    }

    #[test]
    fn derived_memory_inherits_parent_untrusted_taint() {
        let mut s = mem_store();
        let rec = s
            .store_memory(StoreMemoryInput {
                tier: PrivacyTier::SwarmShared,
                scope_path: "summary/pr".to_string(),
                content: "Summary derived from external comment".to_string(),
                source_actor: "claude-opus".to_string(),
                trust_tier: TrustTier::LocalAgent,
                confidence: 0.9,
                expires_at_ms: None,
                parent_trust_tier: Some(TrustTier::UntrustedExternal),
            })
            .ok();
        assert!(rec.as_ref().is_some_and(
            |r| r.trust_tier == TrustTier::UntrustedExternal && r.trust_tier.is_tainted()
        ));
    }

    #[test]
    fn memory_mutations_are_append_only_via_sql_triggers() {
        let mut s = mem_store();
        let _ = s.seed_demo();
        assert!(
            s.exec_raw_for_test("UPDATE memory_mutations SET reason = 'hack'")
                .is_err()
        );
        assert!(s.exec_raw_for_test("DELETE FROM memory_mutations").is_err());
    }

    #[test]
    fn redaction_hides_memory_and_records_mutation() {
        let mut s = mem_store();
        let m = s
            .store_memory(StoreMemoryInput {
                tier: PrivacyTier::SwarmShared,
                scope_path: "test/secret".to_string(),
                content: "temporary token".to_string(),
                source_actor: "agent".to_string(),
                trust_tier: TrustTier::LocalAgent,
                confidence: 0.8,
                expires_at_ms: None,
                parent_trust_tier: None,
            })
            .ok();
        let mid = m.as_ref().map(|x| x.memory_id.clone()).unwrap_or_default();
        let mut_rec = s.redact_memory(&mid, "sandra", "expired secret").ok();
        assert!(mut_rec.as_ref().is_some_and(|r| r.action_type == "redact"));

        let visible = s.recall(&RecallQuery::default()).unwrap_or_default();
        assert!(visible.is_empty());
    }

    #[test]
    fn human_only_egress_blocks_autonomous_self_approval() {
        let mut s = mem_store();
        let _ = s.seed_demo();
        let exports = s.list_exports().unwrap_or_default();
        assert_eq!(exports.len(), 1);
        let sid = exports[0].staging_id.clone();

        // Agent self-approval MUST fail
        let denied = s.decide_export(&sid, true, "claude-opus", false);
        assert!(denied.is_err());

        // Human approval succeeds
        let approved = s.decide_export(&sid, true, "sandra", true).ok();
        assert!(
            approved
                .as_ref()
                .is_some_and(|r| r.status == ExportStatus::Approved)
        );
    }

    #[test]
    fn handoff_envelope_verifies_valid_and_rejects_tampered_expired_overhop() {
        let mut s = mem_store();
        let env = s
            .issue_envelope(IssueEnvelopeInput {
                peer_node_id: "peer-shenzhen".to_string(),
                issuer_actor: "sandra".to_string(),
                capability_scope: CapabilityScope {
                    allowed_tools: vec!["sanctuary_recall".to_string()],
                    scope_paths: vec!["fleet/".to_string()],
                    budget_cap_micro_usd: 10_000,
                    max_hops: 0,
                },
                ttl_ms: 60_000,
                hop_count: 0,
                issued_at_ms: Some(1_000_000),
            })
            .ok();
        let env = env.unwrap_or_else(|| std::process::abort());

        assert!(verify_envelope(&env, 1_010_000).valid);
        assert!(!verify_envelope(&env, 2_000_000).valid); // expired

        let mut tampered = env.clone();
        tampered.capability_scope.budget_cap_micro_usd = 999_999_999;
        assert!(!verify_envelope(&tampered, 1_010_000).valid);

        let mut overhop = env;
        overhop.hop_count = 1;
        assert!(!verify_envelope(&overhop, 1_010_000).valid);
    }

    #[test]
    fn issuing_envelope_with_overhop_or_empty_tools_fails() {
        let mut s = mem_store();
        let empty_tools = s.issue_envelope(IssueEnvelopeInput {
            peer_node_id: "peer".to_string(),
            issuer_actor: "sandra".to_string(),
            capability_scope: CapabilityScope {
                allowed_tools: vec![],
                scope_paths: vec![],
                budget_cap_micro_usd: 1000,
                max_hops: 0,
            },
            ttl_ms: 10_000,
            hop_count: 0,
            issued_at_ms: None,
        });
        assert!(empty_tools.is_err());

        let overhop = s.issue_envelope(IssueEnvelopeInput {
            peer_node_id: "peer".to_string(),
            issuer_actor: "sandra".to_string(),
            capability_scope: CapabilityScope {
                allowed_tools: vec!["tool".to_string()],
                scope_paths: vec![],
                budget_cap_micro_usd: 1000,
                max_hops: 0,
            },
            ttl_ms: 10_000,
            hop_count: 1,
            issued_at_ms: None,
        });
        assert!(overhop.is_err());
    }

    #[test]
    fn fts5_search_and_hostile_query_sanitization() {
        let mut s = mem_store();
        let _ = s.seed_demo();
        let found = s
            .recall(&RecallQuery {
                caller_max_tier: PrivacyTier::PrivateSanctuary,
                fts_query: Some("300W".to_string()),
                include_tainted: false,
                ..RecallQuery::default()
            })
            .unwrap_or_default();
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].scope_path, "goliath/hardware/thermal");

        let hostile = s.recall(&RecallQuery {
            caller_max_tier: PrivacyTier::PrivateSanctuary,
            fts_query: Some("\"unclosed OR NOT ::::".to_string()),
            ..RecallQuery::default()
        });
        assert!(hostile.is_ok());
        assert_eq!(sanitize_fts_query("  \"\" "), None);
    }

    #[test]
    fn scope_prefix_filtering_isolates_namespaces() {
        let mut s = mem_store();
        let _ = s.seed_demo();
        let hits = s
            .recall(&RecallQuery {
                caller_max_tier: PrivacyTier::PrivateSanctuary,
                scope_prefix: Some("fleet/".to_string()),
                ..RecallQuery::default()
            })
            .unwrap_or_default();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].scope_path, "fleet/standards/rust");
    }

    #[test]
    fn demo_seeder_is_idempotent() {
        let mut s = mem_store();
        assert_eq!(s.seed_demo().unwrap_or(0), 3);
        assert_eq!(s.seed_demo().unwrap_or(99), 0);
    }

    #[test]
    fn hostile_memory_inputs_rejected() {
        let mut s = mem_store();
        let bad_conf = s.store_memory(StoreMemoryInput {
            tier: PrivacyTier::SwarmShared,
            scope_path: "a/b".to_string(),
            content: "ok".to_string(),
            source_actor: "a".to_string(),
            trust_tier: TrustTier::LocalAgent,
            confidence: 1.5,
            expires_at_ms: None,
            parent_trust_tier: None,
        });
        assert!(bad_conf.is_err());

        let empty_content = s.store_memory(StoreMemoryInput {
            tier: PrivacyTier::SwarmShared,
            scope_path: "a/b".to_string(),
            content: "   ".to_string(),
            source_actor: "a".to_string(),
            trust_tier: TrustTier::LocalAgent,
            confidence: 0.5,
            expires_at_ms: None,
            parent_trust_tier: None,
        });
        assert!(empty_content.is_err());
    }

    #[test]
    fn hygiene_sweep_redacts_expired_and_duplicate_memories_preserving_audit() {
        let mut s = mem_store();
        let _ = s.store_memory(StoreMemoryInput {
            tier: PrivacyTier::SwarmShared,
            scope_path: "dup/scope".to_string(),
            content: "identical content".to_string(),
            source_actor: "a".to_string(),
            trust_tier: TrustTier::LocalAgent,
            confidence: 0.8,
            expires_at_ms: None,
            parent_trust_tier: None,
        });
        let _ = s.store_memory(StoreMemoryInput {
            tier: PrivacyTier::SwarmShared,
            scope_path: "dup/scope".to_string(),
            content: "identical content".to_string(),
            source_actor: "a".to_string(),
            trust_tier: TrustTier::LocalAgent,
            confidence: 0.8,
            expires_at_ms: None,
            parent_trust_tier: None,
        });
        let _ = s.store_memory(StoreMemoryInput {
            tier: PrivacyTier::SwarmShared,
            scope_path: "exp/scope".to_string(),
            content: "short-lived".to_string(),
            source_actor: "a".to_string(),
            trust_tier: TrustTier::LocalAgent,
            confidence: 0.5,
            expires_at_ms: Some(1_000),
            parent_trust_tier: None,
        });

        let (expired, deduped) = s.hygiene_sweep("sleepcraft:n1", 2_000).unwrap_or((0, 0));
        assert_eq!(expired, 1);
        assert_eq!(deduped, 1);
        assert_eq!(
            s.recall(&RecallQuery::default()).unwrap_or_default().len(),
            1
        );
    }

    #[test]
    fn dispatch_bus_encodes_errors_without_panicking() {
        let mut s = mem_store();
        let bad = dispatch(
            &mut s,
            Command::VerifyEnvelopeId {
                envelope_id: "nonexistent".to_string(),
            },
        );
        assert!(bad.get("error").is_some());
    }
}
