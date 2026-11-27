use serde::{Deserialize, Serialize};
use std::str::FromStr;

use crate::{MAX_CONTENT_BYTES, MAX_IDENT_LEN, SanctuaryError, SanctuaryResult};

/// Privacy tier with strict visibility rank:
/// ExportCandidate (0) < SwarmShared (1) < PrivateSanctuary (2).
/// A caller with `caller_max_tier` can only read rows whose rank <= caller_max_tier.rank().
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PrivacyTier {
    ExportCandidate,
    SwarmShared,
    PrivateSanctuary,
}

impl PrivacyTier {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::ExportCandidate => "export_candidate",
            Self::SwarmShared => "swarm_shared",
            Self::PrivateSanctuary => "private_sanctuary",
        }
    }

    pub fn rank(&self) -> u8 {
        match self {
            Self::ExportCandidate => 0,
            Self::SwarmShared => 1,
            Self::PrivateSanctuary => 2,
        }
    }

    pub fn visible_to(&self, caller_max_tier: Self) -> bool {
        self.rank() <= caller_max_tier.rank()
    }
}

impl FromStr for PrivacyTier {
    type Err = SanctuaryError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_ascii_lowercase().as_str() {
            "private_sanctuary" | "private" => Ok(Self::PrivateSanctuary),
            "swarm_shared" | "swarm" | "shared" => Ok(Self::SwarmShared),
            "export_candidate" | "export" => Ok(Self::ExportCandidate),
            other => Err(SanctuaryError::InvalidInput(format!(
                "unknown privacy tier '{other}' (expected private_sanctuary, swarm_shared, or export_candidate)"
            ))),
        }
    }
}

/// Trust/taint tier: UntrustedExternal (0) < RemotePeer (1) < LocalAgent (2) < HumanVerified (3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TrustTier {
    UntrustedExternal,
    RemotePeer,
    LocalAgent,
    HumanVerified,
}

impl TrustTier {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::UntrustedExternal => "untrusted_external",
            Self::RemotePeer => "remote_peer",
            Self::LocalAgent => "local_agent",
            Self::HumanVerified => "human_verified",
        }
    }

    /// Taint propagation rule: combining two sources always inherits the lower trust tier.
    pub fn combine(a: Self, b: Self) -> Self {
        std::cmp::min(a, b)
    }

    pub fn is_tainted(&self) -> bool {
        matches!(self, Self::UntrustedExternal | Self::RemotePeer)
    }
}

impl FromStr for TrustTier {
    type Err = SanctuaryError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_ascii_lowercase().as_str() {
            "human_verified" | "human" => Ok(Self::HumanVerified),
            "local_agent" | "local" => Ok(Self::LocalAgent),
            "remote_peer" | "remote" => Ok(Self::RemotePeer),
            "untrusted_external" | "untrusted" => Ok(Self::UntrustedExternal),
            other => Err(SanctuaryError::InvalidInput(format!(
                "unknown trust_tier '{other}'"
            ))),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExportStatus {
    Pending,
    Approved,
    Rejected,
}

impl ExportStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Approved => "approved",
            Self::Rejected => "rejected",
        }
    }
}

