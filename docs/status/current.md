# konro — status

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
