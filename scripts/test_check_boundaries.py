#!/usr/bin/env python3
"""Unit tests for scripts/check_boundaries.py proving every rule catches real violations."""

from __future__ import annotations

import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import check_boundaries  # noqa: E402


class CheckBoundariesTests(unittest.TestCase):
    def _run_on_tree(self, files: dict[str, str]) -> list[str]:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            for rel, content in files.items():
                path = root / rel
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text(content, encoding="utf-8")
            return check_boundaries.check_repo(root)

    def test_catches_raw_hex_in_page_and_ui(self) -> None:
        violations = self._run_on_tree({
            "src/pages/home/HomePage.tsx": 'const c = "#ff00aa";\n',
            "src/ui/Badge.tsx": 'const b = "#123";\n',
        })
        self.assertEqual(len(violations), 2)
        self.assertTrue(all("[no-raw-hex]" in v for v in violations))

    def test_catches_nsh_base_import_in_page_but_allows_ui(self) -> None:
        violations = self._run_on_tree({
            "src/pages/home/HomePage.tsx": 'import { Button } from "nsh/base";\n',
            "src/ui/Button.tsx": 'import { Button } from "nsh/base";\n',
        })
        self.assertEqual(len(violations), 1)
        self.assertIn("[no-raw-nsh-base]", violations[0])

    def test_catches_sibling_page_internal_import_but_allows_barrel_and_lib(self) -> None:
        violations = self._run_on_tree({
            "src/pages/home/TrackerCard.tsx": "export const x = 1;\n",
            "src/pages/charts/index.ts": "export const Chart = 1;\n",
            "src/pages/assignment/BodyPage.tsx": (
                'import { x } from "../home/TrackerCard";\n'
                'import { Chart } from "../charts";\n'
                'import { y } from "../../lib/trackerDisplay";\n'
            ),
        })
        self.assertEqual(len(violations), 1)
        self.assertIn("[no-sibling-page-internals]", violations[0])

    def test_catches_react_hooks_browser_dom_and_prop_destructuring(self) -> None:
        violations = self._run_on_tree({
            "src/pages/home/Bad.tsx": (
                "export function BadView({ title }: { title: string }) {\n"
                "  const [v] = useState(0);\n"
                "  document.title = title;\n"
                "  return track.window.length + v;\n"
                "}\n"
            ),
        })
        tags = {v.split("]", 1)[0].split("[", 1)[1] for v in violations}
        self.assertEqual(tags, {"no-prop-destructure", "no-react-hooks", "no-browser-dom"})

    def test_catches_rust_glob_reexport(self) -> None:
        violations = self._run_on_tree({
            "crates/dangofbt-domain/src/lib.rs": "pub use sub::*;\n",
            "ext/dangofbt-native/src/lib.rs": "pub(crate) use helpers::*;\n",
        })
        self.assertEqual(len(violations), 2)
        self.assertTrue(all("[no-rust-glob-reexport]" in v for v in violations))

    def test_catches_rust_glob_reexport_in_sibling_ext_crate(self) -> None:
        violations = self._run_on_tree({
            "ext/dangofbt-native/src/lib.rs": "pub use crate::api::Entry;\n",
            "ext/dangofbt-viewport-nshm/src/lib.rs": "pub use inner::*;\n",
        })
        self.assertEqual(len(violations), 1)
        self.assertIn("ext/dangofbt-viewport-nshm/src/lib.rs", violations[0])
        self.assertIn("[no-rust-glob-reexport]", violations[0])

    def test_catches_sans_io_violation_but_allows_ip_value_types_and_state_fs(self) -> None:
        violations = self._run_on_tree({
            "crates/dangofbt-domain/src/id.rs": "use std::net::Ipv6Addr;\n",
            "crates/dangofbt-protocol/src/osc.rs": "use std::net::Ipv4Addr;\n",
            "crates/dangofbt-state/src/io.rs": "use std::fs;\n",
            "crates/dangofbt-engine/src/bad.rs": "use std::fs;\nuse std::net::UdpSocket;\n",
        })
        self.assertEqual(len(violations), 2)
        self.assertTrue(all("[sans-io-core-crates]" in v for v in violations))


if __name__ == "__main__":
    unittest.main()
