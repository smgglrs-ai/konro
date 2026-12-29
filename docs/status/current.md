# konro — status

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
