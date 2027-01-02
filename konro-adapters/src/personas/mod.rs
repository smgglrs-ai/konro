//! Personas as capability sets: the konro runbook's six agent envelopes
//! encoded as noren-auth primitives.
//!
//! The spec is `konro/runbook/personas.md` (tools + standing law per
//! persona, extracted 2026-12-24); the translation target is noren's
//! taxonomy — module-namespaced operation strings (`"read"`,
//! `"git.commit"`), module-prefixed tool names/globs (`file_read`,
//! `git_*`) — per noren's CLAUDE.md conventions. The sets are
//! extracted, not invented; each constructor cites its source lines,
//! and every translation choice is called out inline.
//!
//! # Ring ladder
//!
//! root/master 0 → orchestrator 1 → engineer/writer 2 →
//! auditor/researcher/designer 3. noren-auth enforces rings only widen
//! on delegation, so the ladder is the escalation bound.
//!
//! # The shell command policy
//!
//! The personas' deny rules are command-level ("denied by permission,
//! not by request": `git reset*` etc.), while noren-auth's
//! [`ToolPermissions`] matches tool *names*. [`ShellPolicy`] reuses
//! noren-auth's own `ToolRule`/`ToolPolicy` types (deny-wins) but
//! matches them against the command string — the harness's shell seam
//! evaluates it before exec. The check logic and tests land here;
//! wiring it into the gateway's shell tool path is dogfood-wave scope
//! (konro step 2), tracked in the design doc — not a silent skip.
//!
//! # Provenance binding (KONRO-002)
//!
//! Authority binds to MINT PROVENANCE, never to capability shape.
//! [`mint_persona_token`] stamps a persona claim (which persona, at
//! which registry content hash) into the signed token, and
//! [`resolve_persona`] binds resolution on that claim: a token that
//! merely carries a persona-exact ops+tools union — the S7 pentest's
//! forged orchestrator (konro #2, live-proven past the shell gate) —
//! resolves to the caller's default policy, never to the persona's.
//! [`persona_for_capabilities`] (the pure shape matcher) survives
//! only as the explicit, opt-in legacy bridge for pre-claim standing
//! tokens, and [`spec_version`] (the content hash of the
//! canonicalized registry) makes a spec edit loudly invalidate
//! standing tokens with a re-mint-naming error instead of silently
//! demoting them — the b5da5f5c class, closed.

use std::time::Duration;

use noren_auth::auth::capability::{
    CapabilityError, CapabilityPayload, CapabilitySet, build_delegated_payload, build_payload,
    validate_delegation,
};
use noren_auth::identity::CapSigner;
use noren_auth::permissions::{ToolPermissions, ToolPolicy, ToolRule};
use sha2::{Digest, Sha256};

/// The destructive-git deny set — personas.md ENGINEER ("NO destructive
/// git (reset/restore/checkout-clean/force) — denied by permission, not
/// by request") plus the opencode config's deny patterns
/// (`git reset*`, `git checkout --*`, `git push --force*`); `git
/// restore*`/`git clean*`/`git push -f*` close the same law's obvious
/// gaps (restore is reset's alias; clean is checkout-clean's sibling).
/// The org-wide git discipline (org AGENTS.md: "Never force push,
/// rewrite history, or run destructive git commands") extends the set
/// to every persona that holds a git tool or a shell.
///
/// `--force-with-lease` is over-blocked by `git push --force*` — deny
/// over-blocks in the safe direction (fail closed); callers who need it
/// say so at dispatch.
pub const DESTRUCTIVE_GIT_DENY: &[&str] = &[
    "git reset*",
    "git restore*",
    "git checkout --*",
    "git checkout * --*",
    "git checkout .",
    // History-rewrite closes (wave-A audit A2-F7; org law bans
    // rewrites, not just reset/force): update-ref rewrites refs
    // without checkout, reflog expire erases the recovery path,
    // detached checkout abandons commits.
    "git update-ref*",
    "git reflog*",
    "git checkout HEAD*",
    "git clean*",
    "git push --force*",
    "git push -f*",
    "git push * --force*",
    "git push * -f*",
    "git push *+*",
];

/// A command-string policy for the shell tool: noren-auth's
/// deny-wins rule engine applied to what the shell would execute.
#[derive(Debug, Clone)]
pub struct ShellPolicy {
    inner: ToolPermissions,
    /// Canonicalization copies (KONRO-002): the rule list and the
    /// default policy, kept so [`spec_version_for`] can hash the
    /// authority-relevant content — `ToolPermissions` keeps them
    /// private. Kept in lockstep by [`ShellPolicy::from_rules`].
    rules: Vec<ToolRule>,
    default: ToolPolicy,
}

/// Interpreters and argument-wrappers denied at the argv[0] position:
/// they re-interpret their arguments, so a joined-string-only check
/// is bypassable through them (`bash -c "git reset --hard"`,
/// `env git reset --hard` — the dogfood wave's audit F1). Persona
/// work runs direct commands through the exec seam; wrappers are
/// not a legitimate need. `ssh` is NOT in this set — its REMOTE
/// command is policy-checked instead (the engineer's ssh.exec is
/// real work).
const WRAPPER_DENY: &[&str] = &[
    "bash", "sh", "zsh", "dash", "ksh", "ash", "csh", "tcsh", "env", "nohup", "xargs", "script",
    "perl", "python", "python3", "ruby", "node", "exec",
];

impl ShellPolicy {
    /// Build a policy from rules and a default (the shell-granted
    /// personas default to `Allow` with deny carve-outs).
    pub fn from_rules(rules: Vec<ToolRule>, default: ToolPolicy) -> Self {
        Self {
            inner: ToolPermissions::new(rules.clone(), default.clone()),
            rules,
            default,
        }
    }

    /// The rule list (the canonicalization copies; KONRO-002).
    pub fn rules(&self) -> &[ToolRule] {
        &self.rules
    }

    /// The policy for commands matching no rule
    /// (the canonicalization copies; KONRO-002).
    pub fn default_policy(&self) -> ToolPolicy {
        self.default.clone()
    }

    /// The policy for a shell command. Deny-wins over everything.
    pub fn check_command(&self, command: &str) -> ToolPolicy {
        self.inner.check(command.trim())
    }

    /// The policy for a shell command as the exec seam receives it:
    /// an argv vector, before any shell interpretation. Deny-wins
    /// over the joined-string check PLUS argv-aware hardening
    /// (audit F1): wrapper interpreters denied at argv[0],
    /// absolute-path first elements normalized to their basename,
    /// git global options skipped to the subcommand, and ssh remote
    /// commands checked recursively. The joined string alone is
    /// bypassable by argv games; this closes the live battery
    /// (`git --no-pager reset --hard`, `bash -c …`, `/usr/bin/git …`,
    /// `env git …`, `ssh host git reset --hard`).
    pub fn check_argv(&self, argv: &[String]) -> ToolPolicy {
        if argv.is_empty() {
            return self.check_command("");
        }
        // Strip leading environment assignments (the execve VAR=x
        // form) to find the effective program. Only tokens that
        // actually carry '=' with a valid variable-name prefix are
        // assignments — a plain word like "git" is the program.
        let mut idx = 0;
        while let Some(tok) = argv.get(idx) {
            let tok = tok.as_str();
            if let Some(eq) = tok.find('=')
                && eq > 0
                && tok[..eq]
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '_')
            {
                idx += 1;
            } else {
                break;
            }
        }
        if idx >= argv.len() {
            return self.check_command(&argv.join(" "));
        }
        // Normalize absolute paths to the basename so `/usr/bin/git
        // reset --hard` is checked as `git reset --hard`.
        let program = argv[idx]
            .rsplit('/')
            .next()
            .unwrap_or(&argv[idx])
            .to_string();

        // Wrapper interpreters: denied outright at the program
        // position (fail-closed — see WRAPPER_DENY).
        if WRAPPER_DENY.contains(&program.as_str()) {
            return ToolPolicy::Deny;
        }

        // ssh: the remote command is the payload — check it
        // recursively (skipping flags and the host token).
        if program == "ssh" {
            let mut rest = &argv[(idx + 1)..];
            while let Some(first) = rest.first()
                && first.starts_with('-')
            {
                rest = &rest[1..];
            }
            let rest = &rest[1.min(rest.len())..]; // the host
            if !rest.is_empty() && self.check_argv(rest) == ToolPolicy::Deny {
                return ToolPolicy::Deny;
            }
        }

        // git: skip global options to the subcommand, then check the
        // normalized command (catches `git --no-pager reset --hard`).
        if program == "git" {
            let mut rest = &argv[(idx + 1)..];
            while let Some(first) = rest.first()
                && first.starts_with('-')
                && first != "--"
            {
                rest = &rest[1..];
            }
            let mut normalized = vec!["git".to_string()];
            normalized.extend(rest.iter().cloned());
            if self.check_command(&normalized.join(" ")) == ToolPolicy::Deny {
                return ToolPolicy::Deny;
            }
        }

        // Baseline: the joined string of the effective argv (leading
        // env assignments dropped, program normalized).
        if idx > 0 || argv[idx].contains('/') {
            let mut normalized = argv.to_vec();
            normalized[idx] = program;
            return self.check_command(&normalized.join(" "));
        }
        self.check_command(&argv.join(" "))
    }
}

