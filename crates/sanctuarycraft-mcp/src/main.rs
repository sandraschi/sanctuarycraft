#![forbid(unsafe_code)]

mod mcp;

use std::path::PathBuf;
use std::process::ExitCode;
use std::str::FromStr;

use clap::{Parser, Subcommand};

use sanctuarycraft_core::bus::{Command, dispatch};
use sanctuarycraft_core::default_db_path;
use sanctuarycraft_core::envelope::{CapabilityScope, IssueEnvelopeInput};
use sanctuarycraft_core::model::{
    ExportProposalInput, PrivacyTier, RecallQuery, StoreMemoryInput, TrustTier,
};
use sanctuarycraft_core::store::SanctuaryStore;

#[derive(Parser)]
#[command(
    name = "sanctuarycraft-mcp",
    version,
    about = "SanctuaryCraft CLI and MCP 2026-07-28 stdio server"
)]
struct Cli {
    #[arg(long, global = true)]
    db: Option<PathBuf>,

    #[arg(long, global = true, default_value_t = false)]
    json: bool,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Launch MCP 2026-07-28 stdio server
    Mcp,
    /// Seed demo sanctuary across all privacy tiers, tainted item, export diff, and signed envelope
    Demo,
    /// Store a memory entry
    Store {
        #[arg(long, default_value = "swarm_shared")]
        tier: String,
        #[arg(long)]
        scope: String,
        #[arg(long)]
        content: String,
        #[arg(long, default_value = "cli")]
        actor: String,
        #[arg(long, default_value = "local_agent")]
        trust: String,
    },
    /// Recall memories bounded by caller tier ceiling
    Recall {
        #[arg(long, default_value = "swarm_shared")]
        max_tier: String,
        #[arg(long)]
        scope_prefix: Option<String>,
        #[arg(long)]
        fts: Option<String>,
        #[arg(long, default_value_t = false)]
        include_tainted: bool,
        #[arg(long, default_value_t = 50)]
        limit: usize,
    },
    /// Redact a memory while preserving mutation audit history
    Redact {
        memory_id: String,
        #[arg(long, default_value = "sandra")]
        actor: String,
        #[arg(long, default_value = "manual redaction")]
        reason: String,
    },
    /// Stage a sanitized export diff for human review
    ProposeExport {
        #[arg(long)]
        memory_id: String,
        #[arg(long)]
        target_peer: String,
        #[arg(long)]
        diff: String,
        #[arg(long, default_value = "agent")]
        actor: String,
    },
    /// Human-only approval/rejection of a staged export diff
    DecideExport {
        staging_id: String,
        #[arg(long)]
        approve: bool,
        #[arg(long, default_value = "sandra")]
        reviewer: String,
    },
    /// List staged exports
    Exports,
    /// Issue a signed capability-attenuated handoff envelope
    IssueEnvelope {
        #[arg(long)]
        peer: String,
        #[arg(long, default_value = "sandra")]
        issuer: String,
        #[arg(long, value_delimiter = ',')]
        tools: Vec<String>,
        #[arg(long, value_delimiter = ',')]
        scopes: Vec<String>,
        #[arg(long, default_value_t = 50_000)]
        budget_micro_usd: u64,
        #[arg(long, default_value_t = 0)]
        max_hops: u8,
        #[arg(long, default_value_t = 3_600_000)]
        ttl_ms: i64,
    },
    /// Verify a stored handoff envelope by ID
    VerifyEnvelope { envelope_id: String },
    /// Export an atomic single-file SQLite VACUUM INTO snapshot
    Backup { dest: PathBuf },
    /// Inspect or export bundled Agent Skills
    Skills {
        #[command(subcommand)]
        action: SkillAction,
    },
}