impl FromStr for ExportStatus {
    type Err = SanctuaryError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_ascii_lowercase().as_str() {
            "pending" => Ok(Self::Pending),
            "approved" => Ok(Self::Approved),
            "rejected" => Ok(Self::Rejected),
            other => Err(SanctuaryError::InvalidInput(format!(
                "unknown export status '{other}'"
            ))),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoreMemoryInput {
    pub tier: PrivacyTier,
    pub scope_path: String,
    pub content: String,
    pub source_actor: String,
    #[serde(default = "default_trust")]
    pub trust_tier: TrustTier,
    #[serde(default = "default_confidence")]
    pub confidence: f32,
    #[serde(default)]
    pub expires_at_ms: Option<i64>,
    #[serde(default)]
    pub parent_trust_tier: Option<TrustTier>,
}

fn default_trust() -> TrustTier {
    TrustTier::LocalAgent
}

fn default_confidence() -> f32 {
    0.8
}

impl StoreMemoryInput {
    pub fn validate(&self) -> SanctuaryResult<()> {
        validate_ident("scope_path", &self.scope_path)?;
        validate_ident("source_actor", &self.source_actor)?;
        if self.content.trim().is_empty() {
            return Err(SanctuaryError::InvalidInput(
                "content cannot be empty".to_string(),
            ));
        }
        if self.content.len() > MAX_CONTENT_BYTES {
            return Err(SanctuaryError::InvalidInput(format!(
                "content exceeds max size ({MAX_CONTENT_BYTES} bytes)"
            )));
        }
        if !(0.0..=1.0).contains(&self.confidence) {
            return Err(SanctuaryError::InvalidInput(
                "confidence must be between 0.0 and 1.0".to_string(),
            ));
        }
        Ok(())
    }

    pub fn effective_trust(&self) -> TrustTier {
        match self.parent_trust_tier {
            Some(parent) => TrustTier::combine(self.trust_tier, parent),
            None => self.trust_tier,
        }
    }
}

pub fn validate_ident(field: &str, val: &str) -> SanctuaryResult<()> {
    let t = val.trim();
    if t.is_empty() {
        return Err(SanctuaryError::InvalidInput(format!(
            "{field} cannot be empty"
        )));
    }
    if t.len() > MAX_IDENT_LEN {
        return Err(SanctuaryError::InvalidInput(format!(
            "{field} exceeds max length ({MAX_IDENT_LEN} bytes)"
        )));
    }
    Ok(())
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryRecord {
    pub seq: i64,
    pub memory_id: String,
    pub tier: PrivacyTier,
    pub scope_path: String,
    pub content: String,
    pub blake3_hash: String,
    pub trust_tier: TrustTier,
    pub confidence: f32,
    pub source_actor: String,
    pub created_at_ms: i64,
    pub expires_at_ms: Option<i64>,
    pub redacted_flag: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecallQuery {
    /// Maximum privacy tier the caller is permitted to read.
    #[serde(default = "default_caller_tier")]
    pub caller_max_tier: PrivacyTier,
    #[serde(default)]
    pub scope_prefix: Option<String>,
    #[serde(default)]
    pub fts_query: Option<String>,
    #[serde(default)]
    pub include_tainted: bool,
    #[serde(default)]
    pub include_redacted: bool,
    #[serde(default)]
    pub limit: Option<usize>,
}

fn default_caller_tier() -> PrivacyTier {
    PrivacyTier::SwarmShared
}

impl Default for RecallQuery {
    fn default() -> Self {
        Self {
            caller_max_tier: PrivacyTier::SwarmShared,
            scope_prefix: None,
            fts_query: None,
            include_tainted: false,
            include_redacted: false,
            limit: Some(100),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportProposalInput {
    pub memory_id: String,
    pub target_peer: String,
    pub proposed_diff: String,
    pub actor: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportStagingRecord {
    pub staging_id: String,
    pub memory_id: String,
    pub target_peer: String,
    pub proposed_diff: String,
    pub status: ExportStatus,
    pub proposer: String,
    pub reviewer: Option<String>,
    pub created_at_ms: i64,
    pub decided_at_ms: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MutationRecord {
    pub mutation_id: String,
    pub memory_id: String,
    pub action_type: String,
    pub previous_hash: String,
    pub new_hash: String,
    pub actor: String,
    pub reason: String,
    pub timestamp_ms: i64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn privacy_tier_visibility_matrix_is_strict() {
        assert!(PrivacyTier::ExportCandidate.visible_to(PrivacyTier::ExportCandidate));
        assert!(PrivacyTier::ExportCandidate.visible_to(PrivacyTier::SwarmShared));
        assert!(PrivacyTier::ExportCandidate.visible_to(PrivacyTier::PrivateSanctuary));
        assert!(!PrivacyTier::SwarmShared.visible_to(PrivacyTier::ExportCandidate));
        assert!(PrivacyTier::SwarmShared.visible_to(PrivacyTier::SwarmShared));
        assert!(!PrivacyTier::PrivateSanctuary.visible_to(PrivacyTier::SwarmShared));
        assert!(PrivacyTier::PrivateSanctuary.visible_to(PrivacyTier::PrivateSanctuary));
    }

    #[test]
    fn trust_tier_parsing_and_taint_classification() {
        assert_eq!(
            TrustTier::from_str("human").ok(),
            Some(TrustTier::HumanVerified)
        );
        assert_eq!(
            TrustTier::from_str("local_agent").ok(),
            Some(TrustTier::LocalAgent)
        );
        assert_eq!(
            TrustTier::from_str("remote_peer").ok(),
            Some(TrustTier::RemotePeer)
        );
        assert_eq!(
            TrustTier::from_str("untrusted").ok(),
            Some(TrustTier::UntrustedExternal)
        );
        assert!(TrustTier::from_str("mystery").is_err());
        assert!(!TrustTier::HumanVerified.is_tainted());
        assert!(!TrustTier::LocalAgent.is_tainted());
        assert!(TrustTier::RemotePeer.is_tainted());
        assert!(TrustTier::UntrustedExternal.is_tainted());
    }

    #[test]
    fn export_status_roundtrip() {
        assert_eq!(
            ExportStatus::from_str("pending").ok(),
            Some(ExportStatus::Pending)
        );
        assert_eq!(
            ExportStatus::from_str("approved").ok(),
            Some(ExportStatus::Approved)
        );
        assert_eq!(
            ExportStatus::from_str("rejected").ok(),
            Some(ExportStatus::Rejected)
        );
        assert!(ExportStatus::from_str("auto").is_err());
    }
}
