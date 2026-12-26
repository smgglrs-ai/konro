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

## Preconditions (owner steps, before or at flip)

- **P1.** Decide visibility (design §1.4): make konro public
  (recommended — eliminates P2) OR create the `KONRO_ACCESS_TOKEN`
  fine-grained PAT with konro read access and add it as a secret to the
  noren repo (the branch's CI wiring consumes it; without it noren's
  CI fails closed at fetch).
- **P2.** (Only if konro stays private — skipped if P1 chooses public.)
  Also wire the container build secret: `Dockerfile.server`'s build
  fetches konro; add a BuildKit secret mount + `build-push-action`
  `secrets:` passthrough. ~30 min. (Dockerfile.agent* moved to konro
  and need nothing — konro's CI fetches public noren anonymously.)
- **P2a.** Lock seeding: see "Standing mechanic: LOCK SEEDING" above —
  already applied on the branch; the first window battery re-resolves
  against the seed and the resulting lock is committed.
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

## Phase 2 — the shrink (est. 2-4 days, separately revertible)

Sequenced per design §6; each numbered step is a branch + PR + gates
(commit -s, push per step). The riding conditions are woven in at
their recorded positions.

- **S1. model-hub URL fixes FIRST** (riding condition). Fix the
  registry-2 manifest fetch templates in navra-model-hub (the `{name}`
  placeholder used where the registry host belongs), with tests against
  the pinned fixture manifests. ~0.5d.
- **S2. Server surgery, one cut crate at a time** (delete, not
  feature-gate — design §6): cognitive (its server edge is transient
  post-move), memory, rag, vision, voice, tui, model-runtime,
  model-server. Each: remove the server's integration module + config
  keys + schema entries, drop the workspace member, run the server
  bin-unit battery + clippy. Order shortest-edge-first (voice, vision,
  tui are shallow; memory/rag/cognitive are deeper; model-runtime/
  model-server touch the embedded features). Delete navra-ui + navra-react
  stubs (unmanaged JS dirs) in the same phase. kv-cache transfers to
  tempura per the consolidation ruling (coordinate a tempura-round
  landing; until then it stays put — do not strand it).
- **S3. benchmarks surgery:** drop the memory/rag/cognitive benches
  (konro-cognitive dep goes with it); keep auth/model/core/safety-hooks
  coverage. ~0.5d.
- **S4. navra-server test un-exclusion** (riding condition): port the
  guarded runner to CI (serialized integration binaries, watchdog,
  process cap); fix whatever the exclusion was hiding. Est. 1-2h wall
  + fixes.
- **S5. Kani accounting closure:** noren's drift gate lands with the
  post-shrink count (168 − 30 moved − 32 cut = 106); konro's stays 30.
  kv-cache's 16 transfer to tempura's accounting at its landing; the
  other 16 cut-crate harnesses die with their crates, recorded on
  noren #3.
- **S6. README register pass** (riding condition): noren README/TESTING
  describe the kept surface honestly (STATUS grammar, no goal
  borrowing status claims); konro README carries the moved crate
  table. ~1h.
- **S7. Pentest** (per P3): the agentic round against the shrunk
  surface, OR recorded skip with it queued. Record on noren #3.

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
| noren CI cannot fetch konro | flip-blocking without P1/P2 | P1 (public) or P2 (secret) — owner precondition |
| Cargo.lock rev pinning across the mutual git deps | known-cost | Phase 1.2 repoints + lock regen; revs frozen per side |
| Un-exclusion surfaces red server tests | known-cost | S4 budgeted 1-2h; failures are the condition working as intended |
| Two-repo bisect complexity post-flip | known-cost | konro #1 records both main SHAs at the flip; future bisects start from that pair |
| kv-cache stranded between repos | known-cost | S2 keeps kv-cache in place until tempura's round lands it |
| fishtank `~/.cargo` owned by a foreign container UID (525287) | known-cost (infra, flagged for lab hygiene) | flip-day builds use an isolated `CARGO_HOME` (validated by the dry-run); the ownership repair is a lab-hygiene item, not this flip's scope |
| co-resident-load sensitivity of the determinism arms | scheduling | all fishtank compute for this flip is window-granted by the master; nothing runs alongside the tempura arms |
