# Konro #1 step 3 — the FLIP PLAN

The exact ordered steps to execute the move + shrink on the owner's
green light. Branches `step3-graduation` (konro) and `step3-move-dryrun`
(noren) hold the proven state; every step below is a merge, a repoint,
or a bounded follow-up with its rollback. Wall-clock assumes one
executing session with fishtank for builds; CI runs add their own queue
latency. Design context: `step3-design.md` (same directory).

## Standing mechanic: LOCK SEEDING (applies to this flip and any future workspace split)

konro's `Cargo.lock` is **seeded from noren's resolution** — never
re-resolve a split workspace from a blank lock. A fresh resolution
drifts pre-release requirements: `navra-model` pins `ort
"2.0.0-rc.12"`, whose caret-pre-release range also matches rc.13+;
noren's proven lock holds **rc.13**, and konro's first blank-lock
resolution picked **rc.15**, whose `Session::builder(&Environment)`
API broke `navra-model` mid-battery (the dry-run's recorded finding).
The seed carries the exact external versions the moved crates were
tested against; cargo prunes the source workspace's entries and adds
the new member set on first resolution. Rule for every future split
(including the shrink's kv-cache → tempura transfer): **carry the lock,
commit the re-resolution, then bump deliberately.**

## Standing mechanic: SPLIT-DEPENDENCY UNIFICATION (the consuming workspace owns it)

When a workspace consumes crates via git whose own dependencies point
back at the CONSUMING workspace's repository (the mutual konro↔noren
shape), cargo builds two copies of the shared crates — git-sourced and
path-member — with distinct package IDs, and trait seams across the
two worlds fail to unify (navra-server's CausalGraphStore →
CausalSink cast, 27 errors, first noren battery pass). The fix is
noren's root `[patch."https://github.com/smgglrs-ai/noren"]` section:
every noren-repo-sourced dependency in the graph, including the konro
crates', resolves to noren's own members. The patch is already on the
branch; it survives Phase 1.2's branch→main repoint (it keys on the
noren URL, not the konro one). konro's workspace needs no patch.

## Preconditions — ALL RESOLVED (owner rulings, 2026-12-28)

- **P1. RESOLVED: konro is public.** No CI secret, no anonymous-clone
  gap, no container secret wiring. The fail-closed `KONRO_ACCESS_TOKEN`
  wiring that was staged on the noren branch was REMOVED at the flip
  (an empty-secret insteadOf rewrite would have broken anonymous
  fetches).
- **P2. MOOT** (followed from the private-konro case P1 closed).
- **P2a. Lock seeding (standing mechanic, applied twice):** konro's
  Cargo.lock is seeded from noren's resolution — and the flip
  RE-SEEDS from noren main @ 714e03e9 (the noren #6 supply-chain
  merge 8b021b00: curve 5.1.1 unified, ed25519-dalek 3.0.0,
  advisory-clean url/serde_json), per that round's recorded note that
  the step-3 flip inherits the unified tree. A fresh resolution
  drifts pre-release reqs (ort rc.13 → rc.15 broke navra-model's
  pinned API in the dry-run). Same discipline for any future split:
  seed the lock, don't re-resolve blind.
- **P3. RECORDED: the pentest substitution is the agentic round,
  POST-SHRINK** — a standing obligation carried by Phase 2's S7 (0.5-1
  day, auditor personas against the shrunk surface + the konro
  module's mint path). Not flip-blocking.
- **P3.** Confirm the pentest substitution choice (design §5): agentic
  round post-shrink (recommended) or queued. Record on noren #3 either
  way (the ruling requires the choice recorded).

## Phase 1 — the move (est. 2-3h wall + CI queue)

1. **konro merge:** merge `step3-graduation` into konro main (PR;
   owner's merge gate). Its git deps already point at noren main —
   nothing to repoint. Konro CI runs on the PR: Check/Build/deny +
   Kani-drift(30) + the two container images.
   *Rollback:* revert the merge; konro main returns to docs-only;
   noren main is untouched and still self-contained.
2. **noren repoint:** on `step3-move-dryrun`, repoint the four git
   dependencies from `branch = "step3-graduation"` to `branch = "main"`
   (konro), regenerate Cargo.lock, commit (`-s`), push.
3. **noren merge:** PR `step3-move-dryrun` → noren main. CI: Check /
   Build / deny now fetch konro (needs P1/P2). The two pre-existing
   red gates remain pre-existing (noren #6: cargo-deny RUSTSEC +
   Trivy server image — tracked there, not this flip).
   *Rollback:* revert the noren merge. NOTE: after Phase 1 lands,
   noren main's history contains the state WITHOUT the four crates —
   a revert of step 3 without reverting step 1.1's konro merge first
   would strand konro main's crates (konro git-deps noren for
   auth/protocol — which still exist; only noren's server would
   re-path to crates it no longer has — so the correct rollback ORDER
   is: revert noren merge first, then konro merge if returning fully
   to pre-flip). In practice: revert noren's merge, konro main keeps
   the crates harmlessly (they compile against noren main).
