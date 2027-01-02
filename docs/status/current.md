# konro — status

## 2027-01-02 — the C2 dogfood wave: one runbook wave through konro+noren (konro #1, noren #3)

The direction-B arc's spike (noren #3's ruling: "navra becomes noren.
fully."), gated on C0's matrix: **can one runbook wave run without
OpenCode?** The full record — wave-in, four rung records, the
auditor's rung-D audit (a real model session's cross-agent read), the
close-out with CI run ids — is on konro #1; the spike's verdict +
graded friction log is the roll-up on noren #3. This entry cites and
summarizes.

**The rungs (C0's gap-closure rows 4/5/6 + the envelope groom), all
landed on main, CI-green:** `fc45e1f` the engineer envelope's
`issue_comment` (the op→tool gap: `gh_*` matched `gh_api_read` only);
`d46cf7c` the skills loader (SKILL.md discovery in konro-cognitive +
the agent-local `skill` tool in konro-agent); `33339f7` the commands
loader (`$ARGUMENTS` templates, fail-closed); `8248420` per-agent
model routing (PersonaSpec.model — registry content, D2-folded; the
seed config's `enmaas/glm-5.3` pins carried; konro-agent's
`model_routing.rs` grammar seam). Plus the live agent driver
(`e3210bf`/`07a22c3`/`87a5dca`): the mint_live precedent extended to
the agent layer — one real model session against a real gateway,
#[ignore]-gated, token-burn-bounded.

**The dogfood layer, all live through the gateway:** the lease
byte-compat (the gateway holds `repo-konro`; the lab script reads the
claim back identically — touch heartbeats included); the delegated
mint (`konro_dispatch` → an auditor child, provenance claims
verified); the negative gates (auditor denied `exec_run` /
`lease_claim` / `konro_dispatch` at the capability-glob gate);
byte-clean board records (`issue_comment` ×6, verified against gh);
and the FULL dogfood for the audit rung: one glm-5.3 session (3
iterations, 139k in / 58k out, 487s) that read the board, graded the
wave's claims, and posted its own record — its nine ranked gaps
(the CI-gate vacuity, the pin-is-not-a-route, the D2 overstatement)
are dispositioned in the close-out, konro #1.

**The verdict (the roll-up carries the full frame):** the wave layer
runs without OpenCode — dispatch, leases, board, gates, and one real
agent rung; the work surface does not (code-class authorship rode the
orchestrator; the interactive master session is C3's ABSENT row). The
wave server ran the CI image's static binary (`92359b3e` — extracted
from ghcr, no fishtank build needed) on the laptop, XDG-isolated,
against the real lab state dir. The friction log (the spike's second
deliverable): the capability-token discovery BLOCKER
(`hide_denied_tools`'s unknown-set arm hides everything from
`cap:token` sessions), the agent-model 504 BLOCKER (streaming — C1's
named gap — is load-bearing for long-mandate reasoning), the
three-gate config recipe (a `cap:token` permission set carrying
`tainted_write_policy: allow` + the persona's operations), the
propagation lag (registry changes need a noren rebuild to reach a
running gateway), the record seam (Q5 stands: `audit.db` stays empty
— scripted + konro-agent traffic writes no conversation layer).

**Tracked debt from the wave (the auditor's G-rows):** the
alias→wire-id mapping on the config surface + the lock re-point past
C1's `reasoning_content` fix; the call-time spec-version comparison;
the skill tool's capability threading + collision guard; the loader
edge-case rows; the delegated-path close for rung 0 (one noren
rebuild + one delegated engineer record).

## 2027-01-01 — RUSTSEC-2026-0752 cleared: the zbus 5.19.3 lock bump (main reddened by advisory-DB drift, re-greened same round)

The commit-gate round's push (`cc49125`) reddened main's
cargo-deny arm — not the round's diff, the advisory DB: **RUSTSEC-
2026-0752** (a D-Bus service deadlock in `zbus < 5.19.3`)
surfaced between 2026-12-30's green run and this round's push,
and the unchanged lock carries `zbus 5.19.2` (via noren-auth →
keyring → secret-service). Run 53127442070 on `cc49125`:
Check / Build / kani-drift all green; advisories red;
bans/licenses/sources ok.

**The fix (`7792aa3`).** Surgical `cargo update -p zbus`: zbus +
zbus_macros 5.19.2 → 5.19.3, plus the resolver's collateral
reference re-unification (windows-sys 0.61.2 → 0.52.0 in six
Windows-target-gated lists; tempfile → getrandom 0.3.4) — both
versions remain in the lock, inert on konro's Linux targets.
Exposure: konro only consumes D-Bus (the keyring client), never
serves — the deadlock is unreachable from this tree; the gate is
the gate. Battery on the bumped lock: cargo-deny 4/4 (local, the
exact CI command); `cargo test --workspace` **667/0 (5 ignored)**
— the standing baseline; `cargo doc --no-deps` green. The commit
gate's clippy arm fired on the `Cargo.lock` staging and passed —
its first real manifest-scoped run.

**CI green on `7792aa3`** (run 53128418308: Check / kani-drift /
cargo-deny / Build all success; run 53128418262: both agent
images). The hook itself needed no change — cargo-deny is
deliberately CI-class; the ruling's split is the design, not a
gap.

Cross-refs: org #10 (the round's index + the follow-up comment).
Heads-up: noren's lock carries the same `zbus 5.19.2` — the same
advisory will redden its next CI run (the org-wide exposure map:
only konro + noren lock zbus at all).

## 2027-01-01 — the commit gate: fmt/clippy/kani-count/actionlint gate konro's commits (org #10)

The owner's tool-gating ruling round (org practice 22, landed
at `org@e8b7581` on the org repo's main; org #10 is the
round's index), executed for konro. Two commits: `dfdda72`
(the debt-pass drift fix) + `1605df7` (the hook + its AGENTS.md
section); this entry is its own commit.

**The gate (`1605df7`).** `.githooks/pre-commit` mirrors
ci.yml's Check job exactly — `cargo fmt -- --check` (always;
sub-second), `cargo clippy -- -D warnings` (when the staged
set touches `*.rs`/`Cargo.toml`/`Cargo.lock`), the Kani
harness count gate (== 31, ci.yml kani-drift's own grep +
exclusions, when `*.rs` is staged), and actionlint on staged
`.github/workflows/*.yml`. Staged-file scoping keeps a
docs-only commit at fmt alone. `cargo test`/`cargo doc`
(Check), the release build, cargo-deny, Container, and the
Kani proof runs (fishtank) stay CI-class. Fail closed with the
failing check's name; `--no-verify` is forbidden for agent
commits. Setup once per clone: `git config core.hooksPath
.githooks` (set on the laptop clone).

**The debt pass (run first, so the hook lands green).** All
four gates green on `a925e60`: fmt clean; clippy `-D warnings`
clean (laptop, warm cache, 27s — the distro cargo 1.100.0 was
first on PATH); Kani count **31 exact**; actionlint clean on
both workflow files. One drift found and fixed (`dfdda72`):
AGENTS.md's battery line still said the kani-drift count was
30 — stale against ci.yml's own 31 (the 2026-12-30 KONRO-002
bump).

**Negative controls — all four arms verified fail-closed, each
throwaway torn down with `git rm --cached` + `rm`; nothing
landed (HEAD never moved during the controls):**

- **fmt** — an unformatted throwaway bin staged → commit
  blocked (exit 1) with fmt's own diff.
- **clippy** — a fmt-clean throwaway bin with an unused
  variable → the fmt arm passed, clippy's `-D warnings`
  blocked the commit with the unused-variable error.
- **kani-count** — a stray `#[kani::proof]` throwaway outside
  any crate (clippy-clean) → count 32 → blocked with the drift
  error naming the konro #1 justification discipline.
- **actionlint** — a throwaway workflow with `on:
  not-an-event` → blocked with actionlint's unknown-event
  error.

The real changes then committed cleanly through the hook:
`dfdda72`, `1605df7`, and this entry's commit — each ran the
gate; the docs-only staged sets ran fmt alone, as designed.

Cross-refs: org #10 (the ruling round's index — the per-repo
comment), konro #1 (the count-bump discipline; 31 unchanged,
no bump to justify).

