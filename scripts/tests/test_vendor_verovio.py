import importlib.util
import os
from pathlib import Path
import tempfile
import unittest

spec = importlib.util.spec_from_file_location(
    "vendor_verovio", Path(__file__).resolve().parents[1] / "vendor-verovio.py"
)
vendor = importlib.util.module_from_spec(spec)
spec.loader.exec_module(vendor)


class VendorTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.root = Path(self.temp.name).resolve()
        self.dest = self.root / "vendor"
        self.files = {"src/a.cpp": b"a\r\n", "COPYING": b"notice"}

    def tearDown(self):
        self.temp.cleanup()

    def test_regeneration_check_and_tampering(self):
        with self.assertRaises(SystemExit):
            vendor.check_vendor(self.files, self.dest)
        vendor.check_vendor(self.files, self.dest, True)
        vendor.check_vendor(self.files, self.dest)
        (self.dest / "src/a.cpp").write_bytes(b"changed")
        with self.assertRaises(SystemExit):
            vendor.check_vendor(self.files, self.dest)
        vendor.check_vendor(self.files, self.dest, True)
        self.assertEqual((self.dest / "src/a.cpp").read_bytes(), b"a\r\n")
        (self.dest / "COPYING").unlink()
        with self.assertRaises(SystemExit):
            vendor.check_vendor(self.files, self.dest)

    def test_unknown_files_and_links_are_preserved(self):
        vendor.check_vendor(self.files, self.dest, True)
        extra = self.dest / "unrelated"
        extra.write_bytes(b"keep")
        with self.assertRaises(SystemExit):
            vendor.check_vendor(self.files, self.dest, True)
        self.assertEqual(extra.read_bytes(), b"keep")
        extra.unlink()
        file = self.dest / "COPYING"
        file.unlink()
        file.symlink_to(self.root / "missing")
        with self.assertRaises(SystemExit):
            vendor.check_vendor(self.files, self.dest, True)
        self.assertTrue(file.is_symlink())

    def test_parent_link_and_hard_link_do_not_redirect_writes(self):
        other = self.root / "other"
        other.mkdir()
        linked = self.root / "linked"
        linked.symlink_to(other, target_is_directory=True)
        with self.assertRaises(SystemExit):
            vendor.check_vendor(self.files, linked / "vendor", True)
        vendor.check_vendor(self.files, self.dest, True)
        original = self.root / "original"
        original.write_bytes(b"keep")
        target = self.dest / "COPYING"
        target.unlink()
        os.link(original, target)
        vendor.check_vendor(self.files, self.dest, True)
        self.assertEqual(original.read_bytes(), b"keep")
        self.assertEqual(target.read_bytes(), b"notice")


if __name__ == "__main__":
    unittest.main()