/// A persona: ring, TTL, capability set, and the deny layers.
#[derive(Debug, Clone)]
pub struct PersonaSpec {
    /// Persona name ("orchestrator", "engineer", ...).
    pub name: &'static str,
    /// noren ring level (0 = most privileged; root is 0).
    pub ring: u8,
    /// Default dispatch TTL. The ≤12h ceiling is the runbook's law;
    /// task-persona defaults are konro choices (marked per persona),
    /// and mandates may shorten.
    pub default_ttl: Duration,
    /// Per-persona model routing (C0 gap row 6, the C2 wave's rung C):
    /// an OpenCode-shaped `provider/model[#variant]` string, or
    /// `None` to inherit the caller's default — OpenCode's own
    /// semantics (a subagent without a model uses the parent's). The
    /// value is REGISTRY CONTENT: it hashes into [`spec_version_for`]
    /// (a model edit invalidates standing tokens, the D2 law) and
    /// resolves through the provenance-bound persona claim — a token
    /// already names its persona at a registry version, so the model
    /// follows the persona with no `CapabilityPayload` change. The
    /// five chat personas pin `enmaas/glm-5.3` — the seed config's
    /// own pin (runbook/personas.md, the opencode.jsonc block),
    /// carried by the registry translation; the designer's models
    /// are image models outside the chat-backend surface, so it
    /// inherits.
    pub model: Option<&'static str>,
    /// The capability set granted at mint. Paths stay empty: they are
    /// inherited from the root token at delegation (noren-auth's
    /// `build_delegated_payload` semantics), so delegation stays a
    /// subset.
    pub capability: CapabilitySet,
    /// Deny-wins per-tool rules (defense in depth on top of the
    /// allowlist: even a future over-wide delegation cannot grant a
    /// denied tool).
    pub tool_rules: Vec<ToolRule>,
    /// The shell command policy, for personas that hold `shell.exec`.
    pub shell_policy: Option<ShellPolicy>,
}

fn cap(paths: &[&str], operations: &[&str], tools: &[&str]) -> CapabilitySet {
    CapabilitySet {
        paths: paths.iter().map(|s| s.to_string()).collect(),
        operations: operations.iter().map(|s| s.to_string()).collect(),
        tools: tools.iter().map(|s| s.to_string()).collect(),
        credentials: Vec::new(),
    }
}

fn deny_rules(globs: &[&str]) -> Vec<ToolRule> {
    globs
        .iter()
        .map(|g| ToolRule {
            tool: g.to_string(),
            policy: ToolPolicy::Deny,
        })
        .collect()
}

fn destructive_git_shell_policy() -> ShellPolicy {
    ShellPolicy::from_rules(deny_rules(DESTRUCTIVE_GIT_DENY), ToolPolicy::Allow)
}

/// The org-wide git discipline as a shell policy: destructive git
/// denied for EVERY caller that is not a recognized persona (org
/// AGENTS.md: "Never force push, rewrite history, or run destructive
/// git commands" applies org-wide). The gateway's exec seam installs
/// this as the default when the konro module is enabled;
/// persona-matched callers get their persona's policy instead (the
/// persona text is the spec — e.g. the orchestrator holds the law
/// itself).
pub fn org_default_shell_policy() -> ShellPolicy {
    destructive_git_shell_policy()
}

/// ORCHESTRATOR — personas.md "an epic each": tools subagent-spawner,
/// shell, gh, the lease script; standing law milestone-only reporting,
/// children record to the board, depth limit 3, leases ≤12h TTL
/// refreshed by touch (hence the 12h default).
///
/// The op set is the UNION of the six personas' ops: the dispatcher
/// must hold what it grants (konro_dispatch's delegated mint fails
/// closed on any persona op missing from the parent — found live by
/// the dogfood wave: the original set omitted git.*/ssh.exec/
/// web.fetch/sqlite.query/image.generate, so only auditors could be
/// dispatched). The design table (konro #1) already carried
/// git.commit/push for the orchestrator; the rest follow from the
/// dispatch-authority requirement, not invention.
fn orchestrator_spec() -> PersonaSpec {
    PersonaSpec {
        name: "orchestrator",
        ring: 1,
        default_ttl: Duration::from_secs(12 * 3600),
        // Model routing (rung C): the seed config pins this chat model
        // (runbook/personas.md, the opencode.jsonc block — the
        // registry translation now carries what the seed always had).
        model: Some("enmaas/glm-5.3"),
        capability: cap(
            &[],
            &[
                "read",
                "write",
                "search",
                "list",
                "shell.exec",
                "ssh.exec",
                "web.fetch",
                "sqlite.query",
                "image.generate",
                "git.status",
                "git.commit",
                "git.push",
                "gh.issue.create",
                "gh.issue.comment",
                "gh.issue.read",
                "gh.issue.close",
                "lease.claim",
                "lease.touch",
                "lease.release",
                "agent.spawn",
            ],
            &["*"],
        ),
        tool_rules: Vec::new(),
        shell_policy: None, // holds the law itself; no carve-outs
    }
}

/// ENGINEER — personas.md "a build/fix/merge task each": tools git,
/// shell, ssh, gh; NO destructive git, denied by permission.
fn engineer_spec() -> PersonaSpec {
    PersonaSpec {
        name: "engineer",
        ring: 2,
        default_ttl: Duration::from_secs(8 * 3600),
        // Model routing (rung C): the seed config pins this chat model
        // (runbook/personas.md, the opencode.jsonc block — the
        // registry translation now carries what the seed always had).
        model: Some("enmaas/glm-5.3"),
        capability: cap(
            &[],
            &[
                "read",
                "write",
                "search",
                "list",
                "shell.exec",
                "ssh.exec",
                "git.status",
                "git.commit",
                "git.push",
                "gh.issue.comment",
                "gh.issue.read",
            ],
            // `exec_run` joins the globs at gateway wiring (konro #1
            // step 2): noren's shell tool IS `exec_run` (the OpenShell
            // sandbox seam, noren-server/src/exec_tools.rs) — the
            // opencode-world `shell_*` glob matched no noren tool, so
            // the shell.exec op was granted without a callable path.
            // The op was always in the set; this closes the
            // glob-to-tool gap found while wiring the shell seam.
            //
            // `issue_comment` joins for the same reason (the C2
            // dogfood spike's groom, konro #1): the op
            // `gh.issue.comment` was always granted, but the konro
            // module's board-write tool is named `issue_comment` —
            // the `gh_*` glob matches `gh_api_read` only, so an
            // engineer dispatched through the gateway could not post
            // its own record ("the issue comment" is the persona's
            // own report format, personas.md:29). Same class as the
            // exec_run closure: the op was in the set; the callable
            // path now is too.
            &[
                "git_*",
                "shell_*",
                "exec_run",
                "ssh_*",
                "gh_*",
                "file_*",
                "issue_comment",
            ],
        ),
        tool_rules: Vec::new(),
        shell_policy: Some(destructive_git_shell_policy()),
    }
}

/// AUDITOR — personas.md "read-only by construction": tools read,
/// grep, gh-api read, ISSUE-COMMENTING ONLY. Translation note: the
/// persona TEXT is the spec — no shell.exec at all (read/grep are
/// native tools here; the opencode config's shell grant is an
/// OpenCode-tool-shape artifact). "Cannot write code, cannot push" is
/// the absence of those operations plus explicit deny rules.
fn auditor_spec() -> PersonaSpec {
    PersonaSpec {
        name: "auditor",
        ring: 3,
        default_ttl: Duration::from_secs(4 * 3600),
        // Model routing (rung C): the seed config pins this chat model
        // (runbook/personas.md, the opencode.jsonc block — the
        // registry translation now carries what the seed always had).
        model: Some("enmaas/glm-5.3"),
        capability: cap(
            &[],
            &[
                "read",
                "search",
                "list",
                "gh.issue.read",
                "gh.issue.comment",
            ],
            &[
                "file_read",
                "file_search",
                "file_find",
                "gh_api_read",
                "issue_comment",
            ],
        ),
        tool_rules: deny_rules(&["shell_*", "git_*", "file_write*", "file_edit*"]),
        shell_policy: None, // no shell.exec, nothing to police
    }
}

/// RESEARCHER — personas.md "evidence-graded investigation": tools
/// read, shell (read-only), web, sqlite (SELECT only). The read-only
/// and SELECT-only qualifiers are standing law carried in the spec
/// docs (command globs cannot express "SELECT only" without inventing
/// rules); the destructive-git denies apply via the org-wide git
/// discipline.
fn researcher_spec() -> PersonaSpec {
    PersonaSpec {
        name: "researcher",
        ring: 3,
        default_ttl: Duration::from_secs(4 * 3600),
        // Model routing (rung C): the seed config pins this chat model
        // (runbook/personas.md, the opencode.jsonc block — the
        // registry translation now carries what the seed always had).
        model: Some("enmaas/glm-5.3"),
        capability: cap(
            &[],
            &[
                "read",
                "search",
                "list",
                "shell.exec",
                "web.fetch",
                "sqlite.query",
            ],
            // `exec_run`: see the engineer spec — noren's shell tool.
            &[
                "file_read",
                "file_search",
                "file_find",
                "webfetch",
                "sqlite",
                "exec_run",
            ],
        ),
        tool_rules: deny_rules(&["file_write*", "file_edit*"]),
        shell_policy: Some(destructive_git_shell_policy()),
    }
}

