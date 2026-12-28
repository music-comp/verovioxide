# Verovioxide · planning only

This is orphan branch `planning` at `.worktrees/planning` in the Verovioxide
checkout. Keep implementation, build tooling, public docs, examples and release
publication in their own homes. Never merge this branch into main. Use
`git -C ../..` from here to inspect implementation history by pinned revision.

Start at [Project 01](project01-verovioxide/project-plan.md) and its
[ledger](project01-verovioxide/ledger.md). The [migration inventory](project01-verovioxide/artifacts/migration-inventory.md)
maps the source paths and the retained records. This is a historical import.
Quoted plans, examples, checklists and workbench notes preserve their original
language. They assign no work. Missing gates remain unknown.

Use the current `collaboration-framework`, starting with the project-management
guides README before planning or closing work, and `work-verification` for
ledger evidence. Use `rust-guidelines` and `testing` when interpreting Rust
contracts. Check the worktree, branch and local edits before scoped commits.

Use `projectNN-<slug>/project-plan.md`, `arcNN-<slug>/arc-plan.md` and
`sliceNN-<slug>/slice-plan.md` with sibling `ledger.md` at each scale.
Place standalone slices directly under the numbered project. Keep supporting
records under the owning `artifacts/`, reserving root artifacts for shared work.
Issued `cc-prompt.md` and `cc-prompt-iterationNN.md` stay beside the slice plan.
Preserve each assignment. Create `closing-report.md` and workflow-specific
verification records only when the corresponding work occurs. Default to CDC
and CC with independent slice review in `cdc-verification.md`. Use
`crc-verification.md` for slice review only under the three-contributor
workflow. Respect independent composition and Operator gates.

## Commit attribution

EVERY future assistant-authored commit on implementation or planning branches,
including migration commits, must contain both trailers below, separated from
the body by a blank line.

```text
Co-authored-by: Codex <noreply@openai.com>
Co-authored-by: Billo AI <ai-engineering@billo.systems>
```
