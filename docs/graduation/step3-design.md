# Konro #1 step 3 — the move: DESIGN

Owner-sanctioned sequence (konro README): adapters (step 1, landed) → the
dogfood wave (step 2, landed, merged @ 42c6cff0) → **the move** (this
document) executing noren #3's MOVE disposition. Every claim below is
grounded in a file or a recorded audit finding; nothing here executes
without the owner's green light. The dry-run branches are
`step3-graduation` (konro) and `step3-move-dryrun` (noren).

Companion document: `step3-flip-plan.md` (the ordered execution plan).

---

## 0. Verdict up front

**The dry-run is complete and green on both branches** (fishtank,
master-granted window, 2026-12-26): the five-crate extraction compiles
with zero code surgery (rename-only), konro's workspace passes 436
tests with clippy/fmt clean and the Kani drift count at exactly 30,
and noren's post-move workspace compiles with the server's 534
bin-unit tests green (wave parity) and clippy clean. The battery
passes caught three findings — two of them are standing mechanics the
end state permanently carries (lock seeding §3, split-dependency
unification §1.3), one was a move-map gap (the cognitive_core fixture
§3) — all fixed on the branches, none blocking. Two of the recorded
step-3 inputs resolve as flip-day line items (naming, deny-set); the
other five are navra-auth surface work that does NOT block the flip
(token format unchanged; tracked as NAVRA-177). Three findings need
an owner call at flip time — the visibility question (§1.4), the
pentest substitution (§5), and the shrink's delete-vs-feature posture
(§6).

## 1. The mechanical move map

### 1.1 The payload — five crates, two forced amendments

The recorded disposition names three crates (agent + flow + adapters).
Dependency evidence forces two amendments, both covered by noren #3's own
amendment ("anything the konro graduation needs is MOVED, not cut"):

| crate | LOC | Kani harnesses | renames to | why it moves |
|---|---|---|---|---|
| navra-agent | 8,295 | 7 | konro-agent | recorded payload |
| navra-flow | 13,951 | 18 | konro-flow | recorded payload |
| konro-adapters | 3,706 | 0 | (unchanged) | recorded payload |
| navra-cognitive | 5,179 | 5 | konro-cognitive | **amendment 1**: agent + flow depend on it non-optionally (39 refs across 5 agent files incl. the tool loop; 11 refs in 2 flow files). It was on the cut list — but cutting it breaks the payload, so the amendment applies. It is a clean leaf (its only noren dep is navra-protocol). |
| navra-responses | 1,465 | 0 | **stays in noren** | **amendment 2**: navra-model (keep list) depends on it non-optionally, so it cannot be cut; konro consumes it as a git dev-dependency (agent/flow tests only). |

Total moved: 31,131 LOC, 30 Kani harnesses. Companion files that move
with the agent crate: `Dockerfile.agent`, `Dockerfile.agent-full`,
`examples/standalone-agent`, the agent-binary release machinery, and
`scripts/run-verus.sh` (copied; konro gets its own drift gate).

What noren keeps (unchanged by the move): server, auth, core, safety,
safety-hooks, protocol, model, model-hub, mcp, macros, openapi, memory,
rag, vision, voice, responses, tui, model-runtime, model-server,
kv-cache, benchmarks — the cut-list crates remain until the shrink
(§6), so the move and the shrink are separately revertible steps of one
flip.

**Preserved interfaces (deliberate):** the agent binary's `NAVRA_*` env
vars (`NAVRA_ENDPOINT`, `NAVRA_MODEL_ENDPOINT`, …) keep their names —
they are the runtime contract with the gateway, and renaming them is a
behavior change outside a mechanical move. The `did:pool:navra-agents`
test fixtures and navra-labeled k8s metadata keys likewise stay.

### 1.2 The dependency direction — the aspiration vs the mechanical feet

