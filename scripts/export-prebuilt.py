#!/usr/bin/env python3
"""Export a local stock core selected by a Cargo JSON build record."""
import argparse
import hashlib
import json
from pathlib import Path

LIMIT = 2 * 1024**3


def export(cargo_json, target, output, diagnostics=None):
    records = []
    library_ids = set()
    finished = []
    with cargo_json.open() as stream:
        for line in stream:
            record = json.loads(line)
            target_info = record.get("target", {})
            if (record.get("reason") == "compiler-artifact"
                    and target_info.get("name") == "verovioxide_sys"
                    and target_info.get("kind") == ["lib"]):
                library_ids.add(record["package_id"])
            if record.get("reason") == "build-finished":
                finished.append(record.get("success"))
            if record.get("reason") == "build-script-executed":
                records.append((record["package_id"], Path(record["out_dir"])))
    if finished != [True]:
        raise ValueError("Cargo build did not finish successfully")
    if len(library_ids) != 1:
        raise ValueError(f"expected one sys library package, got {len(library_ids)}")
    outputs = [out for package, out in records if package in library_ids]
    if len(outputs) != 1:
        raise ValueError(f"expected one sys build-script result, got {len(outputs)}")
    out = outputs[0]
    identity = json.loads((out / "verovio-build-identity.json").read_bytes())
    portable = identity["build_inputs"]["configuration"]["portable"]
    archive = out / "libverovio.a"
    if (identity["mode"] != "bundled" or identity["target"] != target
            or not portable or portable["target"] != target
            or Path(identity["archive"]).resolve() != archive.resolve()):
        raise ValueError("Cargo identity is not a supported stock bundled target")
    size = archive.stat().st_size
    if not 0 < size <= LIMIT:
        raise ValueError("archive size outside contract")
    if diagnostics is not None and diagnostics.resolve().is_relative_to(output.resolve()):
        raise ValueError("local diagnostics must be outside the bundle")
    output.mkdir(parents=False, exist_ok=False)
    try:
        digest = hashlib.sha256()
        count = 0
        with archive.open("rb") as source, (output / archive.name).open("xb") as dest:
            while chunk := source.read(65536):
                count += len(chunk)
                if count > size:
                    raise ValueError("archive grew during export")
                digest.update(chunk)
                dest.write(chunk)
        if count != size or digest.hexdigest() != identity["archive_sha256"]:
            raise ValueError("archive differs from Cargo build identity")
        manifest = {
            "schema": 1, "portable": portable,
            "archive": {"name": archive.name, "size": size, "sha256": digest.hexdigest()},
            "producer": {"mode": identity["mode"], "build_sha256": identity["build_sha256"]},
        }
        data = (json.dumps(manifest, indent=2, sort_keys=True) + "\n").encode()
        if len(data) > 65536:
            raise ValueError("manifest exceeds contract")
        (output / "manifest.json").write_bytes(data)
        # Optional local-only record. It can contain absolute build paths.
        # Exclusive creation protects any existing caller-owned file.
        if diagnostics is not None:
            dest = diagnostics.open("xb")
            try:
                with dest:
                    dest.write((json.dumps(identity, indent=2, sort_keys=True) + "\n").encode())
            except BaseException:
                diagnostics.unlink(missing_ok=True)
                raise
    except BaseException:
        for name in ("manifest.json", "libverovio.a"):
            (output / name).unlink(missing_ok=True)
        output.rmdir()
        raise
    print(f"Exported verified local core to {output}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--cargo-json", type=Path, required=True)
    parser.add_argument("--target", required=True)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--diagnostics", type=Path,
                        help="new local-only file for unredacted Cargo build identity")
    args = parser.parse_args()
    try:
        export(args.cargo_json, args.target, args.output, args.diagnostics)
    except (OSError, ValueError, KeyError) as error:
        parser.exit(1, f"export failed: {error}\n")