#[derive(Subcommand)]
enum SkillAction {
    List,
    Show {
        name: String,
    },
    Export {
        #[arg(long)]
        to: PathBuf,
        #[arg(long, default_value_t = false)]
        force: bool,
    },
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let db_path = cli.db.unwrap_or_else(default_db_path);
    let mut store = match SanctuaryStore::open(&db_path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!(
                "[sanctuarycraft-mcp] failed to open vault {}: {e}",
                db_path.display()
            );
            return ExitCode::FAILURE;
        }
    };

    if matches!(cli.command, Commands::Mcp) {
        return match mcp::run_mcp_stdio(&mut store) {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("[sanctuarycraft-mcp] stdio error: {e}");
                ExitCode::FAILURE
            }
        };
    }

    let cmd = match cli.command {
        Commands::Demo => Command::SeedDemo,
        Commands::Store {
            tier,
            scope,
            content,
            actor,
            trust,
        } => {
            let tier = match PrivacyTier::from_str(&tier) {
                Ok(t) => t,
                Err(e) => {
                    eprintln!("[sanctuarycraft-mcp] {e}");
                    return ExitCode::FAILURE;
                }
            };
            let trust_tier = match TrustTier::from_str(&trust) {
                Ok(t) => t,
                Err(e) => {
                    eprintln!("[sanctuarycraft-mcp] {e}");
                    return ExitCode::FAILURE;
                }
            };
            Command::StoreMemory(StoreMemoryInput {
                tier,
                scope_path: scope,
                content,
                source_actor: actor,
                trust_tier,
                confidence: 0.9,
                expires_at_ms: None,
                parent_trust_tier: None,
            })
        }
        Commands::Recall {
            max_tier,
            scope_prefix,
            fts,
            include_tainted,
            limit,
        } => {
            let caller_max_tier = match PrivacyTier::from_str(&max_tier) {
                Ok(t) => t,
                Err(e) => {
                    eprintln!("[sanctuarycraft-mcp] {e}");
                    return ExitCode::FAILURE;
                }
            };
            Command::Recall(RecallQuery {
                caller_max_tier,
                scope_prefix,
                fts_query: fts,
                include_tainted,
                include_redacted: false,
                limit: Some(limit),
            })
        }
        Commands::Redact {
            memory_id,
            actor,
            reason,
        } => Command::RedactMemory {
            memory_id,
            actor,
            reason,
        },
        Commands::ProposeExport {
            memory_id,
            target_peer,
            diff,
            actor,
        } => Command::ProposeExport(ExportProposalInput {
            memory_id,
            target_peer,
            proposed_diff: diff,
            actor,
        }),
        Commands::DecideExport {
            staging_id,
            approve,
            reviewer,
        } => Command::DecideExport {
            staging_id,
            approve,
            reviewer,
            is_human: true,
        },
        Commands::Exports => Command::ListExports,
        Commands::IssueEnvelope {
            peer,
            issuer,
            tools,
            scopes,
            budget_micro_usd,
            max_hops,
            ttl_ms,
        } => Command::IssueEnvelope(IssueEnvelopeInput {
            peer_node_id: peer,
            issuer_actor: issuer,
            capability_scope: CapabilityScope {
                allowed_tools: tools,
                scope_paths: scopes,
                budget_cap_micro_usd: budget_micro_usd,
                max_hops,
            },
            ttl_ms,
            hop_count: 0,
            issued_at_ms: None,
        }),
        Commands::VerifyEnvelope { envelope_id } => Command::VerifyEnvelopeId { envelope_id },
        Commands::Backup { dest } => Command::BackupSnapshot {
            dest_path: dest.to_string_lossy().to_string(),
        },
        Commands::Skills { action } => match action {
            SkillAction::List => Command::SkillRead { name: None },
            SkillAction::Show { name } => Command::SkillRead { name: Some(name) },
            SkillAction::Export { to, force } => {
                match sanctuarycraft_core::skills::export_skills(&to, force) {
                    Ok(paths) => {
                        for p in paths {
                            println!("{p}");
                        }
                        return ExitCode::SUCCESS;
                    }
                    Err(e) => {
                        eprintln!("[sanctuarycraft-mcp] skills export failed: {e}");
                        return ExitCode::FAILURE;
                    }
                }
            }
        },
        Commands::Mcp => return ExitCode::SUCCESS,
    };

    let res = dispatch(&mut store, cmd);
    let has_err = res.get("error").is_some();
    let rendered = if cli.json {
        serde_json::to_string(&res)
    } else {
        serde_json::to_string_pretty(&res)
    };
    match rendered {
        Ok(s) => println!("{s}"),
        Err(e) => {
            eprintln!("[sanctuarycraft-mcp] format error: {e}");
            return ExitCode::FAILURE;
        }
    }
    if has_err {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}
