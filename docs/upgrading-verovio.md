# Upgrading Verovio

The supported source pin is the `verovio` gitlink. Review the upstream
release and the living capability roadmap in the planning worktree at
`project02-library-hardening/artifacts/toolkit-capability-roadmap.md` before
changing it. Record decisions there.

1. Compare the old and proposed `include/vrv/toolkit.h`,
   `toolkitdef.h`, `tools/c_wrapper.h`, `src/toolkit.cpp` and
   `src/options.cpp`. Review method signatures, ownership, option types and
   defaults, global state, and file/error behavior.
2. Update the source version, archive hash and build source lists in the sys
   producer. Compare raw declarations and CXX adapters with the new headers.
   Run `scripts/check-verovio-surface.py` after updating the gitlink and
   inspect its hashes and differences. This inventory check does not prove
   signature or behavior equivalence.
3. Compare native available-option metadata with the typed controls and
   strict setter. Run the option, forwarding, font, timing, pagination and
   lifecycle tests. Review the 69 documented members, three environment
   functions and 16 nodoc classifications against the roadmap. Record gaps
   and migration decisions.
4. Compare the exact resource tree and third-party notices, including the
   separately maintained Tinos notice. Run `scripts/check-fixtures.sh`,
   the feature matrix, locked and fresh Rust 1.85 checks, package consumers
   and the Make gates. Check the deployment target and native build identity.
5. Review current stable upstream releases before each release and on the
   proposed weekly triage schedule in the roadmap. A discovered gap remains
   open until its owner verifies the affected behavior.
