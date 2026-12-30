"""Set the DangoFBT release identity in an isolated source checkout without Cargo."""

import argparse
import json
from pathlib import Path
import re
import tomllib

from release_identity import release_channel


INDEPENDENT = {
    "crates/dangofbt-domain",
    "crates/dangofbt-protocol",
    "crates/dangofbt-openvr-driver",
}


def stamp(root: Path, version: str, build: int):
    release_channel(version, build)

    root = root.resolve()
    changes = {}

    def checkout_file(relative):
        path = (root / relative).resolve(strict=True)
        if not path.is_relative_to(root):
            raise ValueError(f"Not a checkout file: {relative}")
        return path

    manifest = checkout_file("nsh.json")
    app = json.loads(manifest.read_bytes())
    old = app["version"]
    app.update(version=version, build=build)
    extensions = {}
    for name, dep in app["dependencies"].items():
        path = dep.get("path", "ext/dangofbt-native" if name == "dangofbt-native" else "")
        if path.startswith("ext/"):
            dep["version"] = f"={version}"
            extensions[name] = path
    if "dangofbt-native" not in extensions:
        raise ValueError("Missing native extension in nsh.json")
    changes[manifest] = json.dumps(app, ensure_ascii=False, indent=2) + "\n"

    nsh_lock = checkout_file("nsh.lock")
    lock = json.loads(nsh_lock.read_bytes())
    packages = {p["name"]: p for p in lock["packages"]}
    for name in extensions:
        packages[name]["version"] = version
    changes[nsh_lock] = json.dumps(lock, ensure_ascii=False, indent=2) + "\n"

    def replace_version(text, path):
        updated, count = re.subn(
            rf'''(?m)^([ \t]*version[ \t]*=[ \t]*["']){re.escape(old)}(["'])''',
            rf"\g<1>{version}\2", text, count=1,
        )
        if not count:
            raise ValueError(f"Expected app version {old} in {path}")
        return updated

    def cargo_manifest(directory, workspace=False):
        path = checkout_file(Path(directory) / "Cargo.toml")
        text = path.read_text(encoding="utf-8")
        data = tomllib.loads(text)
        section = data["workspace"] if workspace else data
        package = section["package"]
        if package["version"] != {"workspace": True}:
            header = "[workspace.package]" if workspace else "[package]"
            before, marker, after = text.partition(header)
            if not marker or package["version"] != old:
                raise ValueError(f"Expected {header} version {old} in {path}")
            changes[path] = before + marker + replace_version(after, path)
        return section

    workspace = cargo_manifest(".", workspace=True)
    members = set()
    for directory in workspace["members"]:
        if directory not in INDEPENDENT:
            members.add(cargo_manifest(directory)["package"]["name"])
    for name, directory in extensions.items():
        if cargo_manifest(directory)["package"]["name"] != name:
            raise ValueError(f"Extension name mismatch in {directory}")

    local = members | extensions.keys()
    locks = {".": members}
    locks.update({path: {name} for name, path in extensions.items()})
    for directory, required in locks.items():
        path = checkout_file(Path(directory) / "Cargo.lock")
        text = path.read_text(encoding="utf-8")
        blocks = re.split(r"(?m)(?=^\[\[package\]\])", text)
        found = set()
        for index, pkg in enumerate(tomllib.loads(text)["package"], start=1):
            for dep in pkg.get("dependencies", ()):
                name, _, qualified = dep.partition(" ")
                if name in local and qualified == old:
                    blocks[index] = blocks[index].replace(f'"{dep}"', f'"{name} {version}"')
            name = pkg["name"]
            if name in local and "source" not in pkg:
                blocks[index] = replace_version(blocks[index], path)
                found.add(name)
        if missing := required - found:
            raise ValueError(f"Missing local packages in {path}: {sorted(missing)}")
        changes[path] = "".join(blocks)

    for path, text in changes.items():
        path.write_text(text, encoding="utf-8", newline="\n")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--repo-root", required=True, type=Path)
    parser.add_argument("--version", required=True)
    parser.add_argument("--build", required=True, type=int)
    args = parser.parse_args()
    try:
        stamp(args.repo_root, args.version, args.build)
    except (KeyError, OSError, ValueError) as error:
        parser.error(str(error))