The landed design (konro-adapters/DESIGN.md §6) says konro depends on
noren for "exactly one thing: navra-auth"; the mandate records it as
"navra-auth + navra-protocol". The code's actual dependency feet are
wider:

```
konro-agent   → navra-protocol, navra-model, navra-auth, navra-safety-hooks
konro-flow    → konro-agent, konro-cognitive, navra-protocol, navra-model,
                navra-auth, navra-safety-hooks
konro-cognitive → navra-protocol
konro-adapters → navra-auth
(dev) konro-agent, konro-flow → navra-responses
```

Options, with costs:

- **A. Accept the feet (recommended).** konro git-deps noren for auth,
  protocol, model, safety-hooks (+responses as dev). Cost: the design's
  "exactly one thing" claim is corrected (this document does that); the
  konro TCB includes the model layer. Zero code risk — the crates move
  byte-equivalent modulo the rename. The direction stays *acyclic at the
  crate level* and konro never touches noren's gateway/server.
- **B. Surgery to shrink the feet to auth + protocol.** Severing
  navra-model (27 refs across 7 agent files — the model backend
  abstraction) and navra-safety-hooks (8 refs across 4 files — the hook
  pipeline) from the tool loop is a rewrite of the crates the org just
  dogfooded. Est. 3-5 days, high regression risk, and it contradicts
  "moves unchanged". Rejected.
- **C. Move model + safety-hooks too.** Grows the payload into the keep
  list's core. Rejected: model is the S9/tempura seam noren must keep,
  and safety-hooks is consumed by 6 noren crates.

**Recommendation: A**, recorded as a design correction. konro-adapters —
the purest graduation payload — does honor the auth(+protocol) only
feet; the wider feet belong to the agent/flow runtime.

### 1.3 The mutual coupling — both directions exist, by design

navra-server keeps its agentic-gateway integration (12 files reference
konro_agent, 8 reference konro_flow, 3 reference konro_adapters:
agent_spawn, acp_agent, team_tools, flow_execution/api/escalation,
konro_tools, exec_tools, cmd_self_harness…). noren #3's keep list keeps
navra-server whole, so the end state is:

- **konro → noren:** auth, protocol, model, safety-hooks (+dev responses)
- **noren → konro:** navra-server + benchmarks → konro-agent,
  konro-flow, konro-adapters, konro-cognitive (the server's cognitive
  edge is transient — the shrink removes it; benchmarks' is too)

This is mutual at the repo level but acyclic at the crate level, and it
is the intended shape: konro is the station, noren is the door, and the
door hosts agents that fire from the station. Cargo.lock on each side
freezes the resolved rev of the other. **One unification rule the
dry-run proved (and the battery caught):** the konro crates' own noren
dependencies resolve against the noren *git repository* — cargo treats
those and noren's path-member crates as distinct packages (same code,
two IDs), and trait seams across the two worlds fail to unify
(navra-server's `CausalGraphStore → CausalSink` cast failed with 27
E0277/E0308 errors on the first battery pass). The consuming workspace
owns the unification: noren's root Cargo.toml carries a
`[patch."https://github.com/smgglrs-ai/noren"]` section rewriting every
noren-repo-sourced dependency in the graph to its own members — one
navra-auth, one navra-model, etc., in the whole resolution. konro's
workspace needs no patch (it has no local navra-* members; its git deps
unify among themselves). Same class of rule as lock seeding: the
consumer carries the burden.

### 1.4 The visibility finding (owner call)

noren is **public**; konro is **private**. Consequences:

1. noren's CI must fetch private konro. Wired fail-closed on the
   `step3-move-dryrun` branch: a `KONRO_ACCESS_TOKEN` repo secret
   (fine-grained PAT, konro read) + a git `insteadOf` rewrite +
   `CARGO_NET_GIT_FETCH_WITH_CLI=true` in the check/build/deny jobs.
   **Creating the secret is an owner step** (credentials are owner
   class); the flip plan sequences it.
