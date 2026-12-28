#!/usr/bin/env python3
# relationships:
#   references:
#     - render-homebrew-formula.sh
#     - ../.github/workflows/ci.yml
"""Check the generated Homebrew assertion against released and built CLIs."""

import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import shlex
import subprocess
import tarfile
import tempfile
import urllib.parse
import urllib.request


ROOT = Path(__file__).resolve().parents[1]
REPOSITORY = "wyrd-company/tagver"


def download(url):
    request = urllib.request.Request(url, headers={"User-Agent": "tagver-formula-test"})
    with urllib.request.urlopen(request) as response:
        return response.read()


def current_release():
    # The release chain creates tags before publishing their downloads.
    request = urllib.request.Request(
        f"https://github.com/{REPOSITORY}/releases/latest",
        headers={"User-Agent": "tagver-formula-test"},
    )
    with urllib.request.urlopen(request) as response:
        location = urllib.parse.urlsplit(response.geturl())
    prefix = f"/{REPOSITORY}/releases/tag/"
    tag = location.path.removeprefix(prefix)
    if location.netloc != "github.com" or not re.fullmatch(
        r"(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)", tag
    ):
        raise AssertionError("Expected GitHub's latest release to be a Tagver version")
    return tag


def verify_archive(name, content, checksums):
    # Release manifests may include a stale self-entry. Only the required
    # archive's entry is authoritative for this check; require it exactly once.
    entries = []
    for line in checksums.splitlines():
        match = re.fullmatch(r"([0-9a-fA-F]{64}) [ *](.+)", line)
        if match and Path(match[2]).name == name:
            entries.append(match[1].lower())
    if len(entries) != 1:
        raise AssertionError(f"Expected one published checksum for {name}")
    digest = hashlib.sha256(content).hexdigest()
    if digest != entries[0]:
        raise AssertionError(f"Published checksum mismatch for {name}")
    return digest


def generated_test(formula):
    # Fail closed if the generator changes the smoke test syntax. The expected
    # text comes from the rendered formula, never a duplicated test string.
    match = re.search(
        r'  test do\n    assert_match ("[^"\n]+"), '
        r'shell_output\("#\{bin\}/tagver ([^"\n]+)"\)\n  end\n',
        formula,
    )
    if not match:
        raise AssertionError("Expected one generated CLI assert_match smoke test")
    return json.loads(match[1]), shlex.split(match[2])


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, required=True, help="Built Tagver CLI")
    args = parser.parse_args()
    built_binary = args.binary.resolve(strict=True)
    tag = current_release()
    release_url = f"https://github.com/{REPOSITORY}/releases/download/{tag}"
    checksums = download(f"{release_url}/SHA256SUMS").decode("utf-8")
    print(f"Testing generated formula against published release {tag}", flush=True)

    with tempfile.TemporaryDirectory(prefix="tagver-formula-test-") as temporary:
        work = Path(temporary)
        for platform in ("linux-x86_64", "linux-arm64", "macos-arm64"):
            name = f"tagver-{platform}.tar.gz"
            content = download(f"{release_url}/{name}")
            digest = verify_archive(name, content, checksums)
            archive = work / "artifacts" / name
            archive.parent.mkdir(parents=True, exist_ok=True)
            archive.write_bytes(content)
            print(f"Verified {tag}/{name} sha256:{digest}", flush=True)
            if platform == "linux-x86_64":
                with tarfile.open(archive) as package:
                    binary = package.extractfile("tagver-linux-x86_64/tagver")
                    if binary is None:
                        raise AssertionError("Release archive has no Tagver executable")
                    released_binary = work / "released-tagver"
                    released_binary.write_bytes(binary.read())
                    released_binary.chmod(0o755)

        formula_path = work / "Formula" / "tagver.rb"
        subprocess.run(
            ["bash", str(ROOT / "scripts/render-homebrew-formula.sh"),
             tag, tag, str(work / "artifacts"), str(formula_path)],
            env={**os.environ, "GITHUB_REPOSITORY": REPOSITORY},
            check=True,
        )
        formula = formula_path.read_text()
        # brew audit rejects a version that the archive URL already carries.
        if re.search(r'^\s*version "', formula, re.MULTILINE):
            raise AssertionError("Expected no version line in the generated formula")
        expected, arguments = generated_test(formula)
        for label, binary in ((f"release {tag}", released_binary), ("built CLI", built_binary)):
            output = subprocess.check_output([str(binary), *arguments], text=True)
            if expected not in output:
                raise AssertionError(
                    f"Generated assertion {expected!r} missing from {label} output:\n{output}"
                )
            print(f"PASS: generated assertion {expected!r} matches {label}", flush=True)


if __name__ == "__main__":
    main()