/// WRITER — personas.md "docs and site work": tools file edits, zola
/// (light builds), git, gh. Destructive-git denies apply via the
/// org-wide git discipline (every persona that holds git).
fn writer_spec() -> PersonaSpec {
    PersonaSpec {
        name: "writer",
        ring: 2,
        default_ttl: Duration::from_secs(4 * 3600),
        // Model routing (rung C): the seed config pins this chat model
        // (runbook/personas.md, the opencode.jsonc block — the
        // registry translation now carries what the seed always had).
        model: Some("enmaas/glm-5.3"),
        capability: cap(
            &[],
            &[
                "read",
                "write",
                "search",
                "list",
                "shell.exec",
                "git.commit",
                "git.push",
                "gh.issue.comment",
                "gh.issue.read",
            ],
            // `exec_run`: see the engineer spec — noren's shell tool.
            &["file_*", "git_*", "gh_*", "exec_run"],
        ),
        tool_rules: Vec::new(),
        shell_policy: Some(destructive_git_shell_policy()),
    }
}

/// DESIGNER — personas.md "visual assets": image generation + file
/// writes to the site's static dirs. The paid image tier is an owner
/// gate (spending): NO credential label is ever granted, so no
/// delegation can mint one — the omission IS the gate.
fn designer_spec() -> PersonaSpec {
    PersonaSpec {
        name: "designer",
        ring: 3,
        default_ttl: Duration::from_secs(2 * 3600),
        // Model routing (rung C): the designer's seed config pins
        // IMAGE models (personas.md's two-tier note), not a chat
        // backend — None inherits the caller's default chat model.
        model: None,
        capability: cap(
            &[],
            &["read", "write", "image.generate"],
            &["generate_image", "file_*"],
        ),
        tool_rules: deny_rules(&["shell_*", "git_*", "gh_*"]),
        shell_policy: None, // no shell.exec
    }
}

/// The six personas, built once.
fn registry() -> &'static [PersonaSpec] {
    static REGISTRY: std::sync::OnceLock<Vec<PersonaSpec>> = std::sync::OnceLock::new();
    REGISTRY.get_or_init(|| {
        vec![
            orchestrator_spec(),
            engineer_spec(),
            auditor_spec(),
            researcher_spec(),
            writer_spec(),
            designer_spec(),
        ]
    })
}

/// Look up a persona by name.
pub fn persona(name: &str) -> Option<&'static PersonaSpec> {
    registry().iter().find(|p| p.name == name)
}

/// All six personas.
pub fn personas() -> &'static [PersonaSpec] {
    registry()
}

/// Resolve the persona whose capability envelope EXACTLY matches the
/// given resolved operations and tool globs — the pure shape matcher.
///
/// **KONRO-002: this is the LEGACY BRIDGE, not the resolution.**
/// Shape is not provenance: the S7 pentest minted a token with the
/// orchestrator's exact 20-op union (no persona claim — the
/// free-form mint paths cannot carry one) and it matched here,
/// receiving the orchestrator's `shell_policy: None` past the
/// destructive-git gate. Trust seams must use [`resolve_persona`],
/// which binds on the mint-stamped claim and treats this matcher as
/// an explicit, opt-in grandfathering path for pre-claim standing
/// tokens. The match ignores `paths`/`credentials`/`ring`/`sub` —
/// only ops+tools set-equality decides (recorded: the pentest's
/// finding F4).
pub fn persona_for_capabilities(
    operations: &std::collections::HashSet<String>,
    tools: &[String],
) -> Option<&'static PersonaSpec> {
    registry().iter().find(|p| {
        let spec_ops: std::collections::HashSet<&String> = p.capability.operations.iter().collect();
        let spec_tools: std::collections::HashSet<&String> = p.capability.tools.iter().collect();
        let has_ops: std::collections::HashSet<&String> = operations.iter().collect();
        let has_tools: std::collections::HashSet<&String> = tools.iter().collect();
        spec_ops == has_ops && spec_tools == has_tools
    })
}

/// Mint a persona's capability token.
///
/// Standalone (`root` = `None`): the signer issues a fresh token with
/// the persona's capability set at the persona's ring.
///
/// Delegated (`root` = parent token): noren-auth's
/// `build_delegated_payload` intersects with the parent — operations
/// and tools must be covered by the parent's grants, the ring may only
/// widen, the expiry is capped at the parent's, paths are inherited,
/// credentials are dropped. The parent's audience binding and
/// on-behalf-of identity are CARRIED (NAVRA-177 / D4, noren #16
/// item 6): a delegated child links the parent's real nonce, extends
/// the act chain, and never launders a binding away. An insufficient
/// parent is an error (fail closed), never a silent narrowing.
///
/// KONRO-002: the mint STAMPS the provenance claims — `persona`
/// (which persona) and `spec_version` (the registry content hash at
/// mint time). Only this function produces them; every other mint
/// path (noren-auth's own builders, config agents, free-form
/// `cap_delegate`, the pentest's standalone minter) yields a
/// claim-less token by construction, so [`resolve_persona`] can bind
/// authority on the claim. Stamped post-delegation: the child of a
/// persona parent gets its OWN fresh claims, never inherited ones.
pub fn mint_persona_token(
    spec: &PersonaSpec,
    signer: &dyn CapSigner,
    subject_did: &str,
    ttl: Duration,
    root: Option<&CapabilityPayload>,
) -> Result<CapabilityPayload, CapabilityError> {
    let ttl_secs = ttl.as_secs().max(1);
    let mut payload = match root {
        None => build_payload(
            signer.did(),
            subject_did,
            spec.capability.clone(),
            spec.ring,
            ttl_secs,
        ),
        Some(parent) => build_delegated_payload(
            parent,
            subject_did,
            spec.capability.operations.clone(),
            spec.capability.tools.clone(),
            spec.ring,
            ttl_secs,
        )?,
    };
    payload.persona = Some(spec.name.to_string());
    payload.spec_version = Some(spec_version());
    Ok(payload)
}

/// Validate that a minted persona token is a legal attenuation of its
/// root (thin wrapper over noren-auth's `validate_delegation`, here so
/// dispatch sites check it without importing the capability module).
/// Enforces the NAVRA-177 / D4 carry laws through the underlying
/// validator: a child that drops or rebinds its parent's audience, or
/// drops its parent's on-behalf-of identity, is a laundering attempt
/// and fails closed.
pub fn validate_persona_delegation(
    root: &CapabilityPayload,
    child: &CapabilityPayload,
) -> Result<(), CapabilityError> {
    // max_depth 3: the runbook's depth limit (layers 1-3), enforced
    // where the chain meets the policy.
    validate_delegation(root, child, 3)
}

// --- spec versioning (KONRO-002 D2) --------------------------------------

/// Hash one length-prefixed string field into the canonical buffer.
/// Length prefixing makes the canonical form unambiguous (no
/// delimiter games: `"ab"+"c"` and `"a"+"bc"` hash differently).
fn put_str(h: &mut Sha256, s: &str) {
    h.update((s.len() as u64).to_le_bytes());
    h.update(s.as_bytes());
}

/// Hash one length-prefixed u64 field.
fn put_u64(h: &mut Sha256, v: u64) {
    h.update(v.to_le_bytes());
}

/// Hash one policy variant as a stable tag.
fn put_policy(h: &mut Sha256, p: &ToolPolicy) {
    let tag: &str = match p {
        ToolPolicy::Allow => "allow",
        ToolPolicy::Deny => "deny",
        ToolPolicy::Approve => "approve",
    };
    put_str(h, tag);
}

/// A sorted copy for order-independent canonicalization.
fn sorted(mut v: Vec<String>) -> Vec<String> {
    v.sort();
    v
}

/// The persona-registry content hash (KONRO-002 D2): the spec
/// version IS a SHA-256 of the canonicalized spec set —
/// self-verifying, no version-number bookkeeping. Every
/// authority-relevant field of every spec (name, ring, TTL,
/// capability axes, tool rules, shell policy) is hashed in a
/// name-sorted, per-axis-sorted canonical form, so ANY registry edit
/// changes the hash. [`mint_persona_token`] stamps it into minted
/// tokens and [`resolve_persona`] requires the match — a spec edit
/// then loudly invalidates standing tokens (a re-mint-naming error)
/// instead of silently demoting them (the b5da5f5c class).
///
/// Pure and public so tests pin its sensitivity and deployments can
/// hash a pinned registry copy.
pub fn spec_version_for(specs: &[PersonaSpec]) -> String {
    let mut ordered: Vec<&PersonaSpec> = specs.iter().collect();
    ordered.sort_by(|a, b| a.name.cmp(b.name));
    let mut h = Sha256::new();
    put_str(&mut h, "konro-persona-registry-v1");
    put_u64(&mut h, ordered.len() as u64);
    for spec in ordered {
        put_str(&mut h, spec.name);
        put_u64(&mut h, spec.ring as u64);
        put_u64(&mut h, spec.default_ttl.as_secs());
        // Model routing is registry content (rung C): a model edit
        // invalidates standing tokens exactly like any other spec
        // edit — hashed as "none" when the persona inherits.
        put_str(&mut h, spec.model.unwrap_or("none"));
        put_u64(&mut h, spec.capability.paths.len() as u64);
        for s in sorted(spec.capability.paths.clone()) {
            put_str(&mut h, &s);
        }
        put_u64(&mut h, spec.capability.operations.len() as u64);
        for s in sorted(spec.capability.operations.clone()) {
            put_str(&mut h, &s);
        }
        put_u64(&mut h, spec.capability.tools.len() as u64);
        for s in sorted(spec.capability.tools.clone()) {
            put_str(&mut h, &s);
        }
        put_u64(&mut h, spec.capability.credentials.len() as u64);
        for s in sorted(spec.capability.credentials.clone()) {
            put_str(&mut h, &s);
        }
        put_u64(&mut h, spec.tool_rules.len() as u64);
        let mut rules: Vec<&ToolRule> = spec.tool_rules.iter().collect();
        rules.sort_by(|a, b| a.tool.cmp(&b.tool));
        for rule in rules {
            put_str(&mut h, &rule.tool);
            put_policy(&mut h, &rule.policy);
        }
        match &spec.shell_policy {
            None => put_str(&mut h, "none"),
            Some(policy) => {
                put_str(&mut h, "rules");
                let mut rules: Vec<&ToolRule> = policy.rules().iter().collect();
                rules.sort_by(|a, b| a.tool.cmp(&b.tool));
                put_u64(&mut h, rules.len() as u64);
                for rule in rules {
                    put_str(&mut h, &rule.tool);
                    put_policy(&mut h, &rule.policy);
                }
                put_policy(&mut h, &policy.default_policy());
            }
        }
    }
    let digest = h.finalize();
    digest.iter().map(|b| format!("{b:02x}")).collect()
}

