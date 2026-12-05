#!/usr/bin/env python3
"""Rebuild the embedded, reproducible Minecraft 1.21.11 language pack."""
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

root = Path(__file__).resolve().parent
output = root.parent / "MurgiClient-BrandOverride.zip"
with ZipFile(output, "w", compression=ZIP_DEFLATED) as archive:
    for path in sorted([root / "pack.mcmeta", *root.joinpath("assets").rglob("*.json")]):
        info = ZipInfo(path.relative_to(root).as_posix(), (2020, 1, 1, 0, 0, 0))
        info.compress_type = ZIP_DEFLATED
        info.external_attr = 0o644 << 16
        archive.writestr(info, path.read_bytes())
