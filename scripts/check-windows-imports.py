"""Reject Visual C++ Redistributable imports in a Windows release binary."""

import argparse
import os
from pathlib import Path
import re
import subprocess
import sys


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path)
    args = parser.parse_args()

    target_libdir = subprocess.check_output(["rustc", "--print", "target-libdir"], text=True)
    tool = "llvm-readobj.exe" if os.name == "nt" else "llvm-readobj"
    readobj = Path(target_libdir.strip()).parent / "bin" / tool
    report = subprocess.check_output([readobj, "--coff-imports", args.binary], text=True)
    imports = re.findall(r"^  Name: (\S+\.dll)$", report, re.IGNORECASE | re.MULTILINE)
    if not imports:
        sys.exit(f"{args.binary}: no DLL imports found in llvm-readobj output")

    print(f"{args.binary}: {', '.join(imports)}")
    runtime = [name for name in imports if name.lower().startswith(("vcruntime140", "msvcp140"))]
    if runtime:
        sys.exit(f"Imports DLLs from the Visual C++ Redistributable: {', '.join(runtime)}")


if __name__ == "__main__":
    main()
