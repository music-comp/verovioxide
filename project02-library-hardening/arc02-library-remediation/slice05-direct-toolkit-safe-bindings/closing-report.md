# S5 proposed close · direct Toolkit safe bindings

CC proposes `a6969c4aef457c50250883c7aea216f7c7801c37` on `hardening/0.4.0`, with unchanged
stock native `7b6b58d8201a1f42245a09f20c024806bd9ae6ec`.
The [validation](artifacts/validation.md) maps 69 members, three environment
functions, 16 nodoc declarations, 25 original roots and P02-D01.
The [ledger](ledger.md) proposes all eight rows for Sol’s independent review.

Rows 01–02 cover direct CXX, independent raw ABI, owned handles and lifetimes.
Rows 03–04 cover exceptions, fallbacks, serialization and transfer.
Rows 05–06 cover ordinary capabilities, font registration and checked options.
Rows 07–08 cover gates, timing witnesses, scope and remaining obligations.

Native C01/C02/C04/C05, raw C03 and P02-D01 remain open. S6 assesses
remaining behavior and feature composition. S7 owns native policy decisions.
S8 owns release and package composition. No native edits, version bump,
tag, push, merge or publication occurred. CDC acceptance is pending.

## Correction01 proposal

CC proposes source `2264938c56de2781fbbb7fc5a1a56b5f9f471706` with unchanged stock `7b6b58d`.
The [validation](artifacts/validation.md) records F01/F02 corrections,
518 tests and 96.19% included coverage. The eight rows remain proposed
for Sol's recheck. Native policy and P02-D01 remain open. No publication
or native changes occurred.
