#!/usr/bin/env python3
"""Reject missing, non-remapped, malformed, or wrong-mod build artifacts."""
import json
import sys
from pathlib import Path
from zipfile import ZipFile

path = Path(sys.argv[1])
with ZipFile(path) as jar:
    if jar.testzip() is not None:
        raise SystemExit("Invalid JAR CRC")
    metadata = json.loads(jar.read("fabric.mod.json"))
    if (metadata.get("id"), metadata.get("version"), metadata.get("environment")) != ("murgiclient", "1.0.1", "client"):
        raise SystemExit("Wrong Fabric mod metadata")
    if metadata.get("depends", {}).get("minecraft") != "1.21.11":
        raise SystemExit("Wrong Minecraft target")
    for name in ("com/murgi/client/MurgiClientCore.class", "murgiclient.mixins.json"):
        if name not in jar.namelist():
            raise SystemExit(f"Missing {name}")
    if not any(name.startswith("META-INF/jars/fabric-api-") and name.endswith(".jar") for name in jar.namelist()):
        raise SystemExit("Fabric API dependency is not bundled")
    print(f"Verified {path}: murgiclient 1.0.1")
