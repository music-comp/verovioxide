# Slice01 · Linux source CI reuse

Status: planned; executable prompt ready after complete Project02–05 plans are
installed and Sofie hands over ownership. Plan v1.0, 2026-12-29.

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