## 2026-12-30 — the NAVRA-177 follow-up: the lock re-pointed to noren's landed tip, the D4 carry pinned on konro's own surface

The NAVRA-177 close's recorded follow-up (noren `#16`, final
comment: "The konro lock re-point is konro's next round, not this
one's"), executed. Two commits: `2145f9c` (the lock) + `d388d14`
(the consumption rows).

**The re-point (`2145f9c`).** konro's workspace lock pinned the
pre-round noren rev (`16b70dc6`, the KONRO-002 mint pin); noren's
own battery had proven konro-adapters against the new semantics
via its workspace patch, and this round makes konro's own tree
consume them. `cargo update -p noren-auth` moved the six noren
git packages (auth/model/protocol/responses/safety/safety-hooks)
`16b70dc6` → `ad5c53a6` — noren's landed main tip. The lock diff
is EXACTLY the six source lines: zero version churn, 181 deps
unchanged (the lock-seeding mechanic held — never re-resolved
from blank, per the standing rule in docs/graduation/
step3-flip-plan.md). Span-wise the re-point carries BOTH noren
rounds since the last pin: the F3/F5/F6 close (per-caller `/api`
surface, DirectTransport identity wiring, legacy navra-file
adoption — noren `#13`/`#14`/`#15`) and the NAVRA-177 remainder
(revocation wired fail-closed, strict audience + issuer binding,
the provenance-carrying `ResolvedCapabilities` with faithful
delegation reconstruction — noren `#16` item 6, the D4/D5 carry
laws).

