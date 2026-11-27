# SanctuaryCraft Help and Operator Manual

## 1. Get Started

1. **Launch:** Run `.\start.ps1` (or `mcp-central-docs\starts\sanctuarycraft-start.bat`). First run creates the SQLite WAL vault under `%LOCALAPPDATA%\SanctuaryCraft\`.
2. **Seed Demo Vault:** Click **Seed Demo**. This populates `private_sanctuary`, `swarm_shared`, one `untrusted_external` tainted snippet, one pending export diff, and one signed handoff envelope.
3. **Test Privacy-Tier Isolation:** Switch the Caller Tier View between `private_sanctuary` and `swarm_shared`. Private rows disappear for lower-privilege callers because the store enforces `tier_rank` ceilings and `scope_prefix` isolation.
4. **Review Egress Diffs:** Open **Egress Diff Queue** in the left sidebar. Click **Approve Egress (Human)** or **Reject Egress**. Autonomous MCP callers are strictly blocked from self-approving; approval is human CLI/GUI only.
5. **Take an Atomic Backup:** Use `File -> Export Atomic WAL Snapshot...` (or `sanctuarycraft-mcp backup <path>`). This runs `VACUUM INTO` for a LifeboatCraft-safe single-file snapshot.

## 2. Functions

| Function | Where | Notes |
|---|---|---|
| Privacy-tiered SQLite WAL + FTS5 vault | `sanctuarycraft-core::store` | Tiers: `private_sanctuary`, `swarm_shared`, `export_candidate`; caller ceiling enforced |
| Provenance and taint engine | `TrustTier::combine` | Lowest-trust inheritance; derived rows take the minimum trust tier; BLAKE3 digests per row |
| Append-only mutation ledger | `memory_mutations` table | `BEFORE UPDATE` / `BEFORE DELETE` triggers block tampering |
| Human-gated export staging | `export_staging` queue | `sanctuary_propose_export` stages; `sanctuary_decide_export` is human-only, blocked over MCP |
| Capability-attenuated handoff envelopes | signed envelopes | Keyed BLAKE3 binds `allowed_tools`, `ttl_ms`, `budget_cap_micro_usd`, `max_hops` (`0` means no re-delegation) |
| Deterministic hygiene sweep | `hygiene_sweep` | TTL expiry plus exact-hash dedup with append-only audit |
| Trade-dress workstation | `sanctuarycraft-app` | 9 skins, 7 backdrops, Sun/Moon toggle, skin cycler, hideable sidebars, AI Chat dock |

## 3. Usage

### GUI

- `.\start.ps1` for incremental build and run.
- `.\start.ps1 -Smoke` for headless CI check (exits 0).
- Left sidebar: Vault, Egress Diff Queue, Envelopes. Right sidebar: **AI Chat (Ctrl+J)** and **Metadata** tabs.
- Caller Tier View selector previews what each privilege level can see.

### CLI (`--json` global flag for machine output)

| Command | Example | What it does |
|---|---|---|
| `mcp` | `sanctuarycraft-mcp mcp` | Starts MCP 2026-07-28 JSON-RPC stdio server; stdout is pure JSON-RPC, logs on stderr |
| `demo` | `sanctuarycraft-mcp demo --json` | Seeds demo vault across all tiers plus tainted item, export diff, and envelope |
| `store` | `sanctuarycraft-mcp store --tier swarm_shared --scope-path notes --content "hello" --json` | Stores a memory entry with source actor and trust tier |
| `recall` | `sanctuarycraft-mcp recall --caller-tier swarm_shared --limit 50 --json` | Recalls memories bounded by caller ceiling; add `--include-tainted` only for audits |
| `redact` | `sanctuarycraft-mcp redact --memory-id <id> --json` | Redacts a memory while preserving mutation audit history |
| `propose-export` | `sanctuarycraft-mcp propose-export --memory-id <id> --json` | Stages a sanitized export diff for human review |
| `decide-export` | `sanctuarycraft-mcp decide-export --export-id <id> --approve --json` | Human-only approval or rejection (never over MCP) |
| `exports` | `sanctuarycraft-mcp exports --json` | Lists staged exports |
| `issue-envelope` | `sanctuarycraft-mcp issue-envelope --peer <id> --json` | Issues a signed capability-attenuated handoff envelope |
| `verify-envelope` | `sanctuarycraft-mcp verify-envelope --envelope <json> --json` | Verifies signature, TTL, hop count, and allowlist |
| `backup` | `sanctuarycraft-mcp backup C:\Backups\sanctuary-snap.db --json` | Atomic `VACUUM INTO` snapshot |
| `skills` | `sanctuarycraft-mcp skills list --json` | Inspects bundled Agent Skills (`skill://sanctuarycraft-workflow/SKILL.md`) |

### MCP 2026-07-28 stdio

