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
diff, then `make lint` (Clippy with warnings denied and formatting check),
`make test` (workspace) and `make coverage`. Verify at least 95% line coverage
from the report. The llvm-cov target excludes verovioxide-sys by filename
and does not enforce the threshold. Report the scope and any gaps.

`make build` and `make build-release` compile the workspace and clean `bin/`
first. Protect existing outputs. The binary name is a placeholder.
`make check` combines build, lint and test. `make check-all` combines build,
lint and coverage. Check the existing Verovio submodule, native library cache
and `VEROVIO_SOURCE_DIR` before troubleshooting builds. `make sync-fonts`
replaces vendored data. Use setup, cleanup, publishing and push targets only
within explicit scope.

## Commit attribution

EVERY future assistant-authored commit on implementation or planning branches,
including migration commits, must contain both trailers below, separated from
the body by a blank line.

```text
Co-authored-by: Codex <noreply@openai.com>
Co-authored-by: Billo AI <ai-engineering@billo.systems>
```
