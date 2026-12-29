# Arc 03 · Teach, package and integrate

[Project](../project-plan.md) · [Composition ledger](ledger.md)

Planned after Arc 02. Ship one user-facing command vocabulary and retain
independent Rust API checks. Finish with a reviewed local merge into `release/0.4.x`.

## Order of work

1. **Replace shell recipes.** Walk the inventory and search main, merged source and packaged docs again. Update crate docs, examples, README, Make help, migration material, shell scripts and CI. Use the built binary on PATH. Keep raw and no-default checks independently exercised.
2. **Install and verify.** Test cargo install from the candidate in an isolated prefix, packaged paths with staged sibling crates, feature gates and Rust 1.85. Verify licence and attribution files, CLI name, help, no host paths, command output and workflow lint.
3. **Integrate.** After independent review merge into release/0.4.x, rerun relevant checks and hand Project 02 four crates, adoption notes, CLI release examples and any remaining blockers.

Open or refresh the assignment against the actual input revision before dispatch.
Luna proposes closure, Sol verifies each slice and records its retrospective.
Sofie checks the combined result against the ledger and records any remaining
limitations. Preserve named evidence and decisions in planning.

## Version history

2026-12-29 · v1.0 · Ordered work and dependencies for the 0.4.0 release.
