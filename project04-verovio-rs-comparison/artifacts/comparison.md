# Comparison design

Start with what a musician or publisher can actually do. For each row identify
the use case, input, expected output, both revisions and native pins, feature
flags, observed behaviour, source references, limitations and confidence.
Distinguish *supported*, *partial*, *unavailable*, *out of product scope* and
*unverified*. Keep raw-only access separate from a safe API.

| Question | Evidence to compare |
| --- | --- |
| Features | Score formats and resources, engraving, conversion, notation queries, playback, timing, MIDI, audio, PNG, PDF, styling, fonts, editing, command-line workflows. Record dependencies and optional features. |
| Capability | Use the same one-page MusicXML, multi-page MEI, repeated note, missing ID, two live scores and bad output destination. Check units, repeat semantics, page numbering, failure feedback and usefulness of output. |
| Quality | Public API clarity, docs that work from a clean consumer, defaults, ownership, lifetime, logging, exception boundaries, invalidation after reload, typed options, coverage of negative cases and meaningful output assertions. |
| Engineering excellence | Native pin and freshness, generated inputs and ABI, build reuse, version support, test isolation, CI breadth, reproducible packaging, release checks and maintenance burden. Reuse the [existing CI analysis](../arc01-comparative-audit/slice01-full-audit/artifacts/sofie-ci-timing.md). No additional timing study. |

Compare their stated read/play scope with our Toolkit goal. Keep published
Verovioxide 0.3, hardening at ae19c51, and fork-only repairs at 86695068
separate until they are actually integrated. Attribute behaviour to an engine
version only where the baseline supports that conclusion. Do not treat
authorship or the number of methods as a quality score.

For each useful idea record an ID, evidence, user benefit, costs, compatibility,
decision, destination and verification example. A recommendation might be an
API convenience, a useful test oracle, a missing feature or a practice to avoid.
Link adopted 0.4 work into Project 02 and its ledger, including dependencies on
the native bridge. Explicitly defer longer-term work with the reason and trigger.
Update Project 05 for CLI effects. Keep externally visible compatibility choices
with Duncan. Report the result before the paused work picks up again.
