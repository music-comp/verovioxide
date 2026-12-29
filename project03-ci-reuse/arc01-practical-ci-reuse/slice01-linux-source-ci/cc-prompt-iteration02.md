# CC correction02 · compare numeric values, preserve exact query expectations

Luna, after Sofie's ownership handoff, make this minimal test-only correction
from exact source ba2ade87829acc39942066742986dc1babd3ef9d on feature/ci-reuse.
Planning intake 0659ac4 plus CDC attempt02 records. Release/0.4.x remains exact
edadb30f006e8c9b964368ea483151f689f70d87; native remains
7135340c3cbcdf3980e1c11c5311dab59fc17094. Recheck pins/status/ownership.
Preserve both earlier prompts, closing reports and validation sections.

The [CDC review](cdc-verification.md) confirms R01/R02 resolved and independently
reproduces 501 tests, 3863/4059=95.17% included coverage, query 100%. R03 alone
blocks acceptance: serde_json::Value distinguishes integer and decimal encoding
of the same number. The accepted6.5 fork emits [500.0]/[1000.0], while current
5.7 emits [500]/[1000]. Default timing must stay exactly 500–1000 ms on both.

## Single permitted source path and complete related fix

Only crates/verovioxide/tests/integration_test.rs may change, limited to
numeric assertions in test_query_times and test_query_midi_values plus a tiny
private test helper if it makes those assertions clearer. No workflow/fixture/
production/dependency/native/feature/threshold/exclusion change, and no broad
reformatting/refactor. Preserve all unconditional queries, serial markers,
missing-ID expectations, string attributes/IDs and seven NUL error checks.

- Decode tstampOn and tstampOff as Vec<f64>, then require exactly [500.0] and
  exactly [1000.0]. serde_json::from_value on the queried arrays is a practical
  option. Keep full array cardinality and numeric type validation; checking
  only the first entry would weaken the test.
- Inspect and normalize all three related MIDI JSON scalars: time 500,
  pitch 62, duration 500. For example as_f64()==Some(expected) accepts either
  integer or decimal JSON numbers and rejects missing/null/string/boolean
  inputs. The expected values remain exact. Do not convert strings, round,
  add tolerance or use a default zero. Current native scalar integers are
  not an intentional JSON lexical-encoding contract.
- Leave attrs oct/dur as strings: these are serialized XML attribute strings,
  not equivalent numeric representations. Already-typed Rust Page/Time and
  the ID/object/array checks need no change. All related assertions have
  been inspected; do not expand into unrelated tests.

Do not change engine options or use expandNever. This is a test representation
fix, not a native timing workaround or weaker unit/semantic promise. The
accepted6.5 proof and isolated serde_json mismatch are linked in CDC review;
no new 6.5 build/audit or timing study is needed. A small scratch representation
control may demonstrate both encodings and rejection without adding metric-
only tests to source. No mocks of the real query path.

## Checks and return

Read current source/open set/iteration01 safeguards plus the relevant testing,
Rust JSON/error/units passages. Run focused serial query tests and root make
format with scoped diff inspection, make lint, make test and fresh make coverage.
Keep >=95% actual included lines and report exact population/exclusions/counts.
Reuse unchanged native/cache/workflow/doc/example evidence with attribution;
no cold C++ rebuild, hosted experiment or repeated performance programme.
Record any failure honestly. Preserve both complete source trailers.

Append distinct correction02 validation/proposed-close records, preserve all
attempt01/correction01 evidence and resolve R03 explicitly. Commit only the
named test file separately from scoped planning evidence; both attribution
trailers contiguous and both parsed. CDC independently reviews the returned
source/planning pins before S02 opens. Return all ownership to Sofie. No
source changes in hardening/release/main/fork, no merge, push, workflow trigger,
version/tag/assets/publication or out-of-order project execution.
