# CC correction01 · preserve generic MEI path-byte behavior

Luna, return a narrow S3 correction to Sol after Sofie dispatches. Original
[assignment](cc-prompt.md), eight-row ledger and scope remain binding. Candidate
source ff76903/native7135340, proposed planning b7ba795. Receive indexes/build
ownership explicitly from Sofie. No bridge/engine/sys/native/resource/licence/
feature changes or remote/release actions. Preserve all prior evidence.

Fix [CDC finding S03-F01](cdc-verification.md): typed `Mei`,
`MeiOptionsBuilder`, and inferred `.mei` output previously passed `Path` bytes
to Rust checked filesystem writes. Delegating to named `save_file` introduced
its legacy UTF8 validator into these generic APIs. Restore their path-byte
behavior while keeping generation-before-write, empty-output errors, effective
MEI options and real write-error reporting. Keep named methods' documented
UTF8/NUL checks. A private shared generation/checked-write helper is suitable;
no native work or new public API is required.

Inspect all typed/inferred aliases for this exact regression. Add a Unix
non-UTF8 filename witness using OsStringExt and an actual fs::write control.
On filesystems accepting the path, affected aliases must succeed with parsed
MEI content/options; if the OS rejects it, they must reach the checked filesystem
error rather than a new library UTF8 precheck. Both branches need assertions,
not a conditional test that silently does nothing. Verify default/options/
inferred MEI, unchanged generic SVG/PNG as applicable, and named legacy checks.
Recheck empty/no-document MEI leaves an existing sentinel untouched and reports
an error through all three affected aliases. Do not weaken tests or permit
empty file success to restore path transport.

Allowed source changes: safe render.rs/toolkit.rs private caller helpers and
existing caller integration tests, affected docs only. Preserve fixtures,
Paul implementation and other work. No new dependency is needed.

Run make format+inspect diff, lint, test and coverage>=95%; actual numerator/
denominator/exclusions. Recheck declared1.85 tests and affected library feature
checks. Reuse native outputs. In artifacts/validation.md retain initial runs
and append correction/source/check outcomes, exact scope and platform limits.
Preserve the original proposed close, append the new candidate and complete
eight-row walk. Commit exact source paths separately from this slice's factual
plan/ledger/close/validation updates, both required AGENTS trailers. Return pins
and release ownership through Sofie; CDC reviews the correction independently.
No S4 dispatch until S3 acceptance. This is correction1 of maximum5.
