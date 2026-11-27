use std::io::{self, BufRead, Write};

use chrono::Utc;
use serde_json::{Value, json};

use sanctuarycraft_core::bus::{
    CMD_BACKUP_SNAPSHOT, CMD_ISSUE_ENVELOPE, CMD_LIST_EXPORTS, CMD_PROPOSE_EXPORT, CMD_RECALL,
    CMD_REDACT_MEMORY, CMD_SEED_DEMO, CMD_SKILL_READ, CMD_STORE_MEMORY, CMD_VERIFY_RECEIPT,
    Command, dispatch,
};
use sanctuarycraft_core::envelope::{HandoffEnvelope, IssueEnvelopeInput};
use sanctuarycraft_core::model::{ExportProposalInput, RecallQuery, StoreMemoryInput};
use sanctuarycraft_core::skills;
use sanctuarycraft_core::store::SanctuaryStore;

pub const MCP_PROTOCOL_VERSION: &str = "2026-07-28";

pub fn tools_list() -> Value {
    json!([
        {
            "name": CMD_STORE_MEMORY,
            "description": "Store a memory entry in the local sanctuary with explicit privacy tier, scope_path, trust_tier, and BLAKE3 provenance.",
            "inputSchema": {
                "type": "object",
                "required": ["tier", "scope_path", "content", "source_actor"],
                "properties": {
                    "tier": { "type": "string", "enum": ["private_sanctuary", "swarm_shared", "export_candidate"] },
                    "scope_path": { "type": "string" },
                    "content": { "type": "string" },
                    "source_actor": { "type": "string" },
                    "trust_tier": { "type": "string", "enum": ["human_verified", "local_agent", "remote_peer", "untrusted_external"] },
                    "parent_trust_tier": { "type": "string", "enum": ["human_verified", "local_agent", "remote_peer", "untrusted_external"] },
                    "confidence": { "type": "number", "minimum": 0, "maximum": 1 },
                    "expires_at_ms": { "type": "integer" }
                }
            }
        },
        {
            "name": CMD_RECALL,
            "description": "Recall memories bounded strictly by caller_max_tier, optional scope_prefix, taint filter, and FTS5 search.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "caller_max_tier": { "type": "string", "enum": ["private_sanctuary", "swarm_shared", "export_candidate"], "default": "swarm_shared" },
                    "scope_prefix": { "type": "string" },
                    "fts_query": { "type": "string" },
                    "include_tainted": { "type": "boolean", "default": false },
                    "include_redacted": { "type": "boolean", "default": false },
                    "limit": { "type": "integer", "minimum": 1, "maximum": 2000 }
                }
            }
        },
        {
            "name": CMD_REDACT_MEMORY,
            "description": "Redact a stale or poisoned memory entry while preserving the append-only mutation audit trail.",
            "inputSchema": {
                "type": "object",
                "required": ["memory_id", "actor", "reason"],
                "properties": {
                    "memory_id": { "type": "string" },
                    "actor": { "type": "string" },
                    "reason": { "type": "string" }
                }
            }
        },
        {
            "name": CMD_PROPOSE_EXPORT,
            "description": "Stage a sanitized diff for human review in export_staging before any context leaves local sanctuary scope.",
            "inputSchema": {
                "type": "object",
                "required": ["memory_id", "target_peer", "proposed_diff", "actor"],
                "properties": {
                    "memory_id": { "type": "string" },
                    "target_peer": { "type": "string" },
                    "proposed_diff": { "type": "string" },
                    "actor": { "type": "string" }
                }
            }
        },
        {
            "name": CMD_LIST_EXPORTS,
            "description": "List pending, approved, and rejected export staging records.",
            "inputSchema": { "type": "object", "properties": {} }
        },
        {
            "name": CMD_ISSUE_ENVELOPE,
            "description": "Issue a signed, capability-attenuated, TTL-bounded handoff envelope with explicit allowed_tools and max_hops.",
            "inputSchema": {
                "type": "object",
                "required": ["peer_node_id", "issuer_actor", "capability_scope", "ttl_ms"],
                "properties": {
                    "peer_node_id": { "type": "string" },
                    "issuer_actor": { "type": "string" },
                    "capability_scope": { "type": "object" },
                    "ttl_ms": { "type": "integer", "minimum": 1 },
                    "hop_count": { "type": "integer", "minimum": 0 }
                }
            }
        },
        {
            "name": CMD_VERIFY_RECEIPT,
            "description": "Verify a stored envelope by envelope_id or a full envelope JSON object against signature, TTL, and hop limits.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "envelope_id": { "type": "string" },
                    "envelope": { "type": "object" }
                }
            }
        },
        {
            "name": CMD_SEED_DEMO,
            "description": "Idempotently seed demo memories across all tiers, a tainted snippet, a pending export diff, and a signed handoff envelope.",
            "inputSchema": { "type": "object", "properties": {} }
        },
        {
            "name": CMD_BACKUP_SNAPSHOT,
            "description": "Export an atomic SQLite VACUUM INTO snapshot safe for LifeboatCraft backup.",
            "inputSchema": {
                "type": "object",
                "required": ["dest_path"],
                "properties": { "dest_path": { "type": "string" } }
            }
        },
        {
            "name": CMD_SKILL_READ,
            "description": "List bundled SanctuaryCraft skills or read a skill body.",
            "inputSchema": {
                "type": "object",
                "properties": { "name": { "type": "string" } }
            }
        }
    ])
}

