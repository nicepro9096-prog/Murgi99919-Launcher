#!/usr/bin/env python3
"""Stage a branded Windows executable and point cargo-packager at it.

The cargo binary name stays unchanged for other platforms and signing. Call
this after signing (release) or building (nightly), before cargo-packager.
"""
import argparse
import shutil
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CARGO = ROOT / "packages/oneclient_app/Cargo.toml"
OLD = 'binaries = [{ path = "oneclient_app", main = true }]'
NEW = 'binaries = [{ path = "Murgi-Client", main = true }]'


def stage(out_dir: Path, cargo_file: Path) -> None:
    source = out_dir / "oneclient_app.exe"
    if not source.is_file():
        raise FileNotFoundError(source)
    text = cargo_file.read_text(encoding="utf-8")
    if text.count(OLD) != 1:
        raise ValueError("expected exactly one packager binaries declaration")
    shutil.copy2(source, out_dir / "Murgi-Client.exe")
    cargo_file.write_text(text.replace(OLD, NEW, 1), encoding="utf-8")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("out_dir", type=Path)
    parser.add_argument("--cargo-toml", type=Path, default=CARGO)
    args = parser.parse_args()
    stage(args.out_dir, args.cargo_toml)