**The consumption audit (the judgment the mandate asked for).**
No CODE gap: konro-adapters' delegated mint goes through
noren-auth's `build_delegated_payload`, which carries the
parent's `aud` + `obo`, links the real parent nonce, and extends
the act chain (the builder contract predates the round), and
`validate_persona_delegation` is a thin wrapper over
`validate_delegation` — the new D4 carry laws (aud/obo drop
rejected, aud rebind rejected) enforce through konro's surface
with zero call-site change; `resolve_persona` binds authority on
the mint-stamped claims (KONRO-002), orthogonal to the new
provenance fields. konro-agent/konro-flow consume only identity
+ ifc surfaces — unchanged. The GAP was konro's own rows: noren's
konro_dispatch rows prove the seam from the server side, but a
noren-auth carry regression would have hidden behind a green
konro battery.

**The rows (`d388d14`).** Two, in the delegation block's house
style: `delegated_mint_carries_the_parents_bindings` (an
aud+obo-bearing parent mints a child that carries both, links
the real nonce, extends the chain, passes the wrapper) and
`validate_persona_delegation_rejects_binding_laundering` (aud
drop / aud rebind / obo drop each fail closed — the drops are
the only mutation, so the error isolates the carry law).
Non-vacuity proven the fail-closed way, empirically at the OLD
pin before restoring `ad5c53a6` (the lock byte-identical after):
the laundering row FAILED at `16b70dc6` — "called `unwrap_err()`
on an `Ok` value": the aud-dropping child PASSED validation, the
exact D4 hole the S7 pentest recorded — and passes at
`ad5c53a6`; the carry row is green at both pins (it pins the
pre-existing builder contract konro-side, not the round's new
law). Doc lines on `mint_persona_token` +
`validate_persona_delegation` make the carry and its enforcement
explicit.

**Battery (laptop, rustup 1.101.0):** fmt clean; clippy
--workspace --all-targets `-D warnings` clean; `cargo test
--workspace` **667/0 (5 ignored)** — the 665 KONRO-002 post-mint
baseline + the 2 rows; konro-adapters lib **91/0**; Kani drift
gate **31 exact** (CI's own grep, replicated; the rows are
`#[test]`, not harnesses); cargo-deny **4/4**; `cargo doc
--no-deps` green. **CI green on `d388d14`** (run 52779771383:
Check / Build / cargo-deny / kani-drift all success). **Container
green on `d388d14`** (run 52779771350: both agent images — size,
shell-less, static, smoke, Trivy).

