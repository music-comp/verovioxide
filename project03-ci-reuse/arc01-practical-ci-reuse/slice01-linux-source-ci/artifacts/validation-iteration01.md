# S01 correction01 · validation

29 December 2026. Proposed source `ba2ade87829acc39942066742986dc1babd3ef9d`
on `feature/ci-reuse`, following `9280adf36e7f14414c96d13849cb9b04ba0303ed`.
Release base remains `edadb30f006e8c9b964368ea483151f689f70d87`, native
`7135340c3cbcdf3980e1c11c5311dab59fc17094`. Only the integration query tests,
reviewed MEI fixture, CI concurrency expression and its documentation changed.

## R01 · real query contracts

The fixture is byte-identical to the one at
`08439cd2c0bc89010b4993d824e1a639f89d0fcb`. The serial tests load and
paginate it, then query its explicit C4/D4 IDs. They assert page and attributes,
0/500 ms onset at 120 BPM, 500–1000 ms detailed timing, MIDI pitch 62,
time and duration 500, and the notated ID. Missing-ID sentinels are checked
where specified. Expansion results are parsed as an array without fixing the
non-expanded representation. Embedded NUL is rejected through all seven typed
element queries. These checks execute unconditionally.

## R02 · concurrency

The workflow uses the PR ref for pull requests and the unique run ID otherwise.
Cancellation remains restricted to pull requests. A local expression control
checked two runs of one PR, different PRs, and distinct main/release pushes
and manual runs. The workflow routing and reusable jobs remain unchanged.
This is a local check of grouping, not a hosted Actions run.

## Final checks

On arm64 macOS, Rust 1.95.0, with the isolated pinned 5.7 source, compiler cache
and Cargo target described in [attempt01](validation.md):

- `make help`, `make format`, `make lint`, `make test` and a fresh
  `make coverage` succeeded. The final workspace test run passed 501 tests
  including doctests (304 + 81 + 23 + 8 + 80 + 4 + 1).
- The focused serial `test_query_` run passed 11 tests before the final
  expansion-array assertion; the final full test and coverage runs include it.
- Coverage reports 3,863 / 4,059 included lines, **95.17%**, with
  `query.rs` at 176 / 176. The report excludes `verovioxide-sys` by
  filename and does not measure native C++ or branch coverage. The Make target
  itself does not enforce the floor.
- `RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --features
  verovioxide-sys/force-rebuild --no-deps` passed. The real
  `render_musicxml` example passed with the routine feature selector and
  `--all-features`. XML parsing counted 16 SVG note groups against 16 pitched
  MusicXML notes in each output. The all-features run used the seeded empty
  legacy hash manifest for bundled fallback and did not download a binary.
- actionlint passed for `ci.yml`, `source-validation.yml` and
  `platform-validation.yml`. The inherited prebuilt ShellCheck diagnostics
  remain as recorded in attempt01. No hosted Linux/macOS/Windows or cache
  save/restore run was performed. Unchanged native/cache/platform evidence
  remains attributed to [attempt01](validation.md).

Logs and SVGs are in `/private/tmp/verovioxide-p03.ypDDI7` with
`final-{format,lint,test,coverage}.log`, `iteration-doc.log`,
`iteration-{example,all-example}.log` and `iteration-{routine,all}.svg`.
No production, dependency, threshold, native or release changes were made.
Independent CDC verification remains required.
