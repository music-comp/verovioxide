# S01 proposed close · practical source CI

Feature candidate `9280adf36e7f14414c96d13849cb9b04ba0303ed` on
`feature/ci-reuse` descends from `edadb30f006e8c9b964368ea483151f689f70d87`
on local `release/0.4.x`. Paul’s contribution and the native gitlink
`7135340c3cbcdf3980e1c11c5311dab59fc17094` remain intact.

[Validation](artifacts/validation.md) records the source recipes, actual local
checks, cache and release-ref controls, and hosted limits. Linux stable/beta
routine CI and manual/release platform validation are ready for independent
review. The existing prebuilt matrix remains in place. No hosted workflow,
remote mutation, publication or merge occurred.

The required coverage floor remains unmet at 94.65% of included lines.
The Make command succeeded without enforcing the floor. Row 06 retains this
blocker for the separately authorized coverage follow-up before release
integration. No threshold waiver is proposed. Other rows are proposed for
CDC review in the [ledger](ledger.md). Slice02 retains ownership of local
integration after independent acceptance and resolution of the gate.

## Correction01 · proposed close

Source `ba2ade87829acc39942066742986dc1babd3ef9d` preserves the prior
candidate and fixes R01 and R02. [Fresh validation](artifacts/validation-iteration01.md)
reports 95.17% included line coverage and 501 passing tests. The query tests
exercise known IDs and rejection paths, and non-PR CI runs have unique groups.
All eight rows are proposed for independent CDC review. The integration hold
remains until acceptance. The earlier report above records attempt01.

## Correction02 · proposed close

Source `bdb2176b7dd11317de024bc142845fb9e37c0008` preserves the earlier
candidate and compares numeric query results independently of JSON encoding.
[Fresh validation](artifacts/validation-iteration02.md) reports 501 passing
tests and 95.17% included line coverage. R03 is proposed resolved alongside
R01/R02. CDC review remains the integration gate. Earlier close sections
retain their original status at the time of each attempt.

## CDC disposition · accepted 2026-12-29

[Independent verification](cdc-verification.md) accepts all eight rows at
bdb2176b7dd11317de024bc142845fb9e37c0008 after fresh 501 tests and
3863/4059=95.17% included lines. R01/R02/R03 are resolved;
[retrospective](cdc-retrospective.md) is complete. Original proposals remain
preserved above. Release integration, higher-scale composition and subsequent
projects remain separate; no merge or remote action occurred.
