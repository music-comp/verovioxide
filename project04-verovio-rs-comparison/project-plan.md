# Project 04 · What can Verovioxide learn from verovio-rs?

**Accepted by Duncan · 2026-12-29 · planning df296c55.**
[Operator acceptance](closing-report.md#operator-acceptance-and-resumption--2026-12-29)
records the exact accepted scope and retained limitations. Project02 is resumed
in Autonomous Mode; S12 reconciliation/integration is next, not CLI execution.

**Dependency.** Duncan accepted [Project 03](../project03-ci-reuse/project-plan.md)
at bdb2176 on local `release/0.4.x`. The comparison prerequisite for
[Project02](../project02-library-hardening/project-plan.md) is satisfied.
All work lives on planning. Preserve both products and their distinct goals.

The first useful result is an independently checked diagnosis of the comparator.
The final deliverable is a set of evidence-backed decisions for our own wrapper.
[Comparison design](artifacts/comparison.md) · [Acceptance criteria](ledger.md).

| Order | Deliverable and destination | Input |
| --- | --- | --- |
| [01 · Audit](arc01-comparative-audit/arc-plan.md) | Finish the relocated full audit, maps and witnesses here. | Integrated CI and an exact recheck of the paused source and native pins. |
| [02 · Comparison and decisions](arc02-comparison-and-transfer/arc-plan.md) | Judge capabilities, API contracts, code organisation and delivery quality. Distinguish local flaws from systemic design issues. Integrate worthwhile recommendations into the owning Project 02 plans before resumption. | Independently verified audit, current hardening code and reviewed Verovio support commits. |

The comparison concerns the wrapper and the upstream behaviour it consumes.
It does not authorise changing the other project, taking its code or making a
new Verovioxide promise for every difference. Use original engineering and
credit relevant ideas. Additional CLI observations go to [Project 05](../project05-vvoxide-cli/project-plan.md).

## Authority and handoff

Duncan selected Autonomous Mode. Sol 6.1 High is CDC for planning and independent
slice review. Luna 6 High is CC for execution and self-checks. Sofie oversees
handoffs and independently verifies composition. Duncan retains final project
acceptance and publication. The names record the requested configuration.
Check branch and ownership at every handoff. Preserve prompts and provenance.
Every authored commit carries both trailers in AGENTS.md. No pushes, tags,
public issues, PRs, releases or registry writes under this plan.

## Version history

2026-12-29 · v1.0 · Duncan requested a standalone comparison. Moved Project 02
Arc 02 Slice 13 into the first assignment with its original prompt, then added an explicit transfer
step. The [pause record](arc01-comparative-audit/slice01-full-audit/artifacts/resume.md)
records progress, evidence and the original identifiers.

2026-12-29 · v1.1 · Prioritise engineering judgement and the ownership of MIDI processing.

2026-12-29 · v1.2 · CDC returned continuation01 for evidence/severity, supported
witness, timing/global-state and structural/closure reconciliation. Scope unchanged;
Arc02 and implementation remain paused.

2026-12-29 · v1.3 · Arc01 Slice01 correction02 accepted at bounded source/data
scope with two rejected checks unretried. Closure assembled; prepare one combined
Arc02 comparison/plan-transfer slice, preserving existing policy and independent gates.

2026-12-29 · v1.4 · [Arc02 proposal](arc02-comparison-and-transfer/slice01-engineering-comparison-and-transfer/artifacts/comparison-and-transfer.md)
maps the accepted audit into existing P02/P05 plans. Duncan excludes synthesis
output from the library and CLI. Independent review and composition precede
the S12 resumption handoff.

2026-12-29 · v1.5 · Arc02 Slice01 independently accepted against ace1636, with
source/provider and firm synthesis-exclusion clarifications. Arc/project close
assemblies and retrospectives ready; Sofie composition and Duncan acceptance pending.

2026-12-29 · v1.6 · Duncan accepted reviewed df296c55 and resumed Project02;
record current acceptance/routing without expanding technical evidence or external authority.
