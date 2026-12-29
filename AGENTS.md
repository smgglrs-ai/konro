# konro

The org's agent harness — the hearth. This file is the
project-specific layer; the org-level law (resource protocol,
verification tiers, operating practices) auto-loads from the
root `AGENTS.md` and is not repeated here.

## What konro is

Four crates — the agent runtime graduated from noren (konro #1
step 3, 2026-12-28): `konro-agent` (the SDK + standalone binary),
`konro-flow` (the declarative multi-agent flow engine),
`konro-cognitive` (the persona/directive loader + prompt weaver),
`konro-adapters` (the lab lease providers, the gh-issues board,
personas-as-capability-sets). The operating pattern is the
[runbook](./runbook/orchestrator.md); the dispatch envelopes are
the [personas](./runbook/personas.md).

## Layout

- `konro-*/` — the four crates (workspace members; never
  published, consumed via this repo's git SHAs/tags)
- `runbook/` — the orchestrator + personas law (the harness's
  own operating instructions)
- `docs/graduation/` — the step-3 design + flip plan (historical
  record; the flip is executed)
- `docs/status/current.md` — the session narrative log
- `.lean/` — the tracker (KONRO-002 = the D1-D5 navra-auth
  token-soundness debt shared with noren's NAVRA-177)

## The cross-repo edge

konro depends on noren (git, main-pinned, lock-frozen) for
`navra-auth`, `navra-protocol`, `navra-model`,
`navra-safety-hooks`; noren's gateway depends on konro (git) for
the agent runtime. The mutual-dependency mechanics (lock
seeding, split-dependency unification via the consumer's
`[patch]` table) are standing mechanics recorded in
`docs/graduation/step3-flip-plan.md` — never re-resolve a split
workspace's lock from blank.

## The battery

CI on every push to main + PRs (`.github/workflows/`):

- **Check** — fmt, clippy `-D warnings`, `cargo test`
  (644-class), docs
- **Build** — release build
- **cargo-deny** — advisories/bans/licenses/sources (the noren
  git-source allowance + the LLVM-exception entry live in
  `deny.toml`)
- **kani-drift** — the Kani harness count gate (== 30; bumped
  ONLY with a recorded justification on konro #1; running the
  proofs is fishtank-battery work, never the laptop)
- **Container** — the two agent images (size, shell-less,
  static, smoke, Trivy)

The laptop is the control plane: konro's batteries are
minutes-class and CI runs them; anything Kani-heavy goes to
fishtank under a claim + memory cap (org-wide ban on
laptop-run Kani/cbmc).

## Conventions

- Commits signed (`git commit -s`); push per landed round; every
  landed round updates its issues on the board (konro #1 is the
  arc's inter-agent bus) and writes its status entry in
  `docs/status/current.md`.
- Feature gates on the cut-list integrations follow the Phase-2
  posture ruling (default-off features, crates stay members) —
  see `docs/graduation/step3-flip-plan.md`.
- The GitHub @-hygiene rule: never a bare `@` followed by a
  hash/version/token in any GitHub text (the mention parser
  notifies strangers); use code spans.
