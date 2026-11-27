use chrono::Utc;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::model::validate_ident;
use crate::{SanctuaryError, SanctuaryResult};

/// Default local signing context derived per-node (overridable via SANCTUARY_SIGNING_KEY).
fn signing_key_bytes() -> [u8; 32] {
    let seed = std::env::var("SANCTUARY_SIGNING_KEY")
        .unwrap_or_else(|_| "goliath-local-sanctuary-key-v1".to_string());
    *blake3::hash(seed.as_bytes()).as_bytes()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CapabilityScope {
    pub allowed_tools: Vec<String>,
    pub scope_paths: Vec<String>,
    pub budget_cap_micro_usd: u64,
    pub max_hops: u8,
}

impl CapabilityScope {
    pub fn validate(&self) -> SanctuaryResult<()> {
        if self.allowed_tools.is_empty() {
            return Err(SanctuaryError::InvalidInput(
                "capability scope must specify at least one allowed_tool".to_string(),
            ));
        }
        for tool in &self.allowed_tools {
            validate_ident("allowed_tool", tool)?;
        }
        for p in &self.scope_paths {
            validate_ident("scope_path", p)?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IssueEnvelopeInput {
    pub peer_node_id: String,
    pub issuer_actor: String,
    pub capability_scope: CapabilityScope,
    pub ttl_ms: i64,
    #[serde(default)]
    pub hop_count: u8,
    #[serde(default)]
    pub issued_at_ms: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HandoffEnvelope {
    pub envelope_id: String,
    pub direction: String,
    pub peer_node_id: String,
    pub issuer_actor: String,
    pub capability_scope: CapabilityScope,
    pub issued_at_ms: i64,
    pub ttl_ms: i64,
    pub expires_at_ms: i64,
    pub hop_count: u8,
    pub signature_digest: String,
    pub verification_status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VerificationOutcome {
    pub valid: bool,
    pub envelope_id: String,
    pub reason: String,
}

pub fn compute_envelope_signature(
    envelope_id: &str,
    peer_node_id: &str,
    issuer_actor: &str,
    scope_json: &str,
    issued_at_ms: i64,
    expires_at_ms: i64,
    hop_count: u8,
) -> String {
    let key = signing_key_bytes();
    let mut hasher = blake3::Hasher::new_keyed(&key);
    hasher.update(envelope_id.as_bytes());
    hasher.update(&[0x1f]);
    hasher.update(peer_node_id.as_bytes());
    hasher.update(&[0x1f]);
    hasher.update(issuer_actor.as_bytes());
    hasher.update(&[0x1f]);
    hasher.update(scope_json.as_bytes());
    hasher.update(&[0x1f]);
    hasher.update(&issued_at_ms.to_le_bytes());
    hasher.update(&expires_at_ms.to_le_bytes());
    hasher.update(&[hop_count]);
    hasher.finalize().to_hex().to_string()
}

pub fn build_signed_envelope(input: IssueEnvelopeInput) -> SanctuaryResult<HandoffEnvelope> {
    validate_ident("peer_node_id", &input.peer_node_id)?;
    validate_ident("issuer_actor", &input.issuer_actor)?;
    input.capability_scope.validate()?;

    if input.ttl_ms <= 0 || input.ttl_ms > 86_400_000 * 7 {
        return Err(SanctuaryError::InvalidInput(
            "ttl_ms must be between 1 ms and 7 days".to_string(),
        ));
    }
    if input.hop_count > input.capability_scope.max_hops {
        return Err(SanctuaryError::AccessDenied(format!(
            "hop_count ({}) exceeds max_hops ({}) - re-delegation forbidden",
            input.hop_count, input.capability_scope.max_hops
        )));
    }

    let envelope_id = Uuid::now_v7().to_string();
    let issued_at_ms = input
        .issued_at_ms
        .unwrap_or_else(|| Utc::now().timestamp_millis());
    let expires_at_ms = issued_at_ms.saturating_add(input.ttl_ms);
    let scope_json = serde_json::to_string(&input.capability_scope)?;
    let signature_digest = compute_envelope_signature(
        &envelope_id,
        &input.peer_node_id,
        &input.issuer_actor,
        &scope_json,
        issued_at_ms,
        expires_at_ms,
        input.hop_count,
    );

    Ok(HandoffEnvelope {
        envelope_id,
        direction: "outbound".to_string(),
        peer_node_id: input.peer_node_id,
        issuer_actor: input.issuer_actor,
        capability_scope: input.capability_scope,
        issued_at_ms,
        ttl_ms: input.ttl_ms,
        expires_at_ms,
        hop_count: input.hop_count,
        signature_digest,
        verification_status: "verified".to_string(),
    })
}

pub fn verify_envelope(env: &HandoffEnvelope, now_ms: i64) -> VerificationOutcome {
    if let Err(e) = env.capability_scope.validate() {
        return VerificationOutcome {
            valid: false,
            envelope_id: env.envelope_id.clone(),
            reason: format!("invalid capability scope: {e}"),
        };
    }
    if now_ms > env.expires_at_ms {
        return VerificationOutcome {
            valid: false,
            envelope_id: env.envelope_id.clone(),
            reason: "envelope expired (TTL exceeded)".to_string(),
        };
    }
    if env.hop_count > env.capability_scope.max_hops {
        return VerificationOutcome {
            valid: false,
            envelope_id: env.envelope_id.clone(),
            reason: format!(
                "hop_count ({}) exceeds max_hops ({})",
                env.hop_count, env.capability_scope.max_hops
            ),
        };
    }
    let scope_json = match serde_json::to_string(&env.capability_scope) {
        Ok(s) => s,
        Err(e) => {
            return VerificationOutcome {
                valid: false,
                envelope_id: env.envelope_id.clone(),
                reason: format!("scope serialization failed: {e}"),
            };
        }
    };
    let expected = compute_envelope_signature(
        &env.envelope_id,
        &env.peer_node_id,
        &env.issuer_actor,
        &scope_json,
        env.issued_at_ms,
        env.expires_at_ms,
        env.hop_count,
    );
    if expected != env.signature_digest {
        return VerificationOutcome {
            valid: false,
            envelope_id: env.envelope_id.clone(),
            reason: "signature_digest mismatch (tampered or wrong key)".to_string(),
        };
    }

    VerificationOutcome {
        valid: true,
        envelope_id: env.envelope_id.clone(),
        reason: "signature, TTL, and hop bounds verified".to_string(),
    }
}
