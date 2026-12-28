# Arc 02 · historical TODO

The exact six entries below are completion assertions. Active and Backlog
were empty at intake. See `git log -p 4ed1710 -- workbench/TODO.md` from
`eb7fede` through `922d080`. The MEI and getter wording differs from the
landed API. The annotation mark predates `d04e2ae`. No separate composition
checklist was found.

Status refers to independent acceptance. An em dash marks an unrecorded field.
No significance grades or independent results were recorded. See the
[plan](arc-plan.md) for implementation evidence.

| ID | Criterion or source step | Verify | Significance | Origin | Status | Evidence | Notes |
| --- | --- | --- | --- | --- | --- | --- | --- |
| T-01 | Render trait | `git show f0a19ea -- workbench/TODO.md` | — | TODO L9 | open | — | Marked complete |
| T-02 | All pages | `git show f0a19ea -- workbench/TODO.md` | — | TODO L10 | open | — | Marked complete |
| T-03 | MEI options | `git show f296e04 -- workbench/TODO.md` | — | TODO L11 | open | — | Marked complete |
| T-04 | Simpler getters | `git show f296e04 -- workbench/TODO.md` | — | TODO L12 | open | — | Marked complete |
| T-05 | Version annotations | `git show f296e04 -- workbench/TODO.md` | — | TODO L13 | open | — | Marked complete |
| T-06 | PNG | `git show 922d080 -- workbench/TODO.md` | — | TODO L14 | open | — | Marked complete |

<details>
<summary>Historical source · workbench/TODO.md · lines 1–14</summary>

<!-- original workbench/TODO.md 1-14 -->
# TODO

## Active

## Backlog

## Completed

- [x] Add trait for `render` like we did for the trait that allowd us to add the `load` method (what is the full list of `render*` methods?)
- [x] Add an option for the new `render` method that will dispatch to `render_all_pages`
- [x] The method `get_mei_with_options` is suuuper awkward; let's change `get_mei` to support options ... 'optionally' so that the user only ever has to use the `get_mei` method.
- [x] The `get_page_*`, `get_element_*`, `get_time_*`, etc., methods are also really awkward; we need to support a cleaner `get_<name>` methods with options that does the same thing, just more ergonomically.
- [x] Update all functions/methods with Rust doc annotation along the lines of "added in 0.3.0"
- [x] Add support for rendering to PNG
<!-- end original -->

</details>
