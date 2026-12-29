# Verovioxide · implementation

Sofie (she/her) is the Operator’s name for the assistant. Verovioxide provides
Rust bindings to Verovio. Start with the root README and the affected crate.
The safe Toolkit lives in `crates/verovioxide`, the native build and C interface
in `crates/verovioxide-sys`, and packaged resources in `crates/verovioxide-data`.
The workspace uses Rust 2024 and declares Rust 1.85.

## Where work belongs

Keep code, tests, examples, shipped documentation and build files here.
Planning lives on orphan branch `planning` at `.worktrees/planning`. Read
`.worktrees/planning/AGENTS.md`, then
`.worktrees/planning/project01-verovioxide/project-plan.md` and
`.worktrees/planning/project01-verovioxide/ledger.md`. Project 01 is historical.
Check the owning arc and slice before relying on a delivery claim. The import
grants no execution or release authority. Never merge planning into main.

Use the current `collaboration-framework` for sustained work. Start planning
with the project-management guides README and use `work-verification` for
evidence. Confirm the branch, scope, current changes and affected files.
Keep commits scoped to named paths and separate across worktrees. Preserve
other edits. Record architectural decisions in the planning worktree.

## Working in Rust

- Load `rust-guidelines`, starting with anti-patterns, core idioms and the
  relevant topic guides. Use `testing` for test design and coverage, and
  `code-review` for reviews. Cite applicable pattern IDs in feedback.
- Follow the crate’s error and ownership conventions. Document public APIs,
  failure cases, unsafe invariants and feature gates. Check resource lifetimes
  and the native global state. Preserve serial integration tests where required.
- Read existing tests before refactoring. Use small steps, rerun tests and
  check behaviour after each change. Prefer `test_<fn>_<scenario>_<expectation>`,
  real fixtures in `test-fixtures/`, success, failure, edge and applicable
  round-trip cases. Fix warnings and failures at their cause. Never hide tests.

## Make checks

Start with `make help`. For code changes use `make format` and inspect the
diff, then `make lint` (all-target/all-feature Clippy with warnings denied
and formatting check), `make test` (locked workspace) and `make coverage`.
The llvm-cov target excludes verovioxide-sys by filename and enforces a 95%
line threshold. Report the population, scope and gaps.

`make build` and `make build-release` compile the locked library workspace
without cleaning outputs. `make check` combines build, lint and test.
`make check-all` combines build, lint and coverage. Check the pinned Verovio
submodule and `VEROVIO_SOURCE_DIR` before troubleshooting. `make package`
and `make publish-dry-run` run nonpublishing Cargo validation in new temporary
targets. Setup via `make verovio` updates the local submodule checkout only
when explicitly needed. Publishing, pushing and cleanup targets have been
retired. Keep resource changes subject to the project scope.

## Commit attribution

EVERY future assistant-authored commit on implementation or planning branches,
including migration commits, must contain both trailers below, separated from
the body by a blank line.

```text
Co-authored-by: Codex <noreply@openai.com>
Co-authored-by: Billo AI <ai-engineering@billo.systems>
```
