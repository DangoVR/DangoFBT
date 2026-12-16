#!/usr/bin/env python3
"""Backport NSH #6364 and distinguish memo publication from signal writes."""

import json
import os
from pathlib import Path
import shutil
import subprocess

os.chdir(Path(__file__).resolve().parents[1])
patch = Path("scripts/patches/nsh-reactivity.patch")
config = Path("target/nsh-reactivity.toml")
dest = Path("target/nsh-reactivity")
manifest = Path("ext/dangofbt-native/Cargo.toml")
crates = ("nsh-core", "nsh-base")

if config.exists() and all((dest / name / "Cargo.toml").exists() for name in crates):
    if all(p.stat().st_mtime <= config.stat().st_mtime for p in (patch, manifest, Path(__file__))):
        raise SystemExit(0)

config.unlink(missing_ok=True)
metadata = json.loads(subprocess.check_output([
    "cargo", "metadata", "--format-version", "1", "--locked", "--manifest-path", manifest,
]))
for name in crates:
    package = next(p for p in metadata["packages"] if p["name"] == name)
    if package["version"] != "0.10.0":
        raise SystemExit(f"Recheck {patch} for {name} {package['version']}")
    source = Path(package["manifest_path"]).parent
    local = dest / name
    shutil.copytree(source / "src", local / "src", dirs_exist_ok=True)
    if name == "nsh-base":
        shutil.copytree(source / "fonts", local / "fonts", dirs_exist_ok=True)
    (local / "Cargo.toml").write_bytes((source / "Cargo.toml").read_bytes() + b"\n[workspace]\n")

subprocess.run(["git", "apply", "--no-index", f"--directory={dest}", patch], check=True)
paths = [f"{dest}/{name}" for name in crates]
config.write_text(f"paths = {json.dumps(paths)}\n", encoding="utf-8")