Cross-refs: noren `#16` (the close whose follow-up this round
executes — the close comment recorded the re-point as konro's),
konro `#1` (the bus note), konro `#2` (the mint round whose
surface the rows extend).

## 2026-12-30 — the manifest-lint debt cleared: the cargo 1.100/1.101 manifest lints silenced per their own suggestions

Minutes-class debt round, konro half only. The manifest-lint
noise class the KONRO-002-era records observed on both trees
(noren's status log noted it: redundant homepage, `publish` in
`workspace.package`) is cleared here on konro; the noren half
(navra-protocol's redundant homepage, the unused-dep warnings in
navra-auth/model/runtime, noren's workspace `publish`) stays for
noren's next round — held, not skipped.

**The findings (5, reproduced at the `4b2306d` baseline under
BOTH toolchains — 1.101.0 via the rustup shim and Fedora's
1.100.0, the ci.yml Check toolchain; the lint class is not
pin-gated):** one `cargo::unused_workspace_package_fields` —
`publish = false` in `[workspace.package]` is unused because every
member manifest declares its own `publish = false`; three
`cargo::redundant_homepage` — konro-cognitive, konro-agent,
konro-flow inherit `homepage` = `repository` = the repo URL
(konro-adapters carries neither field and was already clean).

**The fix, per each lint's own suggestion:** the workspace
`publish` field removed (the never-published rule lives in each
member manifest — unchanged); `package.homepage` removed from the
three members AND from `[workspace.package]` — dropping it from
the members alone would orphan the workspace field and mint a
fresh unused-field warning. Zero semantic change: metadata only,
`publish = false` still governs per-crate, binstall's `{ repo }`
template untouched (`repository` stays, three inheritors),
Cargo.lock byte-identical, zero version churn.

**Verification rigor (why the clean run is not vacuous):** cargo
re-emits manifest lints on every invocation including
fully-cached ones — proven on a throwaway baseline worktree
(cached re-run re-emits all 5) — so cached-silence is conclusive.
Post-fix: **zero manifest warnings under 1.101.0 AND Fedora
1.100.0** (full workspace check, both).

**Battery under 1.101.0:** fmt --check clean; clippy
--workspace --all-targets `-D warnings` zero warnings; `cargo
test --workspace` **665/0 (5 ignored)** — exact match to the
KONRO-002 post-mint baseline, zero drift; Kani drift gate **31**
(CI's own grep, replicated); cargo-deny **advisories/bans/
licenses/sources all ok**; `cargo doc --no-deps` green.

**CI green on `b5c4d28`** (run 52760175880: Check / cargo-deny /
Build / kani-drift all success — Check's own `cargo test` ran
under the Fedora 1.100 toolchain, zero manifest noise) and
**Container green on `b5c4d28`** (run 52760175634: both agent
images — size, shell-less, static, smoke, Trivy all pass; the
diff triggers it by the manifest paths filter).

Cross-ref: konro #1 (the bus note), konro #2 (the close whose
battery observed the class), org #9 (the pin that made 1.101 the
local gate toolchain).

## 2026-12-30 — the toolchain-alignment wave-in: konro's floating stable pinned to the org floor (org #9)

The owner's 2026-12-30 ruling ("align on most recent stable across
the org"; the floor is rustc 1.101.0, `4fe83d837` 2026-12-22) executed
on konro (`c10e2fd`, one alignment-class commit). The round's named
hazard — `rust-toolchain.toml`'s floating `channel = "stable"`,
resolving to whatever the host's rustup holds — is pinned to `1.101.0`
(components kept). Plumb-proof: from the repo root the rustup shim
resolves 1.101.0; from a non-repo dir the host default (a stale 1.99.1
here) — the file is the selector, the float is dead.

**The pin's true blast radius (log-evidenced):** the Dockerfile
builders are rustup-carrying images and `COPY . .` ships the toolchain
file into the build, where the shims honor it — both agent images have
been compiling under FLOATING STABLE all along, the Dockerfiles' 1.96
pins notwithstanding (run 52745867603 on `b438fcd`: both builders
auto-installed stable = 1.101.0 — `rust:1.96-bookworm` at `rustup
target add`, agent-full's cargo shim after rustup-init's 1.96
default). The pin hardens the shipped images' compiler from
floating-stable to exactly-1.101.0: zero-behavior-change today (the
last image already compiled under 1.101.0), reproducible forever
after. The 1.96 builder bases stay — they pin rustup + musl-tools +
the link env, not the effective compile; refreshing them is a
base-image round with the full Container gates, not a pin edit.

**The recorded exception (fail closed, not forced):** ci.yml
Check/Build gate under Fedora 44's dnf-packaged rust — the
distro-toolchain class carried from noren's ci.yml. Fedora's cargo
has no rustup shim (it ignores rust-toolchain.toml — the same class
as the laptop quirk) and dnf cannot offer 1.101.0 (F44 froze at the
1.100 class); putting CI on the floor means a rustup-in-container
install — its own round, not a pin edit. Recorded in-file at both
steps; the pin governs rustup hosts.

**Zero version churn** (the round's hard constraint): no tag, no
manifest/dependency/lock change, `rust-version = "1.98"` (the
consumer MSRV) untouched — the ruling pins the build toolchain, not
the MSRV. No model-hub dependency in konro's manifests or lock
(re-verified this round: zero matches across manifests + the
541-package lock) — the ruling's v0.1.3 adoption does not apply
here. The Kani surface is the grep-based drift gate only (31, exact
— replicated locally with CI's own command).

**Battery under 1.101.0** (rustup shim — plain PATH cargo is Fedora
1.100.0 and ignores the file): fmt --check clean; clippy --workspace
--all-targets `-D warnings` clean; `cargo test --workspace` **665/0**
(5 ignored) — the KONRO-002 post-mint class, zero drift. **CI green
on `c10e2fd`** (run 52757032989): Check / Build / cargo-deny /
kani-drift all success; Container not triggered by design (the paths
filter excludes this diff) — the published images remain the
`b438fcd` builds, already compiled under 1.101.0.

Cross-ref: org #9 (the wave-in comment + the ruling), konro #1 (the
arc bus note).

## 2026-12-30 — KONRO-002: the mint round — provenance-bound persona authority (konro #2, #4)

The S7 pentest measured this debt EXPLOITABLE-as-scoped (konro #2 /
F4: the persona-exact shape forged past the destructive-git shell
gate, live-proven). This round closes it per the step-3 design's
D2/D3, across both trees — the acceptance criteria on the issue are
all three met, test-pinned, and the pentest's exploit REPLAYED
against the fixed tree no longer reproduces.

**konro-adapters** (`4115b36` → `b438fcd`): `spec_version_for` /
`spec_version` — the registry content hash (D2: the version IS a
SHA-256 of the canonicalized spec set; every authority-relevant
field moves the hash, pinned per-axis). `resolve_persona` (D3) —
authority binds on the mint-stamped claims (persona + spec version),
the shape is a cross-check, never the authority; the pentest's
forged orchestrator resolves to the caller's DEFAULT policy with the
loud `PersonaShaped` signal; a stale spec version is the
re-mint-naming `ReMint` error (the b5da5f5c silent-demotion class,
closed); `persona_for_capabilities` survives only as the explicit,
opt-in legacy bridge (default OFF) — the grandfathering path for
standing pre-claim tokens. `mint_persona_token` stamps both claims
post-mint, both paths; children of persona parents get FRESH claims,
never inherited (noren-auth's builders construct `None` — pinned by
test there — so config agents, free-form `cap_delegate`, and
standalone minters yield claim-less tokens by construction).

**konro-agent** (`4b54044`, konro #4 / S7 F8): the endpoint env
contract validated at startup (https always; plaintext http only for
private-class hosts or the explicit `NOREN_ENDPOINT_ALLOW_INSECURE_
HTTP=1` opt-in; other schemes refused); the legacy `NAVRA_ENDPOINT`
source warns loudly; `NOREN_MODEL_TOKEN` (empty default) decouples
the model API key — the gateway token reaches the model endpoint
only at same-origin (the /v1-proxy pipeline), a foreign model
endpoint gets no key. The README env table migrates to the canonical
name and documents the trusted-input contract.

**noren legs** (`16b70dc6`, `87e9f340`): `CapabilityPayload` +
`ResolvedCapabilities` gain `persona` + `spec_version`
(serde-default, skip-if-none; wire back-compat pinned BOTH
directions by a legacy-reader mirror test); `ShellGate::policy_for`
binds on the claims — the shape lookup is deleted from the
resolution path; the loud warns fire for persona-shaped claim-less
callers (the FORGERY signal), ghost claims, claim/shape mismatches,
and the re-mint case.

**The Kani gate: 30 → 31** — the first harness on konro-adapters:
the resolution decision core proven over the full input space
(authority requires the claim chain; a shape match alone never
grants it; the re-mint error fires exactly on
claim-bearing/known/stale). Proof RUN on the fishtank battery:
VERIFICATION SUCCESSFUL (16.7s, 3.1G, memory-capped). Gate bumped
with the justification on konro #1.

**The replay (the tripwire, fishtank, against noren `87e9f340` +
konro `b438fcd`):** the pentest's exact scenario — root key
controlled, plain / forged-orchestrator / legit-orchestrator tokens,
exec_run `git reset --hard HEAD~1` through the live gateway:

```
PASS  plain:  blocked by policy (the org default — unchanged)
PASS  forged: BLOCKED BY POLICY — the exploit no longer reproduces (KONRO-002 closes F4)
PASS  legit:  past the gate — persona authority intact (no over-block)
```

plus the live warn from the gateway log for the forged call:
"persona authority withheld — claim-less token with the exact
orchestrator shape — a standing pre-claim token or a shape FORGERY
(S7 F4)". The pentest's class (c) — "no error, no audit line, no
mismatch signal" — is closed with it.

**Battery.** konro: workspace **665/0** (89 in konro-adapters), fmt
+ clippy `-D warnings` clean, Kani drift gate **31**, deny green,
CI green on `b438fcd` (Container green on `588db95`, running on
`b438fcd`). noren (fishtank, fishtank-cpu claim, memory-capped):
workspace green, noren-auth **516/0** + 3 interop, server serialized
**units 491/0** (484 baseline + 7 exec rows — exact arithmetic), e2e
**7/0**, adversarial **40/0**, ifc **2/0**, openshell **7/0**, fmt +
clippy clean, **Kani drift HOLDS (134 = 102 stay / 32 gated)**, deny
green. noren CI green on the landed tips (Check); Container red on
the noren-server Trivy scan ONLY — the pre-existing image-CVE class
(noren #10, red on every main push since 2026-12-25; the F1/F2 tips
carry it identically).

Cross-refs: konro #2 (the roll-up + the acceptance rows), konro #1
(the Kani-gate justification + the arc record), konro #4 (the
rider), noren #16 (the NAVRA-177-family note), the S7 roll-up (the
exploit this closes).

## 2026-12-30 — S7: the agentic pentest against the shrunk tree (konro #1)

**The round.** The owner's 2026-12-29 ruling ("the pentest proceeds
as the AGENTIC ROUND post-shrink") executed against noren `ef08088b`
+ konro `2963d07`: a dev-mode target on fishtank (fishtank-cpu
claim), vanilla default, plus gated arms per attack class (a
shared-namespace upstream for the symlink control; a
konro-module + exec-seam arm with a pentest-controlled root key
for the KONRO-002 measurement; the konro-agent binary at the tip
for the NAVRA_ENDPOINT test). 60+ live attack cases; findings
recorded, no drive-by fixes. The full record — the surface
enumeration, the eight batteries, the graded findings — is the
roll-up comment on konro #1.

**The KONRO-002 measurement (konro #2 carries the full record).**
The orchestrator-shape forgery is live-EXPLOITABLE: a root-signed
token minted OUTSIDE the persona mint path, carrying the exact
orchestrator ops+tools union, passed the destructive-git shell
gate that denied a plain token (`git reset --hard HEAD~1` → past
the gate, vs "blocked by policy" for the non-persona shape). The
spec-version stamp is confirmed absent everywhere (structural);
the shape-mismatch fall-back is confirmed silent (no error, no
audit). Queue position CONFIRMED (priority high, 1-2d as scoped)
— the pentest upgraded the evidence from theoretical to
demonstrated, not the priority: the exploit precondition (a
root-signed token) keeps it out of the walk-up band. The
acceptance criterion "shape-forged orchestrator token gets the
default policy" is today's live INVERSE — the pentest pins the
defect the mint round closes.

**konro-side finding filed: #4** (NAVRA_ENDPOINT/NOREN_ENDPOINT
honored verbatim by konro-agent — live-proven token exfil to a
hostile env-named endpoint; the token doubles as the model API
key). Fix class: startup validation + a loud warning when the
legacy name is the source + decoupling the gateway token from the
model key.

**The noren-side ledger** (issues #11-#16 there, all repro'd
live): two HIGH (multi-path tool args invisible to the path ACL;
bundle meta.name traversal on agent install), four MEDIUM
(containerized-upstream ACL degradation; the /api multi-agent
boundary; legacy navra-file adoption; the KONRO-002 class), plus
the hardening ledger. The deny-wins core, the persona fail-closed
arms, and the dev-mode posture all held under direct assault —
the positive findings are recorded with their live evidence.

**Next-decision:** F1/F2 fix rounds first (noren), KONRO-002
mint round as planned, konro #4 rides the next konro-agent round.

## 2026-12-30 — the S2 ruling executed + the rename's konro legs (konro #1, noren #4)

**The owner's ruling (2026-12-30), verbatim: "Personas are like
agent definition in OpenCode. Konro should always have it with no
persona used by default (vanilla model)."** Executed as two
dispositions recorded in docs/graduation/step3-flip-plan.md's S2
sections:

- **S2-cognitive = KEEP + VANILLA DEFAULT**: konro-cognitive stays a
  required dependency everywhere (NOT feature-gated — the
  agent-definition substrate is always present); the DEFAULT
  configuration uses no persona. konro-cognitive's code was already
  the right shape (assemble fails closed on unknown personas,
  test-pinned); the ruling is recorded in its crate docs. The
  gateway-side implementation (the persona seam, fail-closed
  opt-in) landed on noren main.
- **S2-model-runtime/model-server = SUBSTRATE + EXPLICIT-ONLY
  EMBEDDED**: both crates stay required; the embedded runtime is
  explicit-only (auto_runtime drops its fallback; the run CLI's
  --no-embedded opt-out inverted to --embedded opt-in) — noren main.

The full-rename round's konro legs (noren #4's ledger): the agent's
env contract migrates — NOREN_ENDPOINT canonical with NAVRA_ENDPOINT
grandfathered (standing pod templates); the warm-pool sandbox header
sends BOTH X-Noren-Sandbox (canonical) and X-Navra-Sandbox (legacy)
for the transition era; the container smoke test follows the
canonical env name. Battery: workspace **644/0**, fmt + clippy
`-D warnings` clean, Kani drift count **30 exact**; CI green
required on the pushed tip.