4. **Flip-day line items on konro main** (each its own `-s` commit,
   minutes-class):
   - D6 naming: AUDITOR spec grants `file_read`/`file_search`/
     `file_find` (konro-adapters/src/personas/mod.rs) + DESIGN.md
     table correction.
   - D7 deny-set: personas.md engineer law line + `DESTRUCTIVE_GIT_DENY`
     globs (`git update-ref*`, `git reflog*`, `git checkout HEAD*`) +
     test rows.
   - README: step-3 checkbox ticked, crate table, dependency-direction
     section (the design's §1.2 correction), the NAVRA_* env-var note.
5. **Record:** konro #1 flip comment (gates, numbers, the merged SHAs);
   noren #3 cross-reference; status entries both repos; `.lean`
   activity logs. (~30 min.)

## Phase 2 — the shrink (est. 2-4 days, separately revertible) — POSTURE: FEATURE-GATE (owner ruling, 2026-12-28)

Sequenced per design §6; each numbered step is a branch + PR + gates
(commit -s, push per step). The riding conditions are woven in at
their recorded positions. **The owner's ruling: cut-crate integrations
are GATED behind default-off features, not deleted** — each cut crate
stays a workspace member; its server integration sits behind
`#[cfg(feature = "<crate>")]`; `default` builds compile the lean
gateway exactly as if the crate were cut, and the integration remains
one flag away. This is Phase 2's own session window (2-4 days of
per-crate PRs), planned cold from this section.

- **S1. model-hub URL fixes FIRST** (riding condition). Fix the
  registry-2 manifest fetch templates in navra-model-hub (the `{name}`
  placeholder used where the registry host belongs), with tests against
  the pinned fixture manifests. ~0.5d.
- **S2. Server surgery, one cut crate at a time** (feature-gate per
  the ruling): cognitive, memory, rag, vision, voice, tui,
  model-runtime, model-server — each integration behind a default-off
  feature (integration module + config keys + schema entries gated;
  crate remains a member; the feature-gated builds must compile BOTH
  ways, default-off in CI). Order shortest-edge-first (voice, vision,
  tui are shallow; memory/rag/cognitive are deeper; model-runtime/
  model-server touch the embedded features). Delete navra-ui +
  navra-react stubs (unmanaged JS dirs — the ruling covers
  integrations, not stubs) in the same phase. kv-cache transfers to
  tempura per the consolidation ruling (coordinate a tempura-round
  landing; until then it stays put — do not strand it).
  - **S2-cognitive disposition (owner ruling, 2026-12-30): KEEP +
    VANILLA DEFAULT.** "Personas are like agent definition in
    OpenCode. Konro should always have it with no persona used by
    default (vanilla model)." konro-cognitive stays a REQUIRED
    dependency (the agent-definition substrate is always present);
    the DEFAULT configuration uses NO persona — the gateway runs
    the vanilla model (auth + default policy) unless a persona is
    explicitly configured, and an explicitly requested persona that
    cannot resolve fails closed (never a silent vanilla demotion).
  - **S2-model-runtime/model-server disposition (same ruling's
    spirit): SUBSTRATE + EXPLICIT-ONLY EMBEDDED.** Both crates stay
    required dependencies (the /v1 proxy session router, the model
    registry, hardware detection, agent-spawn model selection, the
    OpenShell exec seam are load-bearing for kept surfaces); the
    embedded in-process runtime becomes explicit-only — dropped
    from `auto_runtime()`'s fallback chain and from the `run` CLI's
    default (`--no-embedded` opt-out inverted to `--embedded`
    opt-in). No embedded model is active unless configured.
- **S3. benchmarks surgery:** gate the memory/rag/cognitive benches
  behind the same features; keep auth/model/core/safety-hooks
  coverage. ~0.5d.
- **S4. navra-server test un-exclusion** (riding condition): port the
  guarded runner to CI (serialized integration binaries, watchdog,
  process cap); fix whatever the exclusion was hiding. Est. 1-2h wall
  + fixes.
- **S5. Kani accounting closure:** noren's drift gate lands with the
  post-shrink count (168 − 30 moved − 32 cut = 106); konro's stays 30.
  kv-cache's 16 transfer to tempura's accounting at its landing; the
  other 16 cut-crate harnesses stay with their (gated) crates — still
  counted, run under the gated battery.
- **S6. README register pass** (riding condition): noren README/TESTING
  describe the kept + gated surface honestly (STATUS grammar, no goal
  borrowing status claims); konro README carries the moved crate
  table. ~1h.
- **S7. Pentest (the standing obligation):** the agentic round against
  the shrunk surface. Record on noren #3.

*Rollback:* each S-step is its own PR — revert independently. The
shrink never touches konro.

## What the flip does NOT include (explicitly out)

- D1-D5 (the navra-auth surface work) — NAVRA-177, after the flip; the
  move does not block them and they do not block the move.
- noren #6's supply-chain reds (cargo-deny RUSTSEC advisories, Trivy
  server-image CVEs) — pre-existing at the merge base, tracked there.
- The S9 tempura backend work (model-hub → tempura seam) — its own
  track; S1's URL fixes are the model-hub-side precondition only.

## Risk register (flip-blocking vs known-cost)

| risk | class | mitigation |
|---|---|---|
| ~~noren CI cannot fetch konro~~ | RESOLVED (P1: konro public) | no credential path needed anywhere; the staged secret wiring was removed at the flip |
| Cargo.lock rev pinning across the mutual git deps | known-cost | Phase 1.2 repoints + lock regen; revs frozen per side |
| Un-exclusion surfaces red server tests | known-cost | S4 budgeted 1-2h; failures are the condition working as intended |
| Two-repo bisect complexity post-flip | known-cost | konro #1 records both main SHAs at the flip; future bisects start from that pair |
| kv-cache stranded between repos | known-cost | S2 keeps kv-cache in place until tempura's round lands it |
| fishtank `~/.cargo` owned by a foreign container UID | known-cost (infra, flagged for lab hygiene) | flip-day builds use an isolated `CARGO_HOME` (validated by the dry-run); the ownership repair is a lab-hygiene item, not this flip's scope |
| co-resident-load sensitivity of the determinism arms | scheduling | all fishtank compute for this flip is window-granted by the master; nothing runs alongside the tempura arms |