2. Anonymous cloners of public noren cannot build navra-server until
   this is resolved. Options: (a) make konro public — the org's other
   repos are public and konro contains no secrets (personas, runbook,
   agent runtime); (b) keep konro private and document the access
   requirement in noren's README; (c) feature-gate the server's konro
   integration default-off (surgery; rejected for the flip, may be
   revisited). **Recommendation: (a)** if the owner is willing — it
   eliminates the CI secret, the anonymous-clone gap, and the container
   secret wiring in one stroke. If not, (b) + the secret is the working
   fallback (already wired).

### 1.5 The Kani accounting (riding condition)

The riding condition says "the 168 Kani harnesses stay wired". The
honest current state: **no Kani harness runs in either repo's CI today**
— noren's ci.yml has no Kani job; the harnesses run in fishtank
batteries under memory caps (org policy). The 168 split:

| disposition | harnesses | where |
|---|---|---|
| move | 30 | konro-agent 7, konro-flow 18, konro-cognitive 5 |
| stay | 106 | auth 49, protocol 19, safety-hooks 11, safety 10, core 7, model-hub 4, server 3, model 3 |
| ride the cut list | 32 | kv-cache 16, model-runtime 6, memory 5, voice 3, rag 2 |

Mechanism (both repos, on the branches now): a **CI drift gate** that
counts `#[kani::proof]` and fails on deviation from the recorded number
(konro: 30 — wired in konro's ci.yml; noren: the count gate for 168→
138 post-shrink is a flip-day step, since the shrink changes the
number). The drift gate enforces the accounting (an unrun harness is a
vacuous pass — a *dropped* one must at least be loud). Running the
proofs: keep on the fishtank battery where the org already caps memory;
a full `cargo kani` CI job is costed (~30-60 min/run, 16GB runners) if
the owner wants proofs in CI proper — the flip plan carries it as an
optional step. kv-cache's 16 harnesses transfer to tempura's ownership
per the consolidation ruling (noren #3); the other 16 cut-crate
harnesses die with the crates they verify — justified by the cut, and
recorded as such.

### 1.6 CI implications, both repos

**konro gains (wired on the branch):** ci.yml (Check: fmt/clippy/test/
docs; Build release; cargo-deny with the noren git-source allowance;
the Kani drift gate), container.yml (konro-agent + konro-agent-full,
the verify battery carried over: size, shell-less, static, smoke,
Trivy). The agent-binary release workflow is flip-day scope (the
binstall pkg-urls already point at konro releases after the rename).
konro's CI fetches public noren anonymously — no credentials needed.

**noren changes (wired on the branch):** workspace minus four crates;
check/build/deny fetch konro through the secret (above); container.yml
drops the two agent images (moved); release.yml drops the navra-agent
binary (moved). The **navra-server test un-exclusion** (riding
condition) is a flip-day step with its own cost: the 534 bin-unit tests
must run serialized (org rule: never parallel server test binaries) —
the CI job needs the guarded-runner port (watchdog, `--test-threads=1`
per binary); est. 1-2h wall including whatever the exclusion was
hiding.

## 2. The seven recorded inputs — decision analyses

Each recorded in the step-2 roll-up; each analyzed with a recommendation
and its cost. **None is executed by the move** — the token format and
the wire protocol are unchanged, so nothing below blocks the flip.

### D1 — the dead axes (A1-F1): enforce or drop capability `paths`/`operations`

**Finding (verified):** `handlers.rs:642-647` (tool-glob check) is the
ONLY call-time gate for capability sessions; the paths axis is consumed
only by `acl.rs:219-228`, reachable solely from the modal tools; the
operations axis has no call-time consumer. Mint-time attenuation guards
dead fields — "half the attenuation is theater."

**Options:** (a) **Enforce** — wire paths into the capability-session
tool gate (the ACL exists; key it on the token, not the permission-set
name) and check the ops axis per tool at dispatch. Cost: 2-4 days
(navra-server + navra-auth), plus care not to recreate the wave's IFC
friction (F-3: config-layered gates over-denying token-granted tools —
the token must be the authority). (b) **Drop** — remove both axes from
`CapabilitySet` + the mint path. Cost: a token-format revision (the
payload shrinks), konro-adapters' mint simplifies, and the
path-scoped-delegation capability (auditor gets `/repo/**` read, not
`/` read) is lost — permanently weakening the primitive the personas
are built on. (c) Defer (status quo, loudly recorded).

**Recommendation: (a) enforce**, as a NAVRA-177 round after the flip.
The org's whole dispatch model leans on these tokens; dropping axes to
avoid 3 days of work trades away the model's expressive core. Until
then: `cap_delegate` path/ops narrowing is cosmetic — recorded, not
silent.

### D2 — registry versioning (A1-F2)

**Finding (verified):** the persona registry is unversioned; the
mid-wave commit b5da5f5c (orchestrator envelope → 20-op union) silently
demoted every standing orchestrator token — pre-edit tokens matched no
persona and could not dispatch. Recurs on every persona-op edit;
fail-closed direction, but silent.

**Options:** (a) `spec_version` on `PersonaSpec`, stamped into the
minted token; resolution requires match; mismatch = loud re-mint error.
(b) Content-hash binding (the version IS a SHA of the canonicalized
spec set — self-verifying, no version-number bookkeeping). (c) Document
only.

**Recommendation: (a)+(b) combined** — the version value is the content
hash. Cost: ~1 day in konro-adapters (which moves with konro, so the
work lands there) + navra-auth payload extension (back-compat: absent
field = legacy shape-match, grandfathered until re-mint). The
b5da5f5c event becomes impossible to repeat silently.

### D3 — provenance binding (A1-F10 / A2-F2): shape forgery at the shell seam

**Finding (verified live):** `persona_for_capabilities` exact-matches
ops+tools, ignoring ring/issuer/mint path. Any `cap_delegate` child
minted with exactly the orchestrator's 20-op + `["*"]` shape gets
`shell_policy: None` — no command gate. "A persona is a wearable
pattern, not a provenance fact."

**Options:** (a) A `persona` claim in the signed payload: mint stamps
it, the signature makes it unforgeable, resolution reads it and the
shape lookup is deleted. (b) Issuer/mint-path binding (only
konro_dispatch-minted tokens are personas). (c) Status quo.

**Recommendation: (a)**. Cost: ~1 day (navra-auth payload +
konro-adapters mint + the navra-server ShellGate reads the claim).
(b) is strictly worse — it couples resolution to the mint entry point,
which the free-form delegate path can route around. Post-(a), shape
matching exists only as a legacy fallback for pre-re-mint tokens.

### D4 — aud/obo carry (A1-F3/F4)

**Finding (verified):** `konro_tools.rs:461` mints children with
`aud: None` from server-bound parents; `obo` (the human on-behalf-of
principal) is dropped at every reconstruction hop (`setup/tools.rs:267`,
`konro_tools.rs:459`) — "accountability severed at the first
delegation." Same bug class as the act_chain/sandbox fix (7a1aa7c7),
two fields missed.

**Recommendation: carry both.** Cost: hours-class (the fix path is
proven). `aud` binds children to the minting server (fail-closed;
aud-less standing tokens keep validating per `chain.rs:146-155` until
re-mint). `obo` propagates the human principal end-to-end — the
accountability record the audit round demanded. NAVRA-177 scope.

### D5 — chain verification (A1-F5)

**Finding (verified):** the parent link is a fabricated nonce
(`konro_tools.rs:457` — a nonce for a parent that never exists);
`validate_delegation` fails against real parents; revocation is
per-own-nonce with no cascade.

**Options:** (a) Real parent links (child.parent = the caller's actual
nonce, available at dispatch) + chain walking + a revocation registry
(state; contradicts stateless validation; a denylist the server must
consult). (b) Real links + walk-verification, no cascade (TTL +
per-token revocation remain the defense). (c) Document chains as
unverifiable-by-design.

**Recommendation: (b) now, (a) only if the threat model demands
revocation cascades.** Cost of (b): ~1 day. The org's current defenses
(short TTLs, fail-closed re-mint on spec change) make cascade a
deferred cost, not an urgent one. NAVRA-177 scope.

### D6 — file_tree/file_grep naming alignment

**Finding:** the persona specs grant `file_tree` + `file_grep`
(konro-adapters/src/personas/mod.rs:357-358, 392-393 — the AUDITOR's
explicit tool list), but navra-agent's action vocabulary is
`file_read` / `file_search` / `file_find` (action.rs:136-148). The
grants are dead names: an auditor token through the agent loop could
call no file tool. (DESIGN.md §4's claim that "navra has native
file_grep/file_tree" was wrong at posting.)

**Recommendation:** rename the AUDITOR spec's grants to
`file_read`, `file_search`, `file_find` when the crates are in konro
(both sides of the rename then live in one repo). Cost: trivial (sed +
test updates) + the DESIGN.md table correction. The glob-based
personas (engineer/researcher/writer grant `file_*`) are unaffected.
This is a **flip-day line item**, not a deferred round.

### D7 — the org-law deny-set revision (A2-F7)

**Finding (verified live):** `git update-ref`, `git reflog expire
--expire=now --all`, and detached `git checkout HEAD~5` all pass the
ShellPolicy gate; org law bans history rewrites, not just
reset/restore/checkout-clean/force. DESIGN.md's refinement already
records this as "a personas.md revision, not code" — but the deny set
lives in both: runbook/personas.md (the law text, konro repo) and
`DESTRUCTIVE_GIT_DENY` in konro-adapters/src/personas/mod.rs.

**Recommendation:** extend both at flip: personas.md's engineer law
line gains update-ref/reflog/detached-checkout;
`DESTRUCTIVE_GIT_DENY` gains `git update-ref*`, `git reflog*`,
`git checkout HEAD*` (with the `--force-with-lease` over-block note
carried forward). Cost: small (globs + test battery rows). SSH-remote
destruction (`ssh host git reset …`) is already covered by
`ShellPolicy::check_argv`'s recursive ssh check (wave-A fix), so the
gap is exactly the three local forms.

## 3. The dry-run

Branches (both pushed, neither merged):

- **konro `step3-graduation`** (from main @ 6c9827f): the workspace
  with konro-cognitive, konro-agent, konro-flow, konro-adapters;
  git deps on noren main; the ci/container/deny/lean/license surface;
  this document + the flip plan.
- **noren `step3-move-dryrun`** (from main @ 6ba64ea1): the workspace
  minus the four crates; server + benchmarks on konro git deps (branch
  `step3-graduation`, repointed at main by the flip); the CI credential
  wiring; the config-default + doc-reference updates; the status entry
  + .lean items (NAVRA-176/177).

Gates (fishtank, master-granted window, niced, one cargo invocation at
a time — all green):

- konro: `cargo test --workspace` — **436 passed, 0 failed** (incl. the
  5 cognitive loader tests and the 3 real-script lab interop tests);
  `cargo clippy --workspace -- -D warnings` — clean;
  `cargo fmt -- --check` — clean; Kani drift count — **30**, exact.
- noren: `cargo check --workspace` — green (the konro git deps resolve
  through the patch); `cargo test -p navra-server --bin navra` —
  **534 passed, 0 failed**, wave parity; `cargo clippy -p navra-server
  -p navra-benchmarks -- -D warnings` — clean.
- Locks recorded on both branches: konro's resolved against the seed
  (551 packages, ort held at rc.13); noren's freezing the konro branch
  rev (step3-graduation@1ab9564).

Three findings the battery passes surfaced (all recorded; two fixed
without code changes, one was a move-map gap the dry-run exists to
catch):

- **Lock drift:** a blank-lock resolution drifted `ort` rc.13 → rc.15
  and broke navra-model's pinned API ~500 crates into the compile —
  NOT a move defect; a resolution-semantics hazard for any fresh
  workspace. Fixed by seeding konro's Cargo.lock from noren's
  resolution (flip plan: "Standing mechanic: LOCK SEEDING").
- **fishtank `~/.cargo` is owned by a foreign container UID (525287)**
  — new git-db dirs cannot be created as the build user. All step-3
  builds use an isolated `CARGO_HOME`; the ownership repair is a
  lab-hygiene item, flagged to the master.
- **The `cognitive_core/` fixture gap:** konro-cognitive's five loader
  tests validate the ported Python prototype artifacts (25 personas,
  36 heuristics, 7 directives — 225KB, checksummed), which lived at
  NOREN's repo root, outside the crate directory. The first pass red
  on all five; the fixture now moves with the crate (konro root, where
  the tests' `../cognitive_core` candidate resolves exactly as it did
  in noren), and noren removes it. navra-server's default cognitive
  path is user-config (~/.config/navra/cognitive_core) — unaffected.

The gate evidence (numbers, machine, wall-clock) is recorded on
konro #1 with the roll-up. **Stubs: none were needed** — the extraction
compiled without owner-owed decisions. The two findings that are
owner-owed (the visibility call §1.4, the pentest substitution §5) do
not block compilation; they gate CI-on-main and the shrink's
completion, and the flip plan sequences both.

## 4. The flip plan

See `step3-flip-plan.md` — the ordered steps, wall-clock estimate, and
rollback points, executable as written on the owner's green light.

## 5. The pentest condition

noren #3's ruling (owner, 2026-12-25): no pentest has happened; an
AGENTIC pentest may substitute, or the condition is skippable with the
choice recorded. The recommendation: run the agentic round AFTER the
flip against the shrunk surface (auditor personas against
navra-server's exposed surface + the konro module's minting path, the
same discipline as wave A's audits, one dedicated round), rather than
before — the shrink changes the surface the pentest must cover, and
wave A already adversarially covered the pre-shrink gateway. Estimated
0.5-1 day as a dispatched round. The flip plan carries it as the
post-shrink step; the shrink may proceed with the pentest queued
(per the ruling).

## 6. The shrink sequencing

The shrink (keep ~127k / cut ~34k / delete ui+react stubs) is
**navra-server surgery, not crate deletion**: navra-server directly
consumes 8 of the 10 cut crates (cognitive, memory, rag, vision, voice,
tui, model-runtime, model-server). The cut crates' directories can only
be removed after the server's integration code for them is removed or
feature-gated. Order (full detail in the flip plan):

1. **model-hub URL fixes FIRST** (riding condition; the registry-2
   manifest fetch templates — the `{name}` used where the registry host
   belongs is the visible defect).
2. The move lands (the flip, above).
3. Server surgery, one cut-crate integration at a time, each with its
   tests: feature-gate or delete per module (delete recommended —
   git history is the rollback; feature-gating keeps ~34k LOC of
   maintained surface the shrink exists to remove). benchmarks'
   memory/rag/cognitive benches go with them; benchmarks itself stays
   (auxiliary, not on either list).
4. navra-server test un-exclusion in CI (riding condition).
5. The README register pass (both repos; STATUS vs GOALS grammar) +
   TESTING.md table refresh.
6. The pentest choice (§5) + the Kani accounting closure (§1.5).

kv-cache → tempura per the consolidation ruling (its 16 harnesses
transfer). The cut list as it now stands, after the two amendments:
model-runtime, memory, rag, voice, vision, tui, kv-cache, model-server
(8 crates; cognitive and responses are removed from the recorded cut
list by amendments 1 and 2 respectively).
