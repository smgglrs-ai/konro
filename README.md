# konro

**The smgglrs-ai agent harness — the hearth.**

> *dashi trains, tempura serves, konro fires the kitchen, noren guards the door.*

コンロ — the hearth/firing station. Every dish in the kitchen is cooked on it;
the waves of worker agents fire from it. The org's model stack is the meal
([dashi](https://github.com/smgglrs-ai/dashi) trains,
[tempura](https://github.com/smgglrs-ai/tempura) serves);
[noren](https://github.com/smgglrs-ai/noren) guards the door;
**konro is the station where the work happens** — the orchestration layer
that runs the org itself: master sessions, orchestrator agents, waves of
fine-grained, time-bound, safe tasks over deterministic scripts.

## What konro is

The harness the org has been running on operationally since 2026-12-23 —
now with a home. Its operating pattern is codified in the
[runbook](./runbook/orchestrator.md); its dispatch envelopes are the
[personas](./runbook/personas.md) (also installed as OpenCode agent
definitions). The architecture:

```
Layer 1 (master):       judgment — plan, integrate, coordinate. ONE session, THIN.
Layer 2 (orchestrators): an EPIC each — bounded mandate, own leases, own wave loop.
Layer 3 (personas):     a TASK each — engineer, auditor, researcher, writer, designer.
Layer 4 (scripts):      the WORK — deterministic, resumable, cheap.
```

The board (GitHub issues with dependency edges) is the inter-agent bus;
children record results directly to it; parents integrate board state, not
report streams.

## The lineage

konro is the graduation of the agent-runtime from
[noren](https://github.com/smgglrs-ai/noren) (agent + flow + auth crates),
and the completion of an arc that began in August 2025: **myelix** — the
org's first harness attempt (the 268-commit AI dev-partner CLI whose loop
model the [lean-archive](https://github.com/smgglrs-ai/org) preserves) —
whose ambition returns here with what it lacked: a verified security core
(noren), a resource-lease protocol, and the production discipline of five
sibling projects.

One continuous repo, five names, one ambition:
mcpd → myelix → smgglrs → navra → **noren** — and now its harness
**konro**.

## Status

The graduation sequence (per the org's decision, 2026-12-24):

1. [x] **The adapters** (this repo's first issue): the lease-provider trait
       (the `lab` file-lock backend + noren's SandboxClaim behind one
       interface), the gh-issues board backend, personas-as-capability-sets.
       Built inside noren's workspace where the 178k LOC of context lives.
       **Landed** (noren main @ 79f8e044, PR #5).
2. [x] **The dogfood wave**: one real org wave through the noren-based
       harness. The proof. **Landed** (noren main @ 42c6cff0, PR #7; the
       wave's verdict + 21 audit findings on konro #1).
3. [x] **The move**: agent + flow + adapters graduate here. noren keeps
       gateway + security core + toolbox + UX. **LANDED** (2026-12-28,
       main @ 7a345e9 — the flip executed per the master's
       authorization; the pre-merge battery 644/0 green on fishtank).
       Post-flip follow-ups: D1-D5, the noren-auth token-soundness
       surface (noren NAVRA-177), and Phase 2 — the feature-gate
       shrink (noren #3), per docs/graduation/step3-flip-plan.md.

## The crates (landed 2026-12-28)

| crate | what it is |
|---|---|
| `konro-agent` | the agent SDK + standalone binary (from navra-agent) |
| `konro-flow` | the declarative multi-agent flow engine (from navra-flow) |
| `konro-cognitive` | the persona/directive loader + prompt weaver (from navra-cognitive — forced by agent+flow's non-optional dependency). The S2 ruling (2026-12-30): personas are the OpenCode-analogy agent-definition substrate — always present, used only when explicitly configured (the vanilla model by default) |
| `konro-adapters` | the lease providers, the gh-issues board, personas-as-capability-sets (built here in spirit, born in noren) |

Dependency direction: konro depends on noren (git) for `noren-auth`,
`noren-protocol`, `noren-model`, `noren-safety-hooks` — the security
core + model layer; noren's gateway depends on konro (git) for the
agent runtime. The full analysis and the design's corrected feet:
`docs/graduation/step3-design.md` §1.2.

Apache-2.0 (inheriting the org default; LICENSE lands with the first code).
