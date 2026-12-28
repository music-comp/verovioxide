# Part I · migration inventory

2026-12-28 · [Project 01](../project-plan.md) · [Evidence register](../ledger.md)

Intake on main at `4ed171041f950716afa6d6a008a256423efb9168` matched github/main
and github/HEAD. codeberg/main and macpro/main pointed to 0.3.0. There was one
worktree, no other local branch and no staged, modified or non-ignored untracked
files. The new orphan branch is independent of this source history. Retrieve
any tracked input with `git show 4ed1710:<original-path>` from either checkout.
Ignored workbench dates are taken only from the documents when given.
Filesystem times do not establish creation or delivery.

## Source map and removal scope

Every row names one original file to retire from the implementation checkout
after the planning commit. Links are relative to this inventory. SHA-256 covers
the complete original bytes. For a split source, concatenate the marked
`<!-- original path first-last -->` regions in the listed line order, excluding
marker lines and preserving final line feeds. Retained notes and audit are
byte copies. The two untracked drafts compare exactly from the first title
through EOF after the tracked metadata separator. No draft text was discarded.

| Original | Intake | Destination or disposition | SHA-256 |
| --- | --- | --- | --- |
| `crates/design/docs/06-final/0001-verovioxide-implementation-plan.md` | tracked | [1–83](../arc01-bindings-and-packaging/arc-plan.md) · [84–219](../arc01-bindings-and-packaging/slice01-resources-and-ffi/slice-plan.md) · [220–674](../arc01-bindings-and-packaging/slice02-safe-api-and-fixtures/slice-plan.md) · [675–1113](../arc01-bindings-and-packaging/slice03-examples-ci-and-docs/slice-plan.md) · [1114–1129](../arc01-bindings-and-packaging/ledger.md) · [1130–1151](../arc01-bindings-and-packaging/slice02-safe-api-and-fixtures/slice-plan.md) | `16e4fc95081ddd35735f056d2cfbf27580b7b08832d33257611d1c3481b60903` |
| `workbench/TODO.md` | tracked | [1–14](../arc02-toolkit-api/ledger.md) | `2baed18f3fe0df5781cb86126c405a216cfd6e632e1d223967fd9a4ad5ce7fe2` |
| `crates/design/docs/06-final/0002-unified-render-api-with-builder-pattern.md` | tracked | [1–250](../arc02-toolkit-api/slice01-unified-render/slice-plan.md) · [251–257](../arc02-toolkit-api/slice01-unified-render/ledger.md) | `f3510f0fd8a99275484e680e1c1840c055bc07accf35305e6ea10a29b825d526` |
| `crates/design/docs/06-final/0003-unified-query-api-with-trait-based-get-method.md` | tracked | [1–308](../arc02-toolkit-api/slice02-unified-query/slice-plan.md) · [309–315](../arc02-toolkit-api/slice02-unified-query/ledger.md) | `b9329e108f36690046bcb969be67e9085713cc85d976f927ea6a9ad7e63a76ce` |
| `crates/design/docs/05-active/0004-png-rendering-support.md` | tracked | [1–174](../arc02-toolkit-api/slice03-png-rendering/slice-plan.md) · [175–183](../arc02-toolkit-api/slice03-png-rendering/ledger.md) · [184–190](../arc02-toolkit-api/slice03-png-rendering/slice-plan.md) | `6434ae4c621681aa6d05dc04781cfbd7d810a8fe88e4e3221a0da645bd7a24b3` |
| `workbench/rust-documentation-audit.md` | ignored | [Preserved](../artifacts/documentation-audit.md) | `994614cffcb2d1accdd8e89f8795a9d12b45b322f04a2e217a263448b23d4e38` |
| `workbench/RELEASE-0.1.0.md` | ignored | [Preserved](../arc01-bindings-and-packaging/artifacts/release-0.1.0.md) | `ba4efa56ea24bafa5dd9e27d1791095f247d746615b97e97284c03d66bb2204f` |
| `workbench/RELEASE-0.1.1.md` | ignored | [Preserved](../arc01-bindings-and-packaging/artifacts/release-0.1.1.md) | `e240742a6613719ac921bee2456b676d630c981cbc3098df4dede775a8e14c37` |
| `workbench/RELEASE-0.2.0.md` | ignored | [Preserved](../arc02-toolkit-api/artifacts/release-0.2.0.md) | `61c1fbb219fd0277b1cc4b035597eec2641355479a99e59bb7a62001b26880ee` |
| `workbench/RELEASE-NOTES-0.3.0.md` | ignored | [Preserved](../arc02-toolkit-api/artifacts/release-0.3.0.md) | `28ae6beb1f7a631ef1e87b62b5729a0713a55778a1662657969046129863463a` |
| `workbench/verovioxide-implementation-plan.md` | ignored | Identical body of 0001 from line 15. Recover via its ranges above. | `4c590018434a41eb5d4f62551ee288f6393491824ff7b3ad386d7db6bf91dd46` |
| `workbench/greedy-snuggling-hollerith.md` | ignored | Identical body of 0004 from line 16. Recover via its ranges above. | `8abed8a43a9abe176cd948235ad2ce82bf78367b386d685b50a93335b2ff73f1` |
| `crates/design/docs/index.md` | tracked | Generated navigation at 922d080. All four titles, dates and states survive in the plans and cache below. Old links replaced by the source map. | `e82f4427b7f5d6d34a76b47a219702115e198dafa3a09a62db70cf427c4bcf19` |
| `crates/design/docs/.odm/state.json` | ignored | Ignored cache preserved verbatim below for its unique timestamps and checksums. | `560eb3b2e14f48f994f9e09e6d2b2c62f5ed4773707bacb22ca5c4f70d45f94b` |
| `crates/design/docs/.odm/.gitignore` | ignored | Cache-only rule. Exact bytes are an asterisk followed by LF. | `cdbcae15105d6b781e620813c79c7e868740d4e9cc53ce6f5fcbbc12387adf4b` |
| `odm.toml` | tracked | Retire. 9594a58 pointed only to the old docs and dev roots with dustbin preservation and automatic staging. | `1cc331cee7e1f7fd410657e191cb12b11ed6d194068874111ac0d0ce7958a24d` |
| `crates/design/Cargo.toml` | tracked | Retire. 9563d4a declared a private, unpublished workspace member without dependencies. | `28097cc86805e320a56cb53860c371e445faa7088960604b21b1edd7946c86b4` |
| `crates/design/src/lib.rs` | tracked | Retire. 9563d4a contains four documentation-comment lines only. | `b4f9e3bcdb14227617029b2cec86de6f9ba2f360a96d04de7339fc8ef4916ad8` |
| `CLAUDE.md` | tracked | Replace in main with AGENTS.md. Original guide v2.0 dated 2025-12-31 entered Git in 9594a58. Preserve relevant Rust and Make practices. | `42b9bf524762f05627b522cb7a750f5b0f71057fe91143227719247da8401e30` |