pub fn call_tool(store: &mut SanctuaryStore, name: &str, args: Value) -> Value {
    match name {
        CMD_STORE_MEMORY | "sanctuary.store_memory" => {
            match serde_json::from_value::<StoreMemoryInput>(args) {
                Ok(inp) => dispatch(store, Command::StoreMemory(inp)),
                Err(e) => json!({ "error": format!("invalid store_memory args: {e}") }),
            }
        }
        CMD_RECALL | "sanctuary.recall" => match serde_json::from_value::<RecallQuery>(args) {
            Ok(q) => dispatch(store, Command::Recall(q)),
            Err(e) => json!({ "error": format!("invalid recall args: {e}") }),
        },
        CMD_REDACT_MEMORY | "sanctuary.redact_memory" => {
            let mid = args.get("memory_id").and_then(Value::as_str);
            let actor = args.get("actor").and_then(Value::as_str);
            let reason = args.get("reason").and_then(Value::as_str);
            match (mid, actor, reason) {
                (Some(m), Some(a), Some(r)) => dispatch(
                    store,
                    Command::RedactMemory {
                        memory_id: m.to_string(),
                        actor: a.to_string(),
                        reason: r.to_string(),
                    },
                ),
                _ => json!({ "error": "missing required args: memory_id, actor, reason" }),
            }
        }
        CMD_PROPOSE_EXPORT | "sanctuary.propose_export" => {
            match serde_json::from_value::<ExportProposalInput>(args) {
                Ok(inp) => dispatch(store, Command::ProposeExport(inp)),
                Err(e) => json!({ "error": format!("invalid propose_export args: {e}") }),
            }
        }
        CMD_LIST_EXPORTS | "sanctuary.list_exports" => dispatch(store, Command::ListExports),
        CMD_ISSUE_ENVELOPE | "handoff.issue_envelope" => {
            match serde_json::from_value::<IssueEnvelopeInput>(args) {
                Ok(inp) => dispatch(store, Command::IssueEnvelope(inp)),
                Err(e) => json!({ "error": format!("invalid issue_envelope args: {e}") }),
            }
        }
        CMD_VERIFY_RECEIPT | "handoff.verify_receipt" => {
            if let Some(id) = args.get("envelope_id").and_then(Value::as_str) {
                dispatch(
                    store,
                    Command::VerifyEnvelopeId {
                        envelope_id: id.to_string(),
                    },
                )
            } else if let Some(env_val) = args.get("envelope").cloned() {
                match serde_json::from_value::<HandoffEnvelope>(env_val) {
                    Ok(envelope) => dispatch(
                        store,
                        Command::VerifyEnvelopeObject {
                            envelope,
                            now_ms: Utc::now().timestamp_millis(),
                        },
                    ),
                    Err(e) => json!({ "error": format!("invalid envelope object: {e}") }),
                }
            } else {
                json!({ "error": "provide either envelope_id or envelope" })
            }
        }
        CMD_SEED_DEMO | "sanctuary.seed_demo" => dispatch(store, Command::SeedDemo),
        CMD_BACKUP_SNAPSHOT | "sanctuary.backup_snapshot" => {
            match args.get("dest_path").and_then(Value::as_str) {
                Some(p) => dispatch(
                    store,
                    Command::BackupSnapshot {
                        dest_path: p.to_string(),
                    },
                ),
                None => json!({ "error": "missing required argument: dest_path" }),
            }
        }
        CMD_SKILL_READ | "sanctuary.skill_read" => {
            let name = args
                .get("name")
                .and_then(Value::as_str)
                .map(ToString::to_string);
            dispatch(store, Command::SkillRead { name })
        }
        "sanctuary_decide_export" | "sanctuary.decide_export" => json!({
            "error": "access denied: sanctuary_decide_export is human-only (CLI/GUI) and blocked over MCP"
        }),
        other => json!({ "error": format!("unknown tool: {other}") }),
    }
}

