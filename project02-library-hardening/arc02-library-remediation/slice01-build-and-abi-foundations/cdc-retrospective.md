# CDC retrospective · Slice01 · 2026-12-28

Sol, CDC; Luna implemented `8128c55` and tracking correction `b5d658f` against
5.7.0. [Independent verification](cdc-verification.md) accepts the six-row
contract. This is a useful working build/test substrate, not release readiness.

Early R10 work delivered the prior roadmap follow-through: no conditional query
skips, independent fixture-derived literal results, native nondefault options
and actual decoded PNG pixels. The included population now reaches 95.16%
without removing sys/native exclusions or hiding tests. Small pinned witnesses
and direct output identities made review concrete. Parallel cc and Cargo-owned
outputs avoid another cache subsystem.

The first source version watched freshly extracted generated files. Sofie's
actual no-submodule repeat-build check found that this forced rebuilds despite
the local-submodule repeat passing. That distinction was missing in the first
validation recipe and review attention. The correction separates generated
outputs from external input watches; the independent three-build witness and
CDC byte comparison preserve confidence without another expensive C++ build.
Keep both source-selection modes in future migration reuse checks. Add
`external/` and every new compilation input for 6.5; never obtain reuse by
weakening tracking.

The 500ms test initially encoded an exclusive note boundary that native code
does not implement. Source/witness checking corrected the oracle to include
both notes, with a separate 750ms single-note observation. This is evidence-led
oracle repair, not an excuse to derive expected values from the production
helper. Continue independent literal regressions for newly migrated behavior.

Operator choices changed the future target and resource/API/licensing contract
while S1 closed. Preserve the exact accepted 5.7 historical evidence and Paul's
upstream contribution rather than silently rewriting either. Duncan now endorses direct Toolkit design; the next planning-only
inventory must turn that direction into an exact staged capability/bridge
contract. Counting C functions alone cannot answer it. Sofie owns integration;
CDC prepares the planning packet without implying migration execution. No skill or
framework policy change is made.
