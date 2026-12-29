# Slice01 · Linux source CI reuse

Status: closed; independently accepted after correction02.
Plan v1.3, 2026-12-29. Source bdb2176b7dd11317de024bc142845fb9e37c0008;
release branch remains edadb30 until S02.
Initial assignment and proposed evidence remain preserved.

Start from exact origin/main edadb30f006e8c9b964368ea483151f689f70d87.
Create local release/0.4.x there only if absent; preserve an existing ref and
report drift instead of resetting it. Create feature/ci-reuse off that branch
in .worktrees/ci-reuse (or an existing verified isolated home). Do not move main,
hardening, fork or any other index/ref. Source implementation begins only after
handoff. No remote actions.

Deliver practical Linux stable+beta CI with ccache CC/CXX plus existing rust-cache,
consolidated stable quality/docs/tests/example work, appropriate PR cancellation
and manual macOS. Preserve all existing release platform checks and a real
all-features validation in manual/release paths. No routine Windows job existed.
Fix the narrow formatting failure in crates/verovioxide/src/options.rs, preserving
Paul's addition. Shipped CI instructions explain changed feedback/platform gates.

Baseline build.rs uses an unkeyed archive and only build.rs/env rerun directives;
all-features also activates stale prebuilt and force-rebuild. Recommended routine
commands use default safe PNG/data/bundled features plus
verovioxide-sys/force-rebuild, without prebuilt. Native pin/producer recipe must
scope restored Cargo fingerprints; ccache itself validates compile inputs/headers.
This avoids trusting old libverovio.a without redesigning the producer. Actual
all-features remains honestly named and checked manually/release-side. Later
hardening reconciliation retains its stronger native/package/MSRV validation.

Use [prompt](cc-prompt.md)/[eight rows](ledger.md), root Make gates and exact
command/cache/feature evidence. No timing study, source behavior refactor,
coverage manipulation, versions, release assets or CI trigger. Inherited gate
failures are recorded, never declared passes or silently repaired out of scope.
CDC independently reviews; Slice02 integrates only after acceptance.

| Date | Prompt | Predecessor | Reason | Disposition |
| --- | --- | --- | --- | --- |
| 2026-12-29 | cc-prompt.md | none | Duncan selected practical CI first and resolved release/0.4.x convention | Ready after all Project02–05 plans are installed and ownership handed over |
| 2026-12-29 | cc-prompt-iteration01.md | cc-prompt.md | CDC confirmed inherited coverage gap and introduced non-PR pending cancellation | Ready for Sofie correction handoff; no merge |
| 2026-12-29 | cc-prompt-iteration02.md | cc-prompt-iteration01.md | R01/R02 verified; R03 numeric representation must remain portable to 6.5 | Ready for Sofie minimal correction handoff; no merge |

[CDC attempt01](cdc-verification.md) preserves full checks and limits. Root
coverage floor is not waived; public query-test strengthening and a minimal
concurrency correction are explicitly authorized. No production behavior change,
new timing investigation or out-of-order project execution.

Attempt02 independently reproduces 501 tests and 95.17% included coverage.
R01/R02 are resolved; R03 is a test-only numeric JSON representation correction
authorized by Sofie. Both prior prompts and evidence remain preserved. Only the
integration-test assertions change; no workflow/native/timing programme.

Final CDC acceptance: [verification](cdc-verification.md),
[retrospective](cdc-retrospective.md), all eight rows done. Independent501 tests
and 95.17% included coverage pass. S02 can integrate the exact reviewed tree;
arc/project composition and all later project/release gates remain separate.
