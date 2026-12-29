# Arc01 · accepted diagnosis and a complete remediation roadmap

Status: closed. Plan v1.3, 2026-12-28. This arc is **diagnosis and planning
only**. It establishes what is wrong, what is useful and what remains unknown,
then turns independently accepted findings into a complete actionable plan.
Implementation repairs belong to Arc02 on `hardening/0.4.0`.

## Result, dependencies and slices

Consume implementation `a2be888a958c96c88b1f9fec49c24d844058695f` and the
native Verovio 5.7.0 submodule `7135340c3cbcdf3980e1c11c5311dab59fc17094`.
The audit population is all first-party Rust, build/manifests/lockfile,
Make/shell/YAML workflows, shipped docs/examples, tests and fixture/resource
integration. Native source is inspected on both sides of consumed FFI contracts,
not claimed as a complete Verovio engine audit. Vendored fonts/glyphs and
musical fixtures are data, with packaging/provenance and actual consumer checks.
Unknown platform runs or unavailable tools do not authorise omitted analysis.

| Slice | Result and dependency | State |
| --- | --- | --- |
| [01 · Full library audit](slice01-full-library-audit/slice-plan.md) | Dated v2 source/concept/concern reports, findings, negative evidence and modernization synthesis; needs pinned first-party and native source, available baseline checks | Accepted diagnosis; CC `90194c2`, independent CDC verification and retrospective complete |
| [02 · Remediation roadmap](slice02-remediation-roadmap/slice-plan.md) | Every accepted root finding mapped to smallest useful repair, compatibility/lifecycle choice, owner, prerequisite, regression oracle and delivery slice; needs independently accepted slice01 diagnosis | Accepted planning; CC `5661ecf`, independent CDC review and retrospective complete; no code changes |

The diagnosis slice has one coherent small-library population: roughly 13,000
Rust lines including tests plus small configuration/docs/example surfaces.
Split the work internally into named passes with retained resume notes. Do not
sample files or mark coverage complete on counts. If actual packet/source size
exhausts context headroom, stop with exact remaining bounds and CDC ownership
for continuation; do not soften completeness. Five corrective iterations apply.

## Composition and acceptance

The [ledger](ledger.md) requires more than report presence: all source/concept/
concern bounds must reconcile, root findings must resolve across language
reports, evidence limits must survive handoff, and the repair roadmap must
actually cover the accepted diagnosis. Synthesis offers repair directions,
not authorised implementation. Verify locations and disconfirming evidence.

CC Luna executes slice01; CDC Sol independently verifies it in
`cdc-verification.md`, then authors the complete roadmap assignment. CDC
assembles this arc and writes its retrospective; Sofie independently checks
that the diagnosis and roadmap compose before Arc02 relies on them. No extra
CRC gate is added. Duncan's existing project/publication boundaries continue.

## Version history

- 2026-12-28 · v1.0 · Opened full first-party diagnosis followed by a complete
  remediation roadmap; repair work explicitly deferred to its authorised arc.

- 2026-12-28 · v1.1 · Slice01 accepted after independent CDC review. Its
  report qualifications (R09 coverage, R06/R12 accounting, exact test locations,
  public-contract preservation and C01/C04 stream cleanup) feed the now-open
  complete remediation roadmap. No arc re-scope or source repair is implied.

- 2026-12-28 · v1.2 · Slice02 accepted with explicit real-dependency, early
  R10/95%, full R11 and 256 MiB PNG qualifications. Both child closes and arc
  retrospective assembled; Sofie independently reviews composition before Arc02
  issue. No source repair or policy approval inferred.

- 2026-12-28 · v1.3 · Sofie independently accepted all four composition rows
  on `adaeed6` after checking source-to-plan traces, both child ledgers/reviews,
  retrospectives and governing qualifications. Arc02 begins; native/API/legal
  choices and release pause remain explicit.