/// The live registry's content hash (KONRO-002): what
/// [`mint_persona_token`] stamps and [`resolve_persona`] compares
/// against. Computed once; the registry is immutable after init.
pub fn spec_version() -> String {
    static VERSION: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    VERSION.get_or_init(|| spec_version_for(registry())).clone()
}

// --- provenance-bound resolution (KONRO-002 D3) ---------------------------

/// Why a caller resolved to no persona authority (KONRO-002): the
/// signal layer the S7 pentest found missing (its class (c): the
/// fall-to-default fired with "no error, no audit line, no mismatch
/// signal"). Seams log these; the fall is never silent again.
#[derive(Debug, Clone)]
pub enum NoPersona {
    /// No persona claim: an ordinary non-persona caller (config
    /// agents, free-form `cap_delegate` children, plain tokens).
    NoClaim,
    /// No claim, but the capability shape is persona-exact: either a
    /// standing pre-claim token (grandfathered, re-mint restores
    /// persona authority) or a shape FORGERY (the S7 pentest's F4
    /// row — the loud signal the pentest demanded). The deployment
    /// default policy applies either way.
    PersonaShaped(&'static PersonaSpec),
    /// A claim naming a persona the registry no longer carries —
    /// invalidated by a registry edit; re-mint (into a persona that
    /// exists) or retire the token.
    UnknownPersona(String),
    /// The claim and the capability shape disagree: never a konro
    /// mint ([`mint_persona_token`] stamps the spec's exact sets,
    /// and a delegated mint fails closed rather than narrowing), so
    /// this is a forged or corrupted claim. Fail closed.
    ShapeMismatch(&'static PersonaSpec),
}

/// The result of persona resolution at a trust seam (KONRO-002).
#[derive(Debug, Clone)]
pub enum PersonaResolution {
    /// Mint provenance verified (claim present, spec version current,
    /// shape agreeing): the persona's own policy applies.
    Persona(&'static PersonaSpec),
    /// Grandfathered shape match (the explicit legacy bridge): a
    /// claim-less standing token matched a persona by exact shape.
    /// Transition-era opt-in only — re-mint to carry the claim.
    Legacy(&'static PersonaSpec),
    /// No persona authority: the deployment default policy applies.
    /// The [`NoPersona`] reason is the loud signal — log it.
    Default(NoPersona),
    /// The token's spec version is stale (or unstamped): persona
    /// authority is INVALIDATED. The loud replacement for the
    /// b5da5f5c silent demotion — the error names the re-mint.
    ReMint {
        /// The persona the token claims (found in the registry).
        spec: &'static PersonaSpec,
        /// The spec version the token was minted against (`None` =
        /// unstamped — a half-stamped claim, never a konro mint).
        token_version: Option<String>,
        /// The registry's current spec version.
        current_version: String,
    },
}

impl std::fmt::Display for PersonaResolution {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Persona(spec) => {
                write!(
                    f,
                    "persona authority: {} (mint provenance verified)",
                    spec.name
                )
            }
            Self::Legacy(spec) => write!(
                f,
                "LEGACY shape match: persona {} — claim-less token grandfathered by the \
                 explicit bridge; re-mint to carry the persona claim",
                spec.name
            ),
            Self::Default(NoPersona::NoClaim) => {
                write!(f, "no persona authority (no claim)")
            }
            Self::Default(NoPersona::PersonaShaped(spec)) => write!(
                f,
                "no persona authority: claim-less token with the exact {} shape — a \
                 standing pre-claim token or a shape FORGERY (S7 F4); the default policy \
                 applies; re-mint to restore persona authority",
                spec.name
            ),
            Self::Default(NoPersona::UnknownPersona(name)) => write!(
                f,
                "no persona authority: token claims persona '{name}' which the registry \
                 does not carry — invalidated by a registry edit; re-mint or retire"
            ),
            Self::Default(NoPersona::ShapeMismatch(spec)) => write!(
                f,
                "no persona authority: token claims persona {} but carries a non-matching \
                 capability shape — never a konro mint; the default policy applies",
                spec.name
            ),
            Self::ReMint {
                spec,
                token_version,
                current_version,
            } => write!(
                f,
                "RE-MINT REQUIRED: token for persona {} was minted against spec version \
                 {} but the registry is at {current_version} — re-mint \
                 (konro mint_persona_token) to restore persona authority",
                spec.name,
                token_version.as_deref().unwrap_or("<unstamped>")
            ),
        }
    }
}

/// The resolution decision core (KONRO-002): pure and total,
/// extracted so the Kani proof can pin the security invariant over
/// the full input space — persona authority requires the complete
/// claim chain, and a shape match alone never grants it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Decision {
    Persona,
    Legacy,
    Default,
    ReMint,
}

/// The decision table: authority (Persona/Legacy) iff the claim
/// chain holds (or, under the explicit legacy bridge, iff a claim
/// less token shape-matches — the grandfathering path); the loud
/// re-mint error fires exactly on claim-bearing, registry-known,
/// stale-version tokens.
pub(crate) fn decide(
    has_claim: bool,
    persona_found: bool,
    version_match: bool,
    shape_match: bool,
    legacy_shape_fallback: bool,
) -> Decision {
    if has_claim {
        if !persona_found {
            return Decision::Default;
        }
        if !version_match {
            return Decision::ReMint;
        }
        if !shape_match {
            return Decision::Default;
        }
        Decision::Persona
    } else if legacy_shape_fallback && shape_match {
        Decision::Legacy
    } else {
        Decision::Default
    }
}

/// Resolve a caller's persona at a trust seam, binding on mint
/// provenance (the claims stamped into the signed token) — never on
/// capability shape (KONRO-002 D3; the S7 pentest's F4 closes).
///
/// - `persona_claim` / `spec_version_claim`: the token's stamped
///   claims (from `CapabilityPayload`/`ResolvedCapabilities` once
///   the noren-auth payload extension lands; `None` for legacy
///   tokens and every non-konro mint path — config agents,
///   free-form `cap_delegate` children, forgeries).
/// - `operations` / `tools`: the caller's resolved capabilities —
///   a cross-check only, never the authority.
/// - `current_spec_version`: the registry version to compare
///   against (pass [`spec_version`] for the live registry).
/// - `legacy_shape_fallback`: the explicit grandfathering bridge
///   (claim-less tokens shape-match). **Default OFF**: with it off,
///   a claim-less token NEVER gains persona authority — the
///   pentest's forged orchestrator gets the caller's default
///   policy, and a standing pre-claim token is signalled loudly
///   ([`NoPersona::PersonaShaped`]) instead of silently demoted.
///
/// An orphan spec-version claim (version without a persona claim)
/// binds nothing: the persona claim is the authority anchor.
pub fn resolve_persona(
    persona_claim: Option<&str>,
    spec_version_claim: Option<&str>,
    operations: &std::collections::HashSet<String>,
    tools: &[String],
    current_spec_version: &str,
    legacy_shape_fallback: bool,
) -> PersonaResolution {
    let shape_spec = persona_for_capabilities(operations, tools);
    let claimed_spec = persona_claim.and_then(persona);
    let version_match = spec_version_claim == Some(current_spec_version);
    // The shape agreement, per `decide`'s contract: for claim-bearing
    // tokens, whether the shape agrees with the CLAIMED persona (konro
    // mints stamp the spec's exact sets, and a delegated mint fails
    // closed rather than narrowing — so a disagreeing shape was never
    // a konro mint; names are the registry's unique keys); for
    // claim-less tokens, whether the shape matches any persona at all
    // (the legacy bridge's grandfathering question).
    let shape_match = if persona_claim.is_some() {
        match (claimed_spec, shape_spec) {
            (Some(claimed), Some(shaped)) => claimed.name == shaped.name,
            _ => false,
        }
    } else {
        shape_spec.is_some()
    };
    match decide(
        persona_claim.is_some(),
        claimed_spec.is_some(),
        version_match,
        shape_match,
        legacy_shape_fallback,
    ) {
        Decision::Persona => PersonaResolution::Persona(claimed_spec.expect("checked")),
        Decision::Legacy => PersonaResolution::Legacy(shape_spec.expect("checked")),
        Decision::ReMint => PersonaResolution::ReMint {
            spec: claimed_spec.expect("checked"),
            token_version: spec_version_claim.map(str::to_string),
            current_version: current_spec_version.to_string(),
        },
        Decision::Default => PersonaResolution::Default(match (persona_claim, claimed_spec) {
            (Some(_), Some(spec)) => NoPersona::ShapeMismatch(spec),
            (Some(name), None) => NoPersona::UnknownPersona(name.to_string()),
            (None, _) => match shape_spec {
                Some(spec) => NoPersona::PersonaShaped(spec),
                None => NoPersona::NoClaim,
            },
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use noren_auth::identity::Ed25519Signer;

    /// A root token sufficient for every persona (ring 0, all ops,
    /// all tools) — the harness's master identity.
    fn sufficient_root(signer: &Ed25519Signer) -> CapabilityPayload {
        build_payload(
            signer.did(),
            signer.did(),
            cap(
                &["/**"],
                &[
                    "read",
                    "write",
                    "search",
                    "list",
                    "shell.exec",
                    "ssh.exec",
                    "web.fetch",
                    "sqlite.query",
                    "image.generate",
                    "git.status",
                    "git.commit",
                    "git.push",
                    "gh.issue.create",
                    "gh.issue.comment",
                    "gh.issue.read",
                    "gh.issue.close",
                    "lease.claim",
                    "lease.touch",
                    "lease.release",
                    "agent.spawn",
                ],
                &["*"],
            ),
            0,
            12 * 3600,
        )
    }

    #[test]
    fn registry_has_all_six_personas() {
        let names: Vec<&str> = personas().iter().map(|p| p.name).collect();
        assert_eq!(
            names,
            vec![
                "orchestrator",
                "engineer",
                "auditor",
                "researcher",
                "writer",
                "designer"
            ]
        );
    }

    #[test]
    fn unknown_persona_is_none() {
        assert!(persona("nonexistent").is_none());
        assert!(persona("").is_none());
    }

    #[test]
    fn ring_ladder_is_monotonic() {
        // Root is 0; every persona ring >= 1 (delegable from root).
        // Orchestrator is the most privileged persona; auditor/
        // researcher/designer the least.
        assert_eq!(persona("orchestrator").unwrap().ring, 1);
        assert_eq!(persona("engineer").unwrap().ring, 2);
        assert_eq!(persona("writer").unwrap().ring, 2);
        for name in ["auditor", "researcher", "designer"] {
            assert_eq!(persona(name).unwrap().ring, 3, "{name}");
        }
    }

    #[test]
    fn orchestrator_envelope_covers_every_dispatchable_persona() {
        // The dispatch authority must hold what it grants: every
        // persona's ops and tools must be a subset of the
        // orchestrator's, or konro_dispatch's delegated mint fails
        // closed for that persona (found live by the dogfood wave:
        // the original set could dispatch only auditors).
        let orch = persona("orchestrator").unwrap();
        let orch_ops: std::collections::HashSet<&String> =
            orch.capability.operations.iter().collect();
        for spec in personas() {
            for op in &spec.capability.operations {
                assert!(
                    orch_ops.contains(op),
                    "orchestrator must cover {op} to dispatch {}",
                    spec.name
                );
            }
            for tool in &spec.capability.tools {
                assert!(
                    orch.capability.tools.iter().any(|t| t == tool || t == "*"),
                    "orchestrator must cover tool {tool} to dispatch {}",
                    spec.name
                );
            }
        }
    }

    #[test]
    fn shell_holders_grant_the_exec_run_tool() {
        // noren's shell tool IS exec_run (the OpenShell seam); the
        // shell.exec op without a matching tool glob was a grant with
        // no callable path (found at gateway wiring, konro #1 step 2).
        for name in ["engineer", "researcher", "writer"] {
            let spec = persona(name).unwrap();
            assert!(
                spec.capability.tools.iter().any(|t| t == "exec_run"),
                "{name} must grant exec_run"
            );
        }
        // Orchestrator holds the wildcard; auditor/designer hold no
        // shell at all (by construction, not by glob).
        assert!(
            persona("orchestrator")
                .unwrap()
                .capability
                .tools
                .contains(&"*".to_string())
        );
        for name in ["auditor", "designer"] {
            let spec = persona(name).unwrap();
            assert!(!spec.capability.tools.iter().any(|t| t == "exec_run"));
            assert!(
                !spec
                    .capability
                    .operations
                    .iter()
                    .any(|op| op == "shell.exec"),
                "{name} must not hold the shell.exec op"
            );
        }
    }

    #[test]
    fn persona_for_capabilities_matches_minted_shape() {
        // A konro-minted persona token resolves back to its persona:
        // mint_persona_token stamps exactly the spec's sets, so the
        // reverse lookup is exact-set equality.
        let signer = Ed25519Signer::generate();
        for spec in personas() {
            let payload =
                mint_persona_token(spec, &signer, "did:key:zChild", spec.default_ttl, None)
                    .expect("standalone mint");
            let ops: std::collections::HashSet<String> =
                payload.cap.operations.iter().cloned().collect();
            let found = persona_for_capabilities(&ops, &payload.cap.tools);
            assert_eq!(
                found.map(|p| p.name),
                Some(spec.name),
                "minted {} must resolve back to itself",
                spec.name
            );
        }
    }

    #[test]
    fn persona_for_capabilities_rejects_foreign_shapes() {
        // A superset root (the harness's master identity) is NOT a
        // persona; free-form tokens match nothing. The root carries
        // one op no persona has, so its shape is foreign to the
        // registry (a root built with EXACTLY the orchestrator union
        // would rightly match the orchestrator — shape IS identity).
        let signer = Ed25519Signer::generate();
        let mut root = sufficient_root(&signer);
        root.cap.operations.push("admin.override".to_string());
        let ops: std::collections::HashSet<String> = root.cap.operations.iter().cloned().collect();
        assert_eq!(
            persona_for_capabilities(&ops, &root.cap.tools).map(|p| p.name),
            None
        );

        // A single added tool breaks the exact match.
        let spec = persona("engineer").unwrap();
        let mut tools = spec.capability.tools.clone();
        tools.push("extra_tool".to_string());
        let ops: std::collections::HashSet<String> =
            spec.capability.operations.iter().cloned().collect();
        assert_eq!(persona_for_capabilities(&ops, &tools).map(|p| p.name), None);
    }

    #[test]
    fn ttl_defaults_within_lease_law() {
        assert_eq!(
            persona("orchestrator").unwrap().default_ttl,
            Duration::from_secs(12 * 3600),
            "the runbook's lease ceiling"
        );
        for name in ["engineer", "auditor", "researcher", "writer", "designer"] {
            let ttl = persona(name).unwrap().default_ttl;
            assert!(
                ttl <= Duration::from_secs(8 * 3600),
                "{name} within a shift"
            );
        }
    }

    #[test]
    fn check_argv_closes_the_live_bypass_battery() {
        // The dogfood wave's live battery (audit F1): every one of
        // these passed the joined-string-only check through the
        // running gateway. check_argv must deny them all.
        let policy = persona("engineer").unwrap().shell_policy.as_ref().unwrap();
        let argv = |v: &[&str]| -> Vec<String> { v.iter().map(|s| s.to_string()).collect() };
        for bypass in [
            vec!["git", "--no-pager", "reset", "--hard"],
            vec!["bash", "-c", "git reset --hard"],
            vec!["/usr/bin/git", "reset", "--hard"],
            vec!["env", "git", "reset", "--hard"],
            vec!["GIT_PAGER=cat", "/usr/bin/git", "reset", "--hard"],
            vec!["ssh", "fishtank", "git", "reset", "--hard"],
            vec!["ssh", "-t", "fishtank", "bash", "-c", "git reset --hard"],
            vec!["sh", "-c", "git push --force origin main"],
            vec!["git", "--no-pager", "push", "--force", "origin", "main"],
        ] {
            assert_eq!(
                policy.check_argv(&argv(&bypass)),
                ToolPolicy::Deny,
                "bypass not denied: {bypass:?}"
            );
        }
        // Legitimate work still passes.
        for fine in [
            vec!["git", "status"],
            vec!["git", "--no-pager", "log", "-1"],
            vec!["cargo", "test", "-p", "konro-adapters"],
            vec!["ssh", "fishtank", "uptime"],
            vec!["/usr/bin/git", "status"],
        ] {
            assert_eq!(
                policy.check_argv(&argv(&fine)),
                ToolPolicy::Allow,
                "legit denied: {fine:?}"
            );
        }
    }

    #[test]
    fn engineer_shell_policy_denies_destructive_git() {
        let spec = persona("engineer").unwrap();
        let policy = spec.shell_policy.as_ref().expect("engineer has one");
        for command in [
            "git reset --hard HEAD~1",
            "git reset",
            "git restore src/main.rs",
            "git checkout -- src/lib.rs",
            "git clean -fd",
            "git push --force origin main",
            "git push -f origin",
            "git push origin main --force",
            "git push origin +main",
            // history-rewrite closes (A2-F7):
            "git update-ref refs/heads/main abc123",
            "git reflog expire --expire=now --all",
            "git checkout HEAD~5",
            // over-blocked on purpose (fail closed):
            "git push --force-with-lease origin main",
        ] {
            assert_eq!(
                policy.check_command(command),
                ToolPolicy::Deny,
                "must deny: {command}"
            );
        }
    }

    #[test]
    fn engineer_shell_policy_allows_normal_work() {
        let spec = persona("engineer").unwrap();
        let policy = spec.shell_policy.as_ref().unwrap();
        for command in [
            "git status",
            "git commit -s -m 'add the thing'",
            "git push origin konro-adapters",
            "cargo test -p konro-adapters",
            "ssh fishtank 'uptime'",
            "gh issue view 1 --repo smgglrs-ai/konro",
        ] {
            assert_eq!(
                policy.check_command(command),
                ToolPolicy::Allow,
                "must allow: {command}"
            );
        }
    }

    #[test]
    fn researcher_and_writer_inherit_destructive_git_denies() {
        for name in ["researcher", "writer"] {
            let spec = persona(name).unwrap();
            let policy = spec.shell_policy.as_ref().expect("{name} has one");
            assert_eq!(policy.check_command("git reset --hard"), ToolPolicy::Deny);
            assert_eq!(policy.check_command("grep -rn foo src/"), ToolPolicy::Allow);
        }
    }

    #[test]
    fn auditor_has_no_shell_and_denies_writes_by_construction() {
        let spec = persona("auditor").unwrap();
        assert!(
            !spec.capability.operations.iter().any(|o| o == "shell.exec"),
            "personas.md: read, grep, gh-api read, issue-commenting only"
        );
        assert!(spec.shell_policy.is_none());
        let tools = ToolPermissions::new(spec.tool_rules.clone(), ToolPolicy::Deny);
        assert_eq!(tools.check("file_write"), ToolPolicy::Deny);
        assert_eq!(tools.check("file_edit"), ToolPolicy::Deny);
        assert_eq!(tools.check("git_status"), ToolPolicy::Deny);
        assert_eq!(tools.check("shell_exec"), ToolPolicy::Deny);
        assert_eq!(
            tools.check("file_read"),
            ToolPolicy::Deny,
            "default deny: only the capability allowlist grants"
        );
    }

    #[test]
    fn auditor_cannot_gain_write_through_minting() {
        let spec = persona("auditor").unwrap();
        assert!(
            !spec.capability.operations.iter().any(|o| o == "write"),
            "write never requested, never granted"
        );
        assert!(
            !spec
                .capability
                .operations
                .iter()
                .any(|o| o.starts_with("git."))
        );
    }

    #[test]
    fn designer_paid_tier_is_never_granted() {
        let spec = persona("designer").unwrap();
        assert!(spec.capability.credentials.is_empty());
        let signer = Ed25519Signer::generate();
        let root = sufficient_root(&signer);
        let token = mint_persona_token(
            spec,
            &signer,
            "did:persona:designer",
            Duration::from_secs(3600),
            Some(&root),
        )
        .unwrap();
        assert!(token.cap.credentials.is_empty());
    }

    #[test]
    fn mint_engineer_from_sufficient_root_attenuates_validly() {
        let signer = Ed25519Signer::generate();
        let root = sufficient_root(&signer);
        let spec = persona("engineer").unwrap();
        let child = mint_persona_token(
            spec,
            &signer,
            "did:persona:engineer",
            Duration::from_secs(3600),
            Some(&root),
        )
        .unwrap();
        assert_eq!(child.ring, 2);
        assert_eq!(child.cap.operations.first().unwrap(), "read");
        assert!(validate_persona_delegation(&root, &child).is_ok());
    }

    #[test]
    fn mint_from_insufficient_root_fails_closed() {
        let signer = Ed25519Signer::generate();
        // Root without git.commit: engineer cannot be minted from it.
        let weak_root = build_payload(
            signer.did(),
            signer.did(),
            cap(&["/**"], &["read"], &["file_*"]),
            0,
            3600,
        );
        let spec = persona("engineer").unwrap();
        let err = mint_persona_token(
            spec,
            &signer,
            "did:persona:engineer",
            Duration::from_secs(3600),
            Some(&weak_root),
        )
        .unwrap_err();
        assert!(err.to_string().contains("escalation"));
    }

    #[test]
    fn orchestrator_cannot_be_minted_below_engineer() {
        let signer = Ed25519Signer::generate();
        let root = sufficient_root(&signer);
        let engineer = mint_persona_token(
            persona("engineer").unwrap(),
            &signer,
            "did:persona:engineer",
            Duration::from_secs(3600),
            Some(&root),
        )
        .unwrap();
        let err = mint_persona_token(
            persona("orchestrator").unwrap(),
            &signer,
            "did:persona:orchestrator",
            Duration::from_secs(3600),
            Some(&engineer),
        )
        .unwrap_err();
        assert!(err.to_string().contains("ring escalation"));
    }

    #[test]
    fn minted_child_expiry_capped_by_parent() {
        let signer = Ed25519Signer::generate();
        let root = sufficient_root(&signer); // 12h
        let child = mint_persona_token(
            persona("writer").unwrap(),
            &signer,
            "did:persona:writer",
            Duration::from_secs(99 * 3600),
            Some(&root),
        )
        .unwrap();
        assert!(child.exp <= root.exp, "child cannot outlive parent");
    }

    #[test]
    fn delegated_mint_carries_the_parents_bindings() {
        // NAVRA-177 / D4 (noren #16 item 6): konro_dispatch feeds a
        // provenance-bearing parent into this mint — the child must
        // CARRY the parent's audience binding and on-behalf-of
        // identity, link the parent's REAL nonce, and extend the act
        // chain (never launder a binding away, never reset the depth
        // counter). noren's konro_dispatch rows prove the seam from
        // the server side; this row pins it on konro's own surface,
        // where a noren-auth carry regression would otherwise hide
        // behind a green konro battery.
        let signer = Ed25519Signer::generate();
        let mut root = sufficient_root(&signer);
        root.aud = Some("https://noren.example.com".to_string());
        root.obo = Some(noren_auth::auth::capability::OboIdentity {
            sub: "human@example.com".to_string(),
            iss: "https://idp.example.com".to_string(),
            auth_time: None,
        });
        let child = mint_persona_token(
            persona("engineer").unwrap(),
            &signer,
            "did:persona:engineer",
            Duration::from_secs(3600),
            Some(&root),
        )
        .unwrap();
        assert_eq!(child.aud.as_deref(), Some("https://noren.example.com"));
        assert_eq!(child.obo, root.obo, "the on-behalf-of identity carries");
        assert_eq!(child.parent, Some(root.nonce), "the real parent nonce");
        assert_eq!(
            child.act_chain.len(),
            root.act_chain.len() + 1,
            "the chain extends by the hop"
        );
        assert!(validate_persona_delegation(&root, &child).is_ok());
    }

    #[test]
    fn validate_persona_delegation_rejects_binding_laundering() {
        // NAVRA-177 / D4: a child that DROPS its parent's audience or
        // on-behalf-of identity launders the token out of its
        // bindings; a child REBOUND to a different server is a scope
        // transition. The wrapper must reject all three. Each mutated
        // child keeps everything else legal (parent link, ring,
        // expiry, grants), so the error isolates the carry law — the
        // drops are the only mutation.
        let signer = Ed25519Signer::generate();
        let mut root = sufficient_root(&signer);
        root.aud = Some("https://noren.example.com".to_string());
        root.obo = Some(noren_auth::auth::capability::OboIdentity {
            sub: "human@example.com".to_string(),
            iss: "https://idp.example.com".to_string(),
            auth_time: None,
        });
        let child = mint_persona_token(
            persona("engineer").unwrap(),
            &signer,
            "did:persona:engineer",
            Duration::from_secs(3600),
            Some(&root),
        )
        .unwrap();

        let mut aud_drop = child.clone();
        aud_drop.aud = None;
        let err = validate_persona_delegation(&root, &aud_drop).unwrap_err();
        assert!(err.to_string().contains("audience drop"), "got: {err}");

        let mut aud_rebind = child.clone();
        aud_rebind.aud = Some("https://other.example.com".to_string());
        let err = validate_persona_delegation(&root, &aud_rebind).unwrap_err();
        assert!(err.to_string().contains("audience mismatch"), "got: {err}");

        let mut obo_drop = child.clone();
        obo_drop.obo = None;
        let err = validate_persona_delegation(&root, &obo_drop).unwrap_err();
        assert!(err.to_string().contains("obo drop"), "got: {err}");
    }

    #[test]
    fn standalone_mint_is_self_consistent() {
        let signer = Ed25519Signer::generate();
        let spec = persona("researcher").unwrap();
        let token = mint_persona_token(
            spec,
            &signer,
            "did:persona:researcher",
            Duration::from_secs(1800),
            None,
        )
        .unwrap();
        assert_eq!(token.ring, 3);
        assert!(token.cap.operations.contains(&"web.fetch".to_string()));
        assert!(token.parent.is_none());
    }

    #[test]
    fn persona_tokens_roundtrip_through_the_wire_format() {
        use noren_auth::auth::capability::{decode_token, encode_token};
        let signer = Ed25519Signer::generate();
        let spec = persona("engineer").unwrap();
        let payload = mint_persona_token(
            spec,
            &signer,
            "did:persona:engineer",
            Duration::from_secs(3600),
            None,
        )
        .unwrap();
        let token = encode_token(&payload, &signer).unwrap();
        let decoded = decode_token(&token, &signer).unwrap();
        assert_eq!(decoded.sub, "did:persona:engineer");
        assert_eq!(decoded.ring, spec.ring);
        assert_eq!(decoded.nonce, payload.nonce);
    }

    #[test]
    fn persona_capability_sets_do_not_invent_ops() {
        // Every operation in every persona comes from the personas.md
        // tool lists or the adapters' own tool surface (lease.*,
        // gh.issue.*, agent.spawn, image.generate, web.fetch,
        // sqlite.query, ssh.exec, shell.exec, git.status/commit/push,
        // read/write/search/list). This test pins the vocabulary so a
        // new op is a conscious act.
        let known: &[&str] = &[
            "read",
            "write",
            "search",
            "list",
            "shell.exec",
            "ssh.exec",
            "web.fetch",
            "sqlite.query",
            "image.generate",
            "git.status",
            "git.commit",
            "git.push",
            "gh.issue.create",
            "gh.issue.comment",
            "gh.issue.read",
            "gh.issue.close",
            "lease.claim",
            "lease.touch",
            "lease.release",
            "agent.spawn",
        ];
        for p in personas() {
            for op in &p.capability.operations {
                assert!(
                    known.contains(&op.as_str()),
                    "{}: unknown operation {op} — extend the vocabulary deliberately",
                    p.name
                );
            }
        }
    }

    // --- KONRO-002: spec versioning + provenance-bound resolution ---

    /// Hash the live registry through the pure function — the
    /// sanity anchor for the rest of the battery.
    #[test]
    fn spec_version_is_a_stable_hex_hash() {
        let v = spec_version_for(registry());
        assert_eq!(v.len(), 64, "SHA-256 hex");
        assert!(v.chars().all(|c| c.is_ascii_hexdigit()), "{v}");
        assert_eq!(v, spec_version(), "the live wrapper hashes the registry");
        assert_eq!(v, spec_version_for(registry()), "deterministic");
    }

    #[test]
    fn spec_version_is_order_independent() {
        // Canonicalization: registry order and per-axis order must
        // not change the hash (sorted by name, sorted per axis).
        let mut reversed: Vec<PersonaSpec> = personas().to_vec();
        reversed.reverse();
        assert_eq!(spec_version_for(registry()), spec_version_for(&reversed));
    }

    #[test]
    fn any_authority_relevant_spec_edit_changes_the_hash() {
        // The b5da5f5c class closes ONLY if every authority-relevant
        // edit moves the hash. Mutate one field per row and pin the
        // change: ops, tools, ring, TTL, tool rules, shell policy.
        let baseline = spec_version_for(registry());
        let mut edited = personas().to_vec();
        edited[1].capability.operations.push("new.op".to_string());
        assert_ne!(baseline, spec_version_for(&edited), "ops edit");
        let mut edited = personas().to_vec();
        edited[1].capability.tools.push("new_tool".to_string());
        assert_ne!(baseline, spec_version_for(&edited), "tools edit");
        let mut edited = personas().to_vec();
        edited[1].ring = 1;
        assert_ne!(baseline, spec_version_for(&edited), "ring edit");
        let mut edited = personas().to_vec();
        edited[1].default_ttl += Duration::from_secs(1);
        assert_ne!(baseline, spec_version_for(&edited), "ttl edit");
        let mut edited = personas().to_vec();
        edited[1].tool_rules.push(ToolRule {
            tool: "new_*".to_string(),
            policy: ToolPolicy::Deny,
        });
        assert_ne!(baseline, spec_version_for(&edited), "tool-rule edit");
        let mut edited = personas().to_vec();
        let policy = edited[1]
            .shell_policy
            .as_ref()
            .expect("engineer has one")
            .clone();
        let mut rules = policy.rules().to_vec();
        rules.push(ToolRule {
            tool: "git newdeny*".to_string(),
            policy: ToolPolicy::Deny,
        });
        edited[1].shell_policy = Some(ShellPolicy::from_rules(rules, policy.default_policy()));
        assert_ne!(baseline, spec_version_for(&edited), "shell-policy edit");
        let mut edited = personas().to_vec();
        edited[1].shell_policy = None;
        assert_ne!(baseline, spec_version_for(&edited), "shell-policy removal");
        // Model routing is registry content (rung C): a model edit
        // invalidates standing tokens exactly like any other
        // authority-relevant edit.
        let mut edited = personas().to_vec();
        edited[1].model = Some("other/provider#variant");
        assert_ne!(baseline, spec_version_for(&edited), "model edit");
        // A content-identical pass is still the same hash.
        assert_eq!(baseline, spec_version_for(registry()));
    }

    fn ops_set(spec: &PersonaSpec) -> std::collections::HashSet<String> {
        spec.capability.operations.iter().cloned().collect()
    }

    #[test]
    fn mint_provenance_grants_persona_authority() {
        // The positive row: a claim-bearing, version-current,
        // shape-agreeing token resolves to its persona.
        let version = spec_version();
        for spec in personas() {
            let r = resolve_persona(
                Some(spec.name),
                Some(&version),
                &ops_set(spec),
                &spec.capability.tools,
                &version,
                false,
            );
            match r {
                PersonaResolution::Persona(found) => assert_eq!(found.name, spec.name),
                other => panic!("{} resolved to {other}", spec.name),
            }
        }
    }

    #[test]
    fn forged_persona_shape_gets_default_never_persona() {
        // THE S7 PENTEST ROW (konro #2, finding F4): a token minted
        // OUTSIDE mint_persona_token, carrying the orchestrator's
        // EXACT 20-op union and ["*"] tools but NO persona claim,
        // passed the shape-matching shell gate live (the pentest's
        // destructive-git command was not denied). Provenance-bound
        // resolution must send it to the caller's default — never to
        // the orchestrator's `shell_policy: None`.
        let version = spec_version();
        for spec in personas() {
            let r = resolve_persona(
                None,
                None,
                &ops_set(spec),
                &spec.capability.tools,
                &version,
                false,
            );
            match r {
                PersonaResolution::Default(NoPersona::PersonaShaped(s)) => {
                    assert_eq!(s.name, spec.name, "annotated as persona-shaped")
                }
                other => panic!(
                    "forged {} shape must resolve to Default(PersonaShaped), got {other}",
                    spec.name
                ),
            }
        }
        // The orchestrator row is the exploit itself: the resolution
        // must never hand back the orchestrator spec (whose
        // shell_policy is None — no command denies at all).
        let orch = persona("orchestrator").unwrap();
        let r = resolve_persona(
            None,
            None,
            &ops_set(orch),
            &orch.capability.tools,
            &version,
            false,
        );
        assert!(!matches!(
            r,
            PersonaResolution::Persona(_) | PersonaResolution::Legacy(_)
        ));
        // And the loud signal names the shape it saw.
        let msg = r.to_string();
        assert!(msg.contains("orchestrator"), "{msg}");
        assert!(msg.to_lowercase().contains("forgery"), "{msg}");
    }

    #[test]
    fn plain_non_persona_callers_resolve_to_default_no_claim() {
        // The pentest's `plain` token (ops [read, write], tools
        // [file_read, exec_run], no persona shape): the ordinary
        // fall — default policy, reason NoClaim (not loud, just
        // default).
        let mut ops = std::collections::HashSet::new();
        ops.insert("read".to_string());
        ops.insert("write".to_string());
        let r = resolve_persona(
            None,
            None,
            &ops,
            &["file_read".to_string(), "exec_run".to_string()],
            &spec_version(),
            false,
        );
        assert!(matches!(r, PersonaResolution::Default(NoPersona::NoClaim)));
    }

    #[test]
    fn stale_spec_version_demands_re_mint_loudly() {
        // Acceptance: a spec edit invalidates standing tokens with a
        // RE-MINT-NAMING error (the loud replacement for b5da5f5c's
        // silent demotion). The token carries a claim but was minted
        // against an older registry.
        let engineer = persona("engineer").unwrap();
        let r = resolve_persona(
            Some("engineer"),
            Some("deadbeef0000old"),
            &ops_set(engineer),
            &engineer.capability.tools,
            &spec_version(),
            false,
        );
        match &r {
            PersonaResolution::ReMint {
                spec,
                token_version,
                current_version,
            } => {
                assert_eq!(spec.name, "engineer");
                assert_eq!(token_version.as_deref(), Some("deadbeef0000old"));
                assert_eq!(current_version, &spec_version());
            }
            other => panic!("stale version must demand re-mint, got {other}"),
        }
        // The error names the persona and the re-mint.
        let msg = r.to_string();
        assert!(msg.contains("engineer"), "{msg}");
        assert!(msg.to_lowercase().contains("re-mint"), "{msg}");
        assert!(msg.contains("deadbeef0000old"), "{msg}");
    }

    #[test]
    fn unstamped_claim_demands_re_mint() {
        // A persona claim without a spec-version stamp: half-stamped,
        // never a konro mint (mint stamps both) — the re-mint error
        // names it as unstamped.
        let engineer = persona("engineer").unwrap();
        let r = resolve_persona(
            Some("engineer"),
            None,
            &ops_set(engineer),
            &engineer.capability.tools,
            &spec_version(),
            false,
        );
        match &r {
            PersonaResolution::ReMint { token_version, .. } => {
                assert!(token_version.is_none());
            }
            other => panic!("unstamped claim must demand re-mint, got {other}"),
        }
        assert!(r.to_string().contains("<unstamped>"), "{}", r);
    }

    #[test]
    fn unknown_persona_claim_fails_closed() {
        // A claim naming a persona the registry does not carry
        // (registry removed it, or a forged claim): no authority,
        // and the signal names the ghost.
        let mut ops = std::collections::HashSet::new();
        ops.insert("read".to_string());
        let r = resolve_persona(
            Some("ghost"),
            Some(&spec_version()),
            &ops,
            &["file_read".to_string()],
            &spec_version(),
            false,
        );
        match &r {
            PersonaResolution::Default(NoPersona::UnknownPersona(name)) => {
                assert_eq!(name, "ghost");
            }
            other => panic!("unknown claim must fail closed, got {other}"),
        }
        assert!(r.to_string().contains("ghost"), "{}", r);
    }

    #[test]
    fn claim_shape_mismatch_fails_closed() {
        // A token claiming "engineer" but carrying the orchestrator's
        // shape: konro mints stamp the spec's exact sets, so this is
        // a forged/corrupted claim — default, never the claimed
        // persona's policy.
        let orch = persona("orchestrator").unwrap();
        let r = resolve_persona(
            Some("engineer"),
            Some(&spec_version()),
            &ops_set(orch),
            &orch.capability.tools,
            &spec_version(),
            false,
        );
        match &r {
            PersonaResolution::Default(NoPersona::ShapeMismatch(spec)) => {
                assert_eq!(spec.name, "engineer");
            }
            other => panic!("claim/shape mismatch must fail closed, got {other}"),
        }
    }

    #[test]
    fn legacy_bridge_grandfathers_standing_tokens() {
        // The EXPLICIT grandfathering path (the round's original
        // scope: wire changes land with a grandfathering path for
        // standing tokens): with the bridge ON, a claim-less standing
        // token keeps persona authority — loudly (Legacy, not
        // Persona). With it OFF (the secure default), the same token
        // gets the default + the loud PersonaShaped signal.
        let engineer = persona("engineer").unwrap();
        let ops = ops_set(engineer);
        let tools = engineer.capability.tools.clone();
        let bridged = resolve_persona(None, None, &ops, &tools, &spec_version(), true);
        match bridged {
            PersonaResolution::Legacy(spec) => assert_eq!(spec.name, "engineer"),
            other => panic!("bridge must grandfather, got {other}"),
        }
        assert!(bridged.to_string().contains("LEGACY"), "{bridged}");
        let secured = resolve_persona(None, None, &ops, &tools, &spec_version(), false);
        assert!(matches!(
            secured,
            PersonaResolution::Default(NoPersona::PersonaShaped(_))
        ));
    }

    #[test]
    fn orphan_version_claim_binds_nothing() {
        // A spec-version stamp without a persona claim is inert: the
        // persona claim is the authority anchor.
        let engineer = persona("engineer").unwrap();
        let r = resolve_persona(
            None,
            Some(&spec_version()),
            &ops_set(engineer),
            &engineer.capability.tools,
            &spec_version(),
            false,
        );
        assert!(matches!(
            r,
            PersonaResolution::Default(NoPersona::PersonaShaped(_))
        ));
    }

    #[test]
    fn resolution_survives_the_wire_shape_of_resolved_capabilities() {
        // The seam hands resolution exactly what
        // `ResolvedCapabilities` carries: a HashSet of operations and
        // a Vec of tools. Duplicate tools (a wire artifact) must not
        // flip the shape match either way — the matcher set-ifies.
        let engineer = persona("engineer").unwrap();
        let mut tools = engineer.capability.tools.clone();
        tools.push("git_*".to_string()); // duplicate
        let r = resolve_persona(
            Some("engineer"),
            Some(&spec_version()),
            &ops_set(engineer),
            &tools,
            &spec_version(),
            false,
        );
        assert!(matches!(r, PersonaResolution::Persona(_)));
    }

    /// KONRO-002: the mint stamps the claims; resolution closes the
    /// loop end-to-end (the acceptance rows, konro #2).
    #[test]
    fn minted_tokens_carry_the_provenance_claims() {
        // Acceptance 1: minted tokens carry the spec version + the
        // persona claim — standalone AND delegated (children of a
        // persona parent get fresh claims, never inherited).
        let signer = Ed25519Signer::generate();
        let version = spec_version();
        for spec in personas() {
            let standalone =
                mint_persona_token(spec, &signer, "did:key:zChild", spec.default_ttl, None)
                    .expect("standalone mint");
            assert_eq!(
                standalone.persona.as_deref(),
                Some(spec.name),
                "{}",
                spec.name
            );
            assert_eq!(standalone.spec_version.as_deref(), Some(version.as_str()));

            let root = sufficient_root(&signer);
            let delegated = mint_persona_token(
                spec,
                &signer,
                "did:key:zChild2",
                spec.default_ttl,
                Some(&root),
            )
            .expect("delegated mint");
            assert_eq!(
                delegated.persona.as_deref(),
                Some(spec.name),
                "{}",
                spec.name
            );
            assert_eq!(delegated.spec_version.as_deref(), Some(version.as_str()));
        }
    }

    #[test]
    fn claims_survive_the_wire_roundtrip() {
        use noren_auth::auth::capability::{decode_token, encode_token};
        let signer = Ed25519Signer::generate();
        let spec = persona("writer").unwrap();
        let payload = mint_persona_token(
            spec,
            &signer,
            "did:persona:writer",
            Duration::from_secs(3600),
            None,
        )
        .unwrap();
        let token = encode_token(&payload, &signer).unwrap();
        let decoded = decode_token(&token, &signer).unwrap();
        assert_eq!(decoded.persona.as_deref(), Some("writer"));
        assert_eq!(
            decoded.spec_version.as_deref(),
            Some(spec_version().as_str())
        );
    }

    #[test]
    fn minted_tokens_resolve_by_provenance() {
        // The full positive loop: mint -> resolve -> Persona. The
        // claim, not the shape, is the authority (the shape agrees —
        // it always does for a konro mint — but resolution reads the
        // claims first).
        let signer = Ed25519Signer::generate();
        for spec in personas() {
            let payload =
                mint_persona_token(spec, &signer, "did:key:zChild", spec.default_ttl, None)
                    .expect("mint");
            let ops: std::collections::HashSet<String> =
                payload.cap.operations.iter().cloned().collect();
            let r = resolve_persona(
                payload.persona.as_deref(),
                payload.spec_version.as_deref(),
                &ops,
                &payload.cap.tools,
                &spec_version(),
                false,
            );
            match r {
                PersonaResolution::Persona(found) => assert_eq!(found.name, spec.name),
                other => panic!("{}: {other}", spec.name),
            }
        }
    }

    #[test]
    fn a_spec_edit_invalidates_minted_tokens_with_a_re_mint_error() {
        // Acceptance 3, end-to-end: a token minted against the
        // CURRENT registry, resolved against an EDITED registry (its
        // version hash moved) — the standing token is invalidated
        // with the re-mint-naming error, never silently demoted.
        let signer = Ed25519Signer::generate();
        let spec = persona("engineer").unwrap();
        let payload = mint_persona_token(
            spec,
            &signer,
            "did:persona:engineer",
            Duration::from_secs(3600),
            None,
        )
        .unwrap();
        let ops: std::collections::HashSet<String> =
            payload.cap.operations.iter().cloned().collect();
        // The registry after a hypothetical spec edit: mutate one
        // engineer authority field and hash the edited set.
        let mut edited = personas().to_vec();
        let eng = edited.iter_mut().find(|p| p.name == "engineer").unwrap();
        eng.capability.operations.push("git.tag".to_string());
        let edited_version = spec_version_for(&edited);
        assert_ne!(
            edited_version,
            payload.spec_version.as_deref().unwrap(),
            "the edit moved the hash"
        );
        let r = resolve_persona(
            payload.persona.as_deref(),
            payload.spec_version.as_deref(),
            &ops,
            &payload.cap.tools,
            &edited_version,
            false,
        );
        match &r {
            PersonaResolution::ReMint {
                spec,
                token_version,
                ..
            } => {
                assert_eq!(spec.name, "engineer");
                assert_eq!(token_version.as_deref(), payload.spec_version.as_deref());
            }
            other => panic!("spec edit must demand re-mint, got {other}"),
        }
        assert!(r.to_string().to_lowercase().contains("re-mint"), "{}", r);
    }
}

#[cfg(kani)]
mod kani_proofs {
    use super::*;

    /// KONRO-002's security invariant, proven over the FULL input
    /// space (konro #2; the count gate's 31st harness — the first on
    /// konro-adapters, justified on konro #1): with the legacy
    /// bridge OFF, persona authority requires the complete claim
    /// chain — a shape match alone (the S7 pentest's forged
    /// orchestrator) can never grant it — and the loud re-mint error
    /// fires exactly on claim-bearing, registry-known, stale-version
    /// tokens.
    #[kani::proof]
    fn authority_requires_the_claim_chain() {
        let has_claim: bool = kani::any();
        let persona_found: bool = kani::any();
        let version_match: bool = kani::any();
        let shape_match: bool = kani::any();
        let legacy_shape_fallback: bool = kani::any();

        let d = decide(
            has_claim,
            persona_found,
            version_match,
            shape_match,
            legacy_shape_fallback,
        );

        // Authority under the secure default requires the full chain.
        if !legacy_shape_fallback && matches!(d, Decision::Persona | Decision::Legacy) {
            assert!(has_claim && persona_found && version_match && shape_match);
        }
        // Under the explicit bridge, authority is claim-chained OR
        // the grandfathered shape path — never anything else.
        if legacy_shape_fallback && matches!(d, Decision::Persona | Decision::Legacy) {
            assert!((has_claim && persona_found && version_match && shape_match) || shape_match);
        }
        // The re-mint error: exactly the claim-bearing, known,
        // stale-version case — never claim-less, never current.
        if matches!(d, Decision::ReMint) {
            assert!(has_claim && persona_found && !version_match);
        }
        // Claim-less tokens never reach provenance-bound authority;
        // under the bridge they can only reach Legacy.
        if !has_claim {
            assert!(matches!(d, Decision::Legacy | Decision::Default));
            if matches!(d, Decision::Legacy) {
                assert!(legacy_shape_fallback && shape_match);
            }
        }
        // Claim-bearing tokens never reach the grandfathering path.
        if has_claim && matches!(d, Decision::Legacy) {
            assert!(false);
        }
    }
}
