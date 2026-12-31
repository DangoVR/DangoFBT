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

    def test_allows_valid_ui_imports(self) -> None:
        violations = self._run_on_tree({
            "src/ui/Widget.tsx": (
                'import { Text, View } from "nsh";\n'
                'import { Button as BaseButton } from "nsh/base";\n'
                'import { registerFocusable } from "../lib/gamepadNav";\n'
                'import { DOCS_BASE_URL } from "../brand";\n'
                'import { tokens } from "../themes/tokens";\n'
                'import { Button } from "./Button";\n'
                'export * from "./Button";\n'
                '// import { trackers } from "../store";\n'
                '/* import "dangofbt-native"; */\n'
            ),
            "src/ui/nested/Field.tsx": (
                'import { registerFocusable } from "../../lib/gamepadNav";\n'
                'import { tokens } from "../../themes/tokens";\n'
                'import { Button } from "../Button";\n'
            ),
        })
        self.assertEqual(violations, [])

    def test_catches_ui_app_layer_imports(self) -> None:
        forbidden_lines = [
            'import { trackers } from "../store";',
            'import type { TrackerState } from "../store/trackers";',
            'import "../pages";',
            'import { HomePage } from "../pages/home/HomePage";',
            'export { checkUpdates } from "../desktop";',
            'export type { UpdateInfo } from "../desktop/updates";',
            'import { route } from "../app";',
            'import { routes } from "../app/routes";',
            'import { rpc } from "../bridge";',
            'export * from "../bridge/client";',
            'import { Viewport3D } from "../components";',
            'import { Viewport3D } from "../components/Viewport3D";',
            'import {\n  helper,\n} from "../store/helpers";',
            'const lazy = () => import("../components/QuickSearchDialog");',
            'import { App } from "../../App";',
        ]
        violations = self._run_on_tree({
            "src/ui/Bad.tsx": "\n".join(forbidden_lines) + "\n",
            "src/ui/nested/DeepBad.tsx": 'import { trackers } from "../../store/trackers";\n',
        })
        self.assertEqual(len(violations), len(forbidden_lines) + 1)
        self.assertTrue(all("[no-ui-app-imports]" in v for v in violations))

    def test_catches_ui_native_module_imports(self) -> None:
        forbidden_lines = [
            'import { NativeI18n } from "dangofbt-native";',
            'import "dangofbt-native";',
            'export { SoftwareViewport } from "dangofbt-viewport-nshm";',
            'import type { SteamVrBridge } from "dangofbt-steamvr-nshm";',
            'import { CustomBinding } from "dangofbt-custom-nshm";',
            'const mod = () => import("dangofbt-audio-nshm");',
        ]
        violations = self._run_on_tree({
            "src/ui/NativeBad.tsx": "\n".join(forbidden_lines) + "\n",
            "src/components/Viewport3D.tsx": (
                'import { NativeI18n } from "dangofbt-native";\n'
                'import { SoftwareViewport } from "dangofbt-viewport-nshm";\n'
                'import { trackers } from "../store";\n'
            ),
        })
        self.assertEqual(len(violations), len(forbidden_lines))
        self.assertTrue(all("src/ui/NativeBad.tsx:" in v and "[no-ui-app-imports]" in v for v in violations))

    def test_catches_multiline_ui_imports_require_and_windows_backslashes(self) -> None:
        violations = self._run_on_tree({
            "src/ui/MultilineAndWin.tsx": (
                "export * from\n"
                '  "../bridge";\n'
                "const lazy = () => import(\n"
                '  "../store"\n'
                ");\n"
                "const cjs = require(\n"
                '  "../store"\n'
                ");\n"
                'import { a } from "..\\\\store";\n'
                'import { b } from "..\\store";\n'
                'import { c } from "src\\\\store";\n'
                'const direct = require("../desktop/updates");\n'
                'import legacy = require("../components/Viewport3D");\n'
            ),
        })
        self.assertEqual(len(violations), 8)
        self.assertIn("src/ui/MultilineAndWin.tsx:2: [no-ui-app-imports]", violations[0])
        self.assertIn("src/ui/MultilineAndWin.tsx:4: [no-ui-app-imports]", violations[1])
        self.assertIn("src/ui/MultilineAndWin.tsx:7: [no-ui-app-imports]", violations[2])
        self.assertIn("src/ui/MultilineAndWin.tsx:9: [no-ui-app-imports]", violations[3])
        self.assertIn("src/ui/MultilineAndWin.tsx:10: [no-ui-app-imports]", violations[4])
        self.assertIn("src/ui/MultilineAndWin.tsx:11: [no-ui-app-imports]", violations[5])
        self.assertIn("src/ui/MultilineAndWin.tsx:12: [no-ui-app-imports]", violations[6])
        self.assertIn("src/ui/MultilineAndWin.tsx:13: [no-ui-app-imports]", violations[7])

    def test_ignores_ui_import_text_inside_strings_templates_comments_and_member_calls(self) -> None:
        violations = self._run_on_tree({
            "src/ui/SafeLiterals.tsx": (
                'const s1 = \'import("../store")\';\n'
                'const s2 = "export * from \'../bridge\'";\n'
                'const s3 = `import { x } from "../store"\nrequire("../store")`;\n'
                'const s4 = \'don\\\'t import("../store")\';\n'
                'const re = /[\'"`]/;\n'
                '/*\n'
                ' * export * from "../bridge"\n'
                ' * import("../store")\n'
                ' * require("../store")\n'
                ' */\n'
                '// require("../store")\n'
                'const ok1 = validator.require("../store");\n'
                'const ok2 = validator?.require("../store");\n'
                'const ok3 = loader.import("../store");\n'
                'export const ok4 = `${`nested import("../store")`}`;\n'
                'export function Help() {\n'
                '  return (\n'
                '    <View>\n'
                '      <Text>require("../store")</Text>\n'
                '      <Text>`</Text>\n'
                '    </View>\n'
                '  );\n'
                '}\n'
            ),
        })
        self.assertEqual(violations, [])

    def test_catches_ui_imports_after_jsx_text_arrow_regex_spread_and_trailing_comma(self) -> None:
        violations = self._run_on_tree({
            "src/ui/Tricky.tsx": (
                'export const arrowRe = (s: string) => /[`]/.test(s);\n'
                'export const spread = { ...require("../store") };\n'
                'export const trailing = require("../bridge",);\n'
                'export function Demo() {\n'
                '  return (\n'
                '    <View>\n'
                '      <Text>`</Text>\n'
                '      <Text>{require("../desktop")}</Text>\n'
                '    </View>\n'
                '  );\n'
                '}\n'
                'export const afterJsx = import("../pages");\n'
            ),
        })
        self.assertEqual(len(violations), 4)
        self.assertTrue(all("[no-ui-app-imports]" in v for v in violations))
        self.assertIn("src/ui/Tricky.tsx:2:", violations[0])
        self.assertIn("src/ui/Tricky.tsx:3:", violations[1])
        self.assertIn("src/ui/Tricky.tsx:8:", violations[2])
        self.assertIn("src/ui/Tricky.tsx:12:", violations[3])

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

    def test_ignores_block_and_jsdoc_comments_but_catches_code_after_comment(self) -> None:
        violations = self._run_on_tree({
            "src/lib/sample.ts": (
                "/**\n"
                " * Tracks velocity over a 500 ms sliding window. Combines deltas.\n"
                " * Also ignores document.title and useState() inside JSDoc.\n"
                " */\n"
                "export const ok = 1;\n"
                "/* inline */ export const bad = window.innerWidth;\n"
                "return/* glued */document.body;\n"
            ),
        })
        self.assertEqual(len(violations), 2)
        self.assertIn("src/lib/sample.ts:6: [no-browser-dom]", violations[0])
        self.assertIn("src/lib/sample.ts:7: [no-browser-dom]", violations[1])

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

    def test_allows_valid_extension_imports_and_ignores_declarations_and_tests(self) -> None:
        violations = self._run_on_tree({
            "extensions/my-ext/index.tsx": (
                'import { signal, Text, View } from "nsh";\n'
                'import { FileDialog } from "nsh/desktop";\n'
                'import type { DangoFbtPluginApi } from "./host";\n'
                'import { helper } from "./sub/helper";\n'
                'import manifest from "./nsh.json";\n'
                'export const id = manifest.id;\n'
                'export default function activate(_host: DangoFbtPluginApi) { return () => helper(); }\n'
            ),
            "extensions/my-ext/sub/helper.ts": 'export function helper() { return 1; }\n',
            "extensions/my-ext/dango-plugin-ui.d.ts": 'import type { ButtonProps } from "nsh/base";\nexport type B = ButtonProps;\n',
            "extensions/my-ext/index.test.tsx": 'import { x } from "../../src/lib/plugins";\nexport const y = x;\n',
        })
        self.assertEqual(violations, [])

    def test_catches_extension_internal_imports_nsh_base_and_ui_hygiene(self) -> None:
        violations = self._run_on_tree({
            "extensions/my-ext/index.tsx": (
                'import { plugins } from "../../src/lib/plugins";\n'
                'import { store } from "src/store";\n'
                'import { App } from "../../App";\n'
                'import { Native } from "dangofbt-native";\n'
                'import { Dev } from "dangofbt-devices-nshm";\n'
                'import { peer } from "../other-ext/index";\n'
                'import { Button } from "nsh/base";\n'
                'const lazy = () => import("../../src/pages/devices");\n'
                'export function BadPanel({ title }: { title: string }) {\n'
                '  const [v] = useState(0);\n'
                '  const hex = "#ff00aa";\n'
                '  document.title = title;\n'
                '  return { plugins, store, App, Native, Dev, peer, Button, lazy, v, hex };\n'
                '}\n'
            ),
            "extensions/my-ext/nested/deep.ts": 'import { a } from "../../../src/lib/plugins";\nexport const b = a;\n',
        })
        internal_violations = [v for v in violations if "[no-extension-internal-imports]" in v]
        self.assertEqual(len(internal_violations), 8)
        self.assertTrue(any("[no-raw-nsh-base]" in v for v in violations))
        self.assertTrue(any("[no-raw-hex]" in v for v in violations))
        self.assertTrue(any("[no-react-hooks]" in v for v in violations))
        self.assertTrue(any("[no-browser-dom]" in v for v in violations))
        self.assertTrue(any("[no-prop-destructure]" in v for v in violations))

    def test_catches_extension_mts_and_cts_violations_while_ignoring_declarations(self) -> None:
        violations = self._run_on_tree({
            "extensions/my-ext/bad.mts": (
                'import { plugins } from "../../src/lib/plugins";\n'
                'export const leaked = plugins;\n'
            ),
            "extensions/my-ext/bad.cts": (
                'import { Button } from "nsh/base";\n'
                'export const rawButton = Button;\n'
            ),
            "extensions/my-ext/types.d.mts": (
                'import type { ButtonProps } from "nsh/base";\n'
                'export type B = ButtonProps;\n'
            ),
            "extensions/my-ext/types.d.cts": (
                'import type { ButtonProps } from "nsh/base";\n'
                'export type C = ButtonProps;\n'
            ),
        })
        self.assertEqual(len(violations), 2)
        self.assertTrue(any("extensions/my-ext/bad.mts" in v and "[no-extension-internal-imports]" in v for v in violations))
        self.assertTrue(any("extensions/my-ext/bad.cts" in v and "[no-raw-nsh-base]" in v for v in violations))


if __name__ == "__main__":
    unittest.main()