pub fn handle_jsonrpc_request(store: &mut SanctuaryStore, req: &Value) -> Option<Value> {
    let id = req.get("id").cloned();
    let method = req.get("method").and_then(Value::as_str).unwrap_or("");
    if id.is_none() && method.starts_with("notifications/") {
        return None;
    }

    let id_val = id.unwrap_or(Value::Null);
    let resp = match method {
        "initialize" => json!({
            "jsonrpc": "2.0",
            "id": id_val,
            "result": {
                "protocolVersion": MCP_PROTOCOL_VERSION,
                "capabilities": {
                    "tools": {},
                    "resources": { "listChanged": false }
                },
                "serverInfo": {
                    "name": "sanctuarycraft-mcp",
                    "version": env!("CARGO_PKG_VERSION")
                }
            }
        }),
        "ping" => json!({ "jsonrpc": "2.0", "id": id_val, "result": {} }),
        "resources/list" => {
            let list: Vec<Value> = skills::list_skills()
                .into_iter()
                .map(|s| {
                    json!({
                        "uri": s.uri,
                        "name": s.name,
                        "description": s.description,
                        "mimeType": s.mime_type
                    })
                })
                .collect();
            json!({
                "jsonrpc": "2.0",
                "id": id_val,
                "result": { "resources": list }
            })
        }
        "resources/read" => {
            let uri = req
                .pointer("/params/uri")
                .and_then(Value::as_str)
                .unwrap_or("");
            match skills::read_skill_by_uri(uri) {
                Some(body) => json!({
                    "jsonrpc": "2.0",
                    "id": id_val,
                    "result": {
                        "contents": [{ "uri": uri, "mimeType": "text/markdown", "text": body }]
                    }
                }),
                None => json!({
                    "jsonrpc": "2.0",
                    "id": id_val,
                    "error": { "code": -32002, "message": format!("resource not found: {uri}") }
                }),
            }
        }
        "tools/list" => json!({
            "jsonrpc": "2.0",
            "id": id_val,
            "result": { "tools": tools_list() }
        }),
        "tools/call" => {
            let params = req.get("params").cloned().unwrap_or(Value::Null);
            let tool_name = params.get("name").and_then(Value::as_str).unwrap_or("");
            let args = params
                .get("arguments")
                .cloned()
                .unwrap_or_else(|| json!({}));
            let payload = call_tool(store, tool_name, args);
            let is_err = payload.get("error").is_some();
            let text = serde_json::to_string(&payload).unwrap_or_else(|_| "{}".to_string());
            json!({
                "jsonrpc": "2.0",
                "id": id_val,
                "result": {
                    "content": [{ "type": "text", "text": text }],
                    "isError": is_err
                }
            })
        }
        _ => json!({
            "jsonrpc": "2.0",
            "id": id_val,
            "error": { "code": -32601, "message": format!("method not found: {method}") }
        }),
    };
    Some(resp)
}