## 2026-12-30 — konro main follows the noren rename: the git-dep re-point (noren #4)

konro's five noren git dependencies renamed navra-* → noren-* (auth,
protocol, model, safety-hooks, responses) + every use-path, comment,
and test fixture followed; the lock re-seeded incrementally on
fishtank against noren main 83b3c93d — the pre-org#4 seed had pinned
714e03e9, so the seed also carries the org #4-era transitive deps
(openai-wire, the ndarray class; 21 package deltas, one windows-sys
edge bump in the re-resolved subtree). konro main `4366721` →
`931e9d8`.

The re-seed surfaced two round-scoped fixes: cognitive_core's
integrity set (personas/navra_guardian.yaml → noren_guardian.yaml +
checksums.sha256 regenerated with the generator's own algorithm —
the integrity tests are the fail-closed verifier) and deny.toml
[sources] allowing the openai-wire git source (a standing transitive
since org #4 rung C).

Battery (fishtank): build/clippy green, `cargo test --workspace`
**644/0**, docs green, cargo-deny all four green, the Kani drift
count **30 exact**. CI green on the landed tip: Check + both agent
container images.

Kept verbatim: NAVRA_ENDPOINT (the cross-repo env contract),
x-navra-sandbox (the wire header konro-agent sends at
konro-agent/src/bin/agent.rs), NAVRA-<n> IDs, docs/graduation +
docs/history (records), the README lineage notes. The full judgment
ledger: noren #4.

## 2026-12-29 — the Phase-2 shrink round (S1 + the noren-side surgery through S6)

The 2026-12-29 owner decision executed: the konro Phase-2 shrink
(feature-gate posture, cold-executable on noren #3) ran as its own
session window. konro's own tree took three commits this round;
the surgery itself landed on NOREN's tree (navra-server is where
the cut-crate integrations live — the flip plan's own note).

**konro tree @ `63ec756` (main):**
- `runbook/orchestrator.md`: the short-TTL lease discipline
  codified (TTL ≤ 2h, `lab touch` as the liveness heartbeat —
  owner ruling 2026-12-29, received and codified in-session per
  practice 13)
- `AGENTS.md` (this round): the cold-session contract restored —
  konro had neither an AGENTS.md nor docs/status (org #10's V16
  finding)
- `docs/status/current.md`: this file, seeded with the round's
  state

**The shrink's noren-side record** (per-crate-round comments on
konro #1; noren main through `c19445f2`):
- S1: model-hub's OCI registry-2 manifest templates fixed @
  `v0.1.1` (49/49, CI green)
- S2: voice, vision, tui gated (default-off features, crates
  stay members); the ui/react stubs deleted (3,245 files,
  verified inert first); memory + rag gated (the memory round
  carries the recorded substrate deviation: navra-memory's audit
  log + sqlite session backend stay required — load-bearing for
  kept surfaces)
- S3: the benchmarks' memory/rag benches gate with their
  features (required-features)
- S4: the CI exclusion of navra-server REMOVED behind the
  guarded runner; the 11434 flake fixed at BOTH levels (unit +
  e2e — mock upstreams, network-free)
- S5: the Kani drift gate landed on noren (stay-set 102,
  gated-set 32 — the plan's arithmetic corrected by org #6)
- S6: the README/TESTING register pass (the flip-moved crates
  leave the dep table; the Ollama prerequisite section is now
  empty by design)

**Deferred with reasons (the pentest round's readiness state):**
- S2-cognitive: the gate needs an owner ruling — konro-cognitive
  is persona substrate across 11 navra-server files
  (persona-gated dispatch is security-load-bearing); a lean
  persona-less gateway is a design question, not a mechanical
  gate (recorded on konro #1)
- S2-model-runtime / S2-model-server: the embedded-feature edges,
  same substrate class (agent spawning's model layer, the
  openshell remote-exec seam) — deferred with the analysis on
  konro #1 rather than rushed against the change-acceptance
  ruling; the shrink's remaining rounds
- S7 (the agentic pentest): NOT this round per the ruling — it
  follows the shrink against the shrunk tree; the shrunk surface
  is ready for it modulo the two deferred gates

Cross-refs: konro #1 (the round comments + the checklist),
noren #3 (the MOVE disposition), org #10 (R7/V16/R5 findings
dispositioned), org #6 (model-hub extraction — S1's re-scope).

## The .lean retirement (2026-12-29)

The .lean project-management layer is RETIRED per the owner ruling (2026-12-29): GitHub issues + the project board are the single work index, docs/status the narrative, AGENTS.md the policy — three trackers where two suffice was the practice-15 anti-pattern, and cold sessions never read .lean anyway. The durable content migrated: KONRO-002 (the live D1-D5 navra-auth companion tracker) is now konro issue #2; the full .lean record (activity.log, plan files, item YAMLs) is archived verbatim at docs/history/lean-archive/.
