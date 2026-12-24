# relationships:
#   references: test-homebrew-formula.py
"""Regression guards for selecting and verifying published release inputs."""

import hashlib
import importlib.util
from pathlib import Path
import unittest
from unittest.mock import patch


spec = importlib.util.spec_from_file_location(
    "formula_regression", Path(__file__).with_name("test-homebrew-formula.py")
)
regression = importlib.util.module_from_spec(spec)
spec.loader.exec_module(regression)


class ReleaseTagTests(unittest.TestCase):
    @patch("urllib.request.urlopen")
    def test_resolves_latest_published_release(self, urlopen):
        response = urlopen.return_value.__enter__.return_value
        response.geturl.return_value = "https://github.com/wyrd-company/tagver/releases/tag/0.1.7"
        self.assertEqual(regression.current_release(), "0.1.7")
        request = urlopen.call_args.args[0]
        self.assertEqual(request.full_url, "https://github.com/wyrd-company/tagver/releases/latest")

    @patch("urllib.request.urlopen")
    def test_docs_only_release_is_not_a_binary_release(self, urlopen):
        response = urlopen.return_value.__enter__.return_value
        response.geturl.return_value = "https://github.com/wyrd-company/tagver/releases/tag/tagver-docs%400.1.1"
        with self.assertRaisesRegex(AssertionError, "latest release to be a Tagver version"):
            regression.current_release()


class PublishedChecksumTests(unittest.TestCase):
    name = "tool-linux-amd64.tar.gz"
    content = b"release archive"
    digest = hashlib.sha256(content).hexdigest()

    def manifest(self):
        return f"{self.digest}  ./tool-linux-amd64/{self.name}\n"

    def test_archive_entry_passes_without_manifest_self_hash(self):
        checksums = "0" * 64 + "  ./SHA256SUMS\n" + self.manifest()
        self.assertEqual(regression.verify_archive(self.name, self.content, checksums),
                         self.digest)

    def test_changed_archive_bytes_fail(self):
        with self.assertRaisesRegex(AssertionError, "Published checksum mismatch"):
            regression.verify_archive(self.name, self.content + b"changed", self.manifest())

    def test_missing_checksum_fails(self):
        with self.assertRaisesRegex(AssertionError, "Expected one published checksum"):
            regression.verify_archive(self.name, self.content, "")

    def test_unrelated_checksum_fails(self):
        with self.assertRaisesRegex(AssertionError, "Expected one published checksum"):
            regression.verify_archive(self.name, self.content,
                                      f"{self.digest}  ./other-archive.tar.gz\n")

    def test_duplicate_checksum_fails(self):
        with self.assertRaisesRegex(AssertionError, "Expected one published checksum"):
            regression.verify_archive(self.name, self.content, self.manifest() * 2)

    def test_malformed_checksum_fails(self):
        with self.assertRaisesRegex(AssertionError, "Expected one published checksum"):
            regression.verify_archive(self.name, self.content, f"invalid  {self.name}\n")


if __name__ == "__main__":
    unittest.main()