pub fn run_mcp_stdio(store: &mut SanctuaryStore) -> io::Result<()> {
    eprintln!(
        "[sanctuarycraft-mcp] MCP {} stdio server ready",
        MCP_PROTOCOL_VERSION
    );
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut out = io::BufWriter::new(stdout.lock());

    for line_res in stdin.lock().lines() {
        let line = line_res?;
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let parsed: Value = match serde_json::from_str(trimmed) {
            Ok(v) => v,
            Err(e) => {
                let err = json!({
                    "jsonrpc": "2.0",
                    "id": Value::Null,
                    "error": { "code": -32700, "message": format!("parse error: {e}") }
                });
                writeln!(out, "{err}")?;
                out.flush()?;
                continue;
            }
        };
        if let Some(resp) = handle_jsonrpc_request(store, &parsed) {
            writeln!(out, "{resp}")?;
            out.flush()?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mem_store() -> SanctuaryStore {
        SanctuaryStore::open_in_memory()
            .ok()
            .unwrap_or_else(|| std::process::abort())
    }

    #[test]
    fn mcp_handshake_and_tool_count() {
        let mut s = mem_store();
        let init = handle_jsonrpc_request(
            &mut s,
            &json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}),
        );
        assert!(init.as_ref().is_some_and(|r| {
            r.pointer("/result/protocolVersion").and_then(Value::as_str)
                == Some(MCP_PROTOCOL_VERSION)
        }));
        let list = handle_jsonrpc_request(
            &mut s,
            &json!({"jsonrpc":"2.0","id":2,"method":"tools/list"}),
        );
        let n = list
            .as_ref()
            .and_then(|r| r.pointer("/result/tools"))
            .and_then(Value::as_array)
            .map(Vec::len)
            .unwrap_or(0);
        assert_eq!(n, 10);
    }

    #[test]
    fn mcp_blocks_autonomous_export_self_approval() {
        let mut s = mem_store();
        let resp = handle_jsonrpc_request(
            &mut s,
            &json!({
                "jsonrpc": "2.0",
                "id": 3,
                "method": "tools/call",
                "params": { "name": "sanctuary_decide_export", "arguments": {} }
            }),
        );
        assert!(resp.as_ref().is_some_and(|r| {
            r.pointer("/result/isError").and_then(Value::as_bool) == Some(true)
        }));
    }

    #[test]
    fn mcp_seed_and_recall_enforce_tier_ceiling() {
        let mut s = mem_store();
        let _ = handle_jsonrpc_request(
            &mut s,
            &json!({
                "jsonrpc": "2.0",
                "id": 4,
                "method": "tools/call",
                "params": { "name": "sanctuary_seed_demo", "arguments": {} }
            }),
        );
        let rec = handle_jsonrpc_request(
            &mut s,
            &json!({
                "jsonrpc": "2.0",
                "id": 5,
                "method": "tools/call",
                "params": { "name": "sanctuary_recall", "arguments": { "caller_max_tier": "swarm_shared" } }
            }),
        );
        let txt = rec
            .as_ref()
            .and_then(|r| r.pointer("/result/content/0/text"))
            .and_then(Value::as_str)
            .unwrap_or("");
        assert!(txt.contains("fleet/standards/rust"));
        assert!(!txt.contains("goliath/hardware/thermal"));
    }

    #[test]
    fn mcp_notification_returns_none() {
        let mut s = mem_store();
        let resp = handle_jsonrpc_request(
            &mut s,
            &json!({"jsonrpc":"2.0","method":"notifications/initialized"}),
        );
        assert!(resp.is_none());
    }
}