## Reconciliation

- Primary plans take precedence over the workbench. 0001 first appeared in
  `e7e3c27`, reached Final in `ae4d85a`. 0002 entered at `f0a19ea`, 0003 at
  `d67442c`, 0004 at `b163b49`. The four cache checksums and sizes match
  the tracked files. The old index grouped 0001–0003 as Final and 0004 as
  Active, all updated 2026-02-02. The cache folds the fourth author’s line
  break to “default bundled”. Its next_number is an ODM counter.
- The original TODO evolved in `eb7fede`, `f0a19ea`, `d67442c`, `f296e04`,
  `b163b49` and `922d080`. Each intermediate state remains in Git.
  The six final checks and the release claims have no independent gate record.
  See the [foundation](../arc01-bindings-and-packaging/arc-plan.md) and
  [API](../arc02-toolkit-api/arc-plan.md) for differences from the source,
  including PNG state, counts, loading examples and MEI delegation.
- The local release notes span each owning arc. They are historical evidence.
  There was no tracked workbench release publication to move. README files,
  licenses, NOTICE, release workflows, fixtures, examples, assets, shipped
  crates, data and the Verovio gitlink at `7135340c3cbcdf3980e1c11c5311dab59fc17094`
  stay in main. The generic, reusable `assets/ai/CLAUDE-CODE-COVERAGE.md`
  is a tooling reference with no evidence of issue to a Verovioxide slice.
  It stays in place. The two AGENTS files direct new work to current skills.
