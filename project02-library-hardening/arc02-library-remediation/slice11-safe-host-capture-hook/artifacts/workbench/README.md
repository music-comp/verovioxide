# Native capture-hook workbench

Build the accepted base and support-only hook in a disposable macOS directory.
The native repository must contain both pinned commits. The S10 workbench
supplies the regression driver and fixtures.

```bash
NATIVE_REPO=/absolute/path/to/verovio
WORK=$(mktemp -d)
python3 build.py "$NATIVE_REPO" "$WORK/build"
python3 verify.py "$WORK/build" "$WORK/results.json"
```

The build uses CMake's actual CXX definitions, includes and flags for each
driver. The runner checks the loaded dylib path. The baseline and fixed
libraries are saved separately. The fixed driver alone enables the test
subclass's immutable false override. The test owns the host stream buffer
and logging settings in isolated subprocesses and restores them on exit.

The simulated failures throw in the test after Start. One omits Stop and
one calls Stop during unwinding. The separate malformed-XML control checks pugixml parsing and invokes
the real native converter, which returns an empty result. The probe
records the predicate at both boundaries, and host writes during conversion
are observed by the test-owned stream buffer. The S10 driver checks the
accepted timing, instance and file-write repairs on both native revisions.
