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

1. [ ] **The adapters** (this repo's first issue): the lease-provider trait
       (the `lab` file-lock backend + noren's SandboxClaim behind one
       interface), the gh-issues board backend, personas-as-capability-sets.
       Built inside noren's workspace where the 178k LOC of context lives.
2. [ ] **The dogfood wave**: one real org wave through the noren-based
       harness. The proof.
3. [ ] **The move**: agent + flow + adapters graduate here. noren keeps
       gateway + security core + toolbox + UX.

Apache-2.0 (inheriting the org default; LICENSE lands with the first code).
