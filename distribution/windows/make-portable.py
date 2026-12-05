#!/usr/bin/env python3
"""Build a portable Windows zip with the branded EXE and app-local VC runtime."""
import argparse
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile


def make_zip(exe: Path, crt_dir: Path, output: Path) -> None:
    if not exe.is_file() or exe.name != "Murgi-Client.exe":
        raise ValueError("the staged Murgi-Client.exe is required")
    dlls = sorted(crt_dir.glob("*.dll"))
    if not dlls:
        raise ValueError("no app-local VC runtime DLLs were staged")
    output.parent.mkdir(parents=True, exist_ok=True)
    with ZipFile(output, "w", compression=ZIP_DEFLATED) as archive:
        archive.write(exe, exe.name)
        for dll in dlls:
            archive.write(dll, dll.name)
    with ZipFile(output) as archive:
        if archive.testzip() is not None:
            raise ValueError("portable zip failed its CRC check")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("exe", type=Path)
    parser.add_argument("crt_dir", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    make_zip(args.exe, args.crt_dir, args.output)