- Launch: `sanctuarycraft-mcp mcp` (tools plus `skill://sanctuarycraft-workflow/SKILL.md` resource).
- Probe: `initialize` then `tools/list` then `tools/call`. Use `tools/list` as source of truth for exact tool names.
- Human-only gates (`decide-export`) are blocked over MCP by design and return an error when called by an agent.

## 4. Trade Dress (standard across Sovereign Craft Suite)

9 studio skins (DJCraft presets): Battle Console, Club Dark, Midnight Booth, Carbon Deck, Shocking Pink Club, Synthwave Outrun, Star Trek LCARS, Baroque Velvet and Gold, Daylight Studio (high-contrast light).

7 procedural backdrops: Solid, Brushed Metal, Carbon Weave, Sparkle Club, Starfield Warp, Baroque Gold Damask, Robot Circuit and Gears. Each skin has a recommended backdrop; you can override in Settings.

Card borders: `decorated_card` frames with Clean, Ornate Double Border, LCARS Bracket, and Neon Glow styles. Tainted rows use danger borders.

Controls:

- Top tab bar: `Skin: <name>` button cycles all 9. `Light` / `Dark` button toggles Daylight Studio vs your last dark skin.
- Settings tab lists all 9 skins and all 7 backdrops as clickable swatches.
- `Ctrl + Mouse Wheel` zooms every window.
- Hideable left navigation sidebar, hideable right AI Chat and Metadata sidebar, hideable tab bar (`Ctrl+B`).

## 5. Tips and Tricks

| Shortcut | Action |
|---|---|
| `Ctrl+K` | Command Palette |
| `Ctrl+J` | Toggle right AI Chat / Metadata dock |
| `Ctrl+B` | Toggle horizontal tab bar |
| `Ctrl + Wheel` | Zoom in / out |
| `F1` | Help Center |

- Set `SANCTUARY_SIGNING_KEY` in the environment on Goliath to bind envelope signatures to a host-specific secret without storing keys in the database.
- In the AI Chat dock, click **View Prompt** to inspect the exact skill plus live status preprompt sent to local Ollama.
- Recall hides tainted rows by default. Pass `--include-tainted` (CLI) or enable the audit toggle (GUI) only when explicitly reviewing external inputs.
- Scope paths isolate tenants. Use a consistent prefix per project so lower-privilege callers cannot guess sibling scopes.

## 6. Troubleshooting

| Symptom | Cause | Fix |
|---|---|---|
| Private rows visible to restricted caller | Wrong Caller Tier View selected | Set caller ceiling to `swarm_shared` and re-run recall |
| `decide-export` fails over MCP | By design blocked for agents | Approve in GUI Egress Queue or human CLI; never expose to autonomous callers |
| Envelope verification fails | Expired TTL, over-hop, tampered payload, or unknown peer | Check `ttl_ms`, `hop_count`, `peer_node_id` against allowlist; reissue |
| Empty recall after seed | Wrong `--db` path | Confirm GUI status bar path matches CLI `--db` |
| `open db failed` | Locked or missing path | Close other writers; use a writable `--db` path |
| AI Chat endpoint unreachable | Ollama stopped | Start Ollama and select a model in LLM Settings |

## 7. Safety and Backup

- Never raw-copy `sanctuarycraft.db` while active. Use `backup <dest>` (`VACUUM INTO`) or VSS-quiesced LifeboatCraft snapshots so `memory_mutations` is never split across WAL checkpoints.
- Tainted memories stay hidden from recall by default. Promote to shared tiers only through the human egress gate.
- Signing keys live in the environment, never in the database.
- No fake LLM fallbacks. The chat dock surfaces transport errors instead of inventing answers.

## 8. Planned Extensions

- v0.2: Local neural embeddings plus Reciprocal Rank Fusion (RRF).
- v0.2: Live A2A v1.0 `.well-known/agent-card.json` transport and secret-scanner gate on `export_staging`.

## 9. Other Crafts

| Craft App | Relationship |
|---|---|
| `AuditCraft` | Receives causal telemetry for memory mutations, egress approvals, and envelope verifications |
| `SpringboardCraft` | Reads bounded context slices and capability scopes when firing scheduled triggers |
| `SleepCraft` | Supplies episodic memories; executes human-approved redact and promote proposals |
| `AgTravelCraft` | Supplies human-approved `export_candidate` luggage; quarantines returning minutes as `remote_peer` |
| `TetherCraft` | Encrypted LAN/Tailscale transport for cross-node handoff envelopes |
| `LifeboatCraft` | Backs up the SQLite WAL vault via `VACUUM INTO` / VSS snapshots |

## 10. FAQ

**Q: Can an agent approve its own export?**
A: No. `decide-export` is human-only and blocked over MCP.

**Q: What happens when I combine trusted and untrusted text?**
A: The derived row inherits the lowest trust tier, so untrusted input cannot launder itself into verified knowledge.

**Q: How do envelopes expire?**
A: Each carries `ttl_ms` and `max_hops`. Verification rejects expired or over-hop envelopes.

**Q: Does the GUI open network ports?**
A: No. The desktop studio calls core in-process with zero ports.
