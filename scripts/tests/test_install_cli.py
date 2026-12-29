import importlib.util
import json
import os
from pathlib import Path
import subprocess
import tempfile
import unittest

spec = importlib.util.spec_from_file_location("install_cli", Path(__file__).parents[1] / "install-cli.py")
installer = importlib.util.module_from_spec(spec)
spec.loader.exec_module(installer)


def artifact(package="cli-id", name="vvoxide", kind=None, executable="/tmp/vvoxide"):
    return {"reason": "compiler-artifact", "package_id": package,
            "target": {"name": name, "kind": ["bin"] if kind is None else kind},
            "executable": executable}


class InstallerTests(unittest.TestCase):
    def test_package_and_artifact_identity(self):
        package = {"id": "cli-id", "name": "verovioxide-cli",
                   "targets": [{"name": "vvoxide", "kind": ["bin"]}]}
        meta = {"packages": [package], "workspace_members": ["cli-id"]}
        self.assertEqual(installer.package_id(meta), "cli-id")
        with self.assertRaises(ValueError):
            installer.package_id({**meta, "workspace_members": []})
        finish = {"reason": "build-finished", "success": True}
        wrong = [artifact(package="other"), artifact(name="other"), artifact(kind=["lib"]),
                 artifact(executable=None)]
        self.assertEqual(installer.select_executable(wrong + [artifact(executable="/x/vvoxide.exe"), finish], "cli-id"),
                         Path("/x/vvoxide.exe"))
        for records in [wrong + [finish], [artifact(), artifact(), finish],
                        [artifact(), {"reason": "build-finished", "success": False}], [artifact()]]:
            with self.assertRaises(ValueError):
                installer.select_executable(records, "cli-id")

    def test_atomic_install_and_failed_build_preserve_files(self):
        with tempfile.TemporaryDirectory() as work:
            root = Path(work)
            directory = root / "bin"
            directory.mkdir()
            old = directory / "vvoxide"
            old.write_bytes(b"old")
            other = directory / "other"
            other.write_bytes(b"other")
            exe = root / "vvoxide.exe"
            exe.write_bytes(b"new")
            exe.chmod(0o755)
            installed = installer.install(exe, directory)
            self.assertEqual(installed.name, "vvoxide.exe")
            self.assertEqual(installed.read_bytes(), b"new")
            self.assertTrue(os.access(installed, os.X_OK))
            with self.assertRaises(ValueError):
                installer.install(root / "missing", directory)
            fake = root / "cargo"
            metadata = {"packages": [{"id": "cli-id", "name": "verovioxide-cli",
                         "targets": [{"name": "vvoxide", "kind": ["bin"]}]}],
                        "workspace_members": ["cli-id"]}
            records = [artifact(executable=str(exe)), {"reason": "build-finished", "success": True}]
            fake.write_text("#!/bin/sh\nif [ \"$1\" = metadata ]; then\n"
                            + "echo '" + json.dumps(metadata) + "'\nelse\n"
                            + "echo '" + "\n".join(map(json.dumps, records)) + "'\nexit 7\nfi\n")
            fake.chmod(0o755)
            result = subprocess.run([os.sys.executable, str(Path(installer.__file__).resolve())],
                                    cwd=root, env={**os.environ, "PATH": str(root) + os.pathsep + os.environ["PATH"]},
                                    capture_output=True)
            self.assertEqual(result.returncode, 7)
            self.assertEqual(old.read_bytes(), b"old")
            self.assertEqual(other.read_bytes(), b"other")
            self.assertEqual(installed.read_bytes(), b"new")


if __name__ == "__main__":
    unittest.main()