- Of 34 ignored files or links at intake, nine are accounted for above.
  The other 25 are local settings, Finder metadata, the ai-rust link, three
  logo drafts, seven score drafts, five SVG outputs and seven target entries.
  They are outside this migration. Do not follow or replace the local symlink.
- `git grep` and locked Cargo metadata showed no build or workflow consumer
  of design or ODM beyond the workspace declaration and lock entry. Remove
  only that member and its four-line package block. Preserve the existing
  ignore rules and add `/.worktrees/`. Check the remaining locked dependency
  graph against intake. The historical tag and remote-tracking names stay put.
- The project and arc ledgers index the original checks and scope. No
  evidence of issued prompts, iterations, gate reports or separate research
  projects was found. The audit’s original absolute paths are historical.
  No new execution or release plan is implied.

## Retired state cache

The original ends at the closing brace with no trailing newline.

```json
{
  "version": 1,
  "last_updated": "2026-02-03T02:49:24.742071Z",
  "documents": {
    "2": {
      "metadata": {
        "number": 2,
        "title": "Unified Render API with Builder Pattern",
        "author": "Duncan McGreggor",
        "component": "All",
        "tags": [
          "change-me"
        ],
        "created": "2026-02-02",
        "updated": "2026-02-02",
        "state": "Final",
        "supersedes": null,
        "superseded-by": null,
        "version": "1.0"
      },
      "path": "06-final/0002-unified-render-api-with-builder-pattern.md",
      "checksum": "f3510f0fd8a99275484e680e1c1840c055bc07accf35305e6ea10a29b825d526",
      "file_size": 7774,
      "modified": "2026-02-02T19:52:12.543664113Z"
    },
    "4": {
      "metadata": {
        "number": 4,
        "title": "PNG Rendering Support",
        "author": "default bundled",
        "component": "All",
        "tags": [
          "change-me"
        ],
        "created": "2026-02-02",
        "updated": "2026-02-02",
        "state": "Active",
        "supersedes": null,
        "superseded-by": null,
        "version": "1.0"
      },
      "path": "05-active/0004-png-rendering-support.md",
      "checksum": "6434ae4c621681aa6d05dc04781cfbd7d810a8fe88e4e3221a0da645bd7a24b3",
      "file_size": 5663,
      "modified": "2026-02-03T02:49:24.705436841Z"
    },
    "1": {
      "metadata": {
        "number": 1,
        "title": "`verovioxide` Implementation Plan",
        "author": "RISM Digital",
        "component": "All",
        "tags": [
          "change-me"
        ],
        "created": "2026-01-31",
        "updated": "2026-02-02",
        "state": "Final",
        "supersedes": null,
        "superseded-by": null,
        "version": "1.0"
      },
      "path": "06-final/0001-verovioxide-implementation-plan.md",
      "checksum": "16e4fc95081ddd35735f056d2cfbf27580b7b08832d33257611d1c3481b60903",
      "file_size": 34731,
      "modified": "2026-02-02T19:53:31.200724620Z"
    },
    "3": {
      "metadata": {
        "number": 3,
        "title": "Unified Query API with Trait-based `get()` Method",
        "author": "Duncan McGreggor",
        "component": "All",
        "tags": [
          "change-me"
        ],
        "created": "2026-02-02",
        "updated": "2026-02-02",
        "state": "Final",
        "supersedes": null,
        "superseded-by": null,
        "version": "1.0"
      },
      "path": "06-final/0003-unified-query-api-with-trait-based-get-method.md",
      "checksum": "b9329e108f36690046bcb969be67e9085713cc85d976f927ea6a9ad7e63a76ce",
      "file_size": 9622,
      "modified": "2026-02-02T20:19:19.304100906Z"
    }
  },
  "next_number": 5
}
```
