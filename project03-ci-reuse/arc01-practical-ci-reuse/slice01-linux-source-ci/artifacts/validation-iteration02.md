# S01 correction02 · validation

29 December 2026. Proposed source `bdb2176b7dd11317de024bc142845fb9e37c0008`
on `feature/ci-reuse`, following `ba2ade87829acc39942066742986dc1babd3ef9d`.
Release base `edadb30f006e8c9b964368ea483151f689f70d87` and native
`7135340c3cbcdf3980e1c11c5311dab59fc17094` remain unchanged.

## R03 · numeric representation

Only the numeric assertions in `test_query_times` and
`test_query_midi_values` changed. The onset and offset decode as complete
`Vec<f64>` arrays and must equal [500.0] and [1000.0]. MIDI time, pitch and
duration use `as_f64()` and must equal 500, 62 and 500. Missing, null, string
and boolean values fail these checks. Integer and decimal JSON encodings of
the same numbers are accepted. All other assertions, serial markers and
queries remain unchanged. No engine options changed.

CDC's [attempt02](../cdc-verification.md) establishes the accepted 6.5 fork's
decimal timing representation. This correction was tested locally with the
pinned 5.7 engine. No new 6.5 build was run.

## Checks

On arm64 macOS with Rust 1.95.0 and the isolated native source, target and
compiler cache described in [attempt01](validation.md), `make help`,
`make format`, `make lint`, `make test` and fresh `make coverage` passed.
The focused serial query suite passed 11 tests. The workspace passed 501
tests including doctests (304 + 81 + 23 + 8 + 80 + 4 + 1).

Coverage was 3,863 / 4,059 included lines, **95.17%**, with `query.rs`
at 176 / 176. The Make report excludes `verovioxide-sys` by filename and
does not measure native C++ or branch coverage. The target does not enforce
the floor. Logs are in `/private/tmp/verovioxide-p03.ypDDI7` under
`iteration02-{format,query,lint,test,coverage}.log`.

Unchanged workflow, documentation, example and native/cache evidence remains
attributed to [correction01](validation-iteration01.md) and attempt01. Hosted
platform and cache operations remain unverified. CDC independently reviews
this proposal before integration.
