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
