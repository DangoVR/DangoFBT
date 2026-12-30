import json
from pathlib import Path
import tempfile
import tomllib
import unittest

from preview_stamp import stamp


OLD = "26.12.0-beta.9"
PREVIEW = "27.1.0-main.21"


class StampTests(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = Path(folder.name)
        self.extensions = ["dangofbt-native", "dangofbt-steamvr-nshm", "dangofbt-viewport-nshm"]
        self.independent = ["dangofbt-domain", "dangofbt-protocol", "dangofbt-openvr-driver"]
        deps = {name: {"path": f"ext/{name}", "version": f"={OLD}"} for name in self.extensions}
        deps["dangofbt-steamvr-nshm"]["targets"] = ["windows", "linux"]
        deps["external"] = {"version": f"={OLD}"}
        self.put("nsh.json", json.dumps({"version": OLD, "build": 20, "dependencies": deps}))
        self.put("nsh.lock", json.dumps({
            "version": 2, "packages": [{"name": n, "version": OLD} for n in deps],
        }))
        members = ["host", "explicit", *self.independent]
        paths = [f"crates/{name}" for name in members]
        self.put("Cargo.toml", f'[workspace]\nmembers = {paths!r}\n[workspace.package]\nversion = "{OLD}"\n')
        for name in [*members, *self.extensions]:
            directory = "ext" if name in self.extensions else "crates"
            version = "version.workspace = true" if name == "host" else f'version = "{OLD}"'
            self.put(f"{directory}/{name}/Cargo.toml", f'[package]\nname = "{name}"\n{version}\n')
        locks = "".join(f'[[package]]\nname = "{n}"\nversion = "{OLD}"\n' for n in members)
        locks += f'[[package]]\nname = "host"\nversion = "{OLD}"\nsource = "registry+https://example.org"\n'
        locks += f'dependencies = ["explicit {OLD}", "dangofbt-domain {OLD}"]\n'
        self.put("Cargo.lock", locks)
        for name in self.extensions:
            locks += f'[[package]]\nname = "{name}"\nversion = "{OLD}"\n'
            self.put(f"ext/{name}/Cargo.lock", locks)

    def put(self, path, contents):
        file = self.root / path
        file.parent.mkdir(exist_ok=True, parents=True)
        file.write_text(contents, encoding="utf-8")

    def test_all_platforms_and_local_siblings_only(self):
        stamp(self.root, PREVIEW, 21)
        stamp(self.root, PREVIEW, 21)
        app = json.loads((self.root / "nsh.json").read_bytes())
        self.assertEqual((app["version"], app["build"]), (PREVIEW, 21))
        self.assertEqual(app["dependencies"]["dangofbt-steamvr-nshm"]["targets"], ["windows", "linux"])
        lock = json.loads((self.root / "nsh.lock").read_bytes())
        self.assertEqual(lock["version"], 2)
        for package in lock["packages"]:
            name = package["name"]
            expected = PREVIEW if name in self.extensions else OLD
            self.assertEqual(package["version"], expected)
            self.assertEqual(app["dependencies"][name]["version"], f"={expected}")
        for path in self.root.rglob("Cargo.toml"):
            data = tomllib.loads(path.read_text(encoding="utf-8"))
            pkg = data.get("workspace", data)["package"]
            if pkg.get("name") == "host":
                self.assertEqual(pkg["version"], {"workspace": True})
            else:
                self.assertEqual(pkg["version"], OLD if pkg.get("name") in self.independent else PREVIEW)
        for path in self.root.rglob("Cargo.lock"):
            for pkg in tomllib.loads(path.read_text(encoding="utf-8"))["package"]:
                independent = pkg["name"] in self.independent or "source" in pkg
                self.assertEqual(pkg["version"], OLD if independent else PREVIEW)
                if "source" in pkg:
                    self.assertEqual(pkg["dependencies"], [f"explicit {PREVIEW}", f"dangofbt-domain {OLD}"])

    def test_ordinary_and_maximum_preview_builds(self):
        for version in ("27.1.0-main.65535", "27.1.0-beta.10", "27.1.0"):
            stamp(self.root, version, 65535)
            app = json.loads((self.root / "nsh.json").read_bytes())
            self.assertEqual((app["version"], app["build"]), (version, 65535))

    def test_rejects_invalid_identity_and_incomplete_tree_before_writing(self):
        for version, build in [
            (PREVIEW, 22), (OLD, 0), (OLD, 65536), ("27.1.0-beta.0", 21),
            ("27.1.0-main.021", 21), ("27.1.0-main.0", 21), ("27.1.0-main.65536", 21),
        ]:
            with self.subTest(version=version, build=build), self.assertRaises(ValueError):
                stamp(self.root, version, build)
        self.put("ext/dangofbt-viewport-nshm/Cargo.lock", '[[package]]\nname = "other"\nversion = "1"\n')
        with self.assertRaises(ValueError):
            stamp(self.root, PREVIEW, 21)
        self.assertEqual(json.loads((self.root / "nsh.json").read_bytes())["version"], OLD)
