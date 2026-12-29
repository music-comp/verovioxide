# CDC retrospective · Slice08 S8a · 2026-12-29

Sol acceptsa58eb78 at independent consumer-delivery scope; see
[verification](cdc-verification.md). Real no-default tests use explicit owned
resources, while bundled lifetime remains independently tested. Feature names
alone were insufficient; actual all-target/example builds and outside consumers
made their contract reviewable.

Actual committed package hashes/VCS and ordinary payload comparison distinguish
current output from historical target/package files and from earlier exercised
payloads. The registry limitation remains explicit while package versions stay
0.3. Fresh dependency resolution and selected1.85 compilation are separate from
optional newer-MSRV lock entries.

The native deployment default previously inherited SDK26.2 while Rust's profile
could target11. Explicit13.3 native output plus full consumer/CI configuration
now has a measured basis. It does not prove earlier macOS or foreign runtime
support. Input/surface tripwires support freshness but do not replace signature,
behavior, ownership or native policy review.

S9 should reuse the exact producer output, define a trusted local manifest and
prove raw/CXX consumption rather than revive legacy asset assumptions. Remaining
Make/workflow fixes belong there. Native globals/raw failures/default timing,
final policy-dependent artifacts and publication remain distinct obligations.
No framework policy change is proposed.
