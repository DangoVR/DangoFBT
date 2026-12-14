#!/usr/bin/env python3
"""Unit tests for scripts/i18n_tool.py."""

from __future__ import annotations

import json
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import i18n_tool  # noqa: E402


class I18nToolTests(unittest.TestCase):
    def test_parse_and_roundtrip_attributes_multiline_and_selects(self) -> None:
        src = """\ufeff-app-name = DangoFBT

## Section
simple = Hello world
input-field =
    .label = Port In
    .placeholder = Enter port
multi =
    Line one
    Line two
plural = { $amount ->
    [one] 1 tap
   *[other] { $amount } taps
}
"""
        parsed, order = i18n_tool.parse_ftl_text(src)
        self.assertEqual(
            order,
            [
                "-app-name",
                "simple",
                "input-field.label",
                "input-field.placeholder",
                "multi",
                "plural",
            ],
        )
        self.assertEqual(parsed["input-field.label"], "Port In")
        self.assertEqual(parsed["multi"], "Line one\nLine two")

        template = i18n_tool.parse_en_template(src)
        serialized = i18n_tool.serialize_catalog(template, parsed, include_terms=True)
        reparsed, _ = i18n_tool.parse_ftl_text(serialized)
        self.assertEqual(reparsed, parsed)

    def test_validate_entry_distinguishes_interpolated_and_selector_only_vars(self) -> None:
        en_val = (
            "{ $bones } { $boneCount ->\n"
            "    [one] is\n"
            "   *[many] are\n"
            "} routed ({ $outputs })."
        )
        # zh-Hans omits plural-selector-only $boneCount: valid
        zh_ok = "{ $bones } 已路由（{ $outputs }）。"
        self.assertEqual(
            i18n_tool.validate_entry("settings-routing-duplicate-warning", "zh-Hans", zh_ok, en_val),
            [],
        )
        # Missing interpolated $outputs: invalid
        zh_bad = "{ $bones } 已路由。"
        errs = i18n_tool.validate_entry("settings-routing-duplicate-warning", "zh-Hans", zh_bad, en_val)
        self.assertTrue(any("missing interpolated variable" in e for e in errs))

        # Plural-inflected locale omitting selector-only $boneCount: flagged
        de_bad = "{ $bones } sind weitergeleitet ({ $outputs })."
        errs_de = i18n_tool.validate_entry("settings-routing-duplicate-warning", "de", de_bad, en_val)
        self.assertTrue(any("missing plural selector" in e for e in errs_de))

    def test_validate_entry_enforces_brand_terms_and_rich_tags(self) -> None:
        en_brand = "Welcome to { -app-name }"
        self.assertEqual(
            i18n_tool.validate_entry("onboarding-home", "fr", "Bienvenue dans { -app-name }", en_brand),
            [],
        )
        errs = i18n_tool.validate_entry("onboarding-home", "fr", "Bienvenue dans SlimeVR", en_brand)
        self.assertTrue(any("-app-name" in e for e in errs))
        self.assertTrue(any("SlimeVR" in e for e in errs))

        for leaked in (
            "DangoFBT",
            "dangofbt",
            "dangofbt-bindings-provider",
            "SlimeVR-Rust",
            "slimevr_rust",
            "slimevr-bindings-provider",
        ):
            leak_errs = i18n_tool.validate_entry("some-key", "fr", f"Using {leaked}", "Using { -app-name }")
            self.assertTrue(any(leaked in e for e in leak_errs), f"Expected leak error for {leaked}: {leak_errs}")

        en_tags = '<b>Warning:</b> See <docs path="a/b.html">docs</docs>.'
        self.assertEqual(
            i18n_tool.validate_entry(
                "warn-key", "ja", '<b>警告:</b> <docs path="a/b.html">ドキュメント</docs>を確認。', en_tags
            ),
            [],
        )
        bad_path = '<b>警告:</b> <docs path="wrong.html">ドキュメント</docs>を確認。'
        errs_tag = i18n_tool.validate_entry("warn-key", "ja", bad_path, en_tags)
        self.assertTrue(any("markup tags mismatch" in e for e in errs_tag))

    def test_rejects_unsupported_fluent_functions(self) -> None:
        errs = i18n_tool.validate_entry("k", "de", "Count: { NUMBER($n) }", "Count: { $n }")
        self.assertTrue(any("unsupported Fluent function" in e for e in errs))

    def test_scan_hardcoded_catches_raw_text_and_ignores_i18n_keys(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "App.tsx").write_text(
                'export function App(props: { t: (k: string) => string }) {\n'
                '  return <Text>Hardcoded Title</Text>;\n'
                '}\n',
                encoding="utf-8",
            )
            (root / "src").mkdir()
            (root / "src" / "Demo.tsx").write_text(
                'const steps = [{ id: "a", title: "Step A", key: "step-a" }];\n'
                'const obj = { label: "tracking_checklist-STEAMVR_DISCONNECTED-open" };\n'
                'export const el = <Button label="Click Me Now" />;\n',
                encoding="utf-8",
            )
            allow = root / "allow.json"
            allow.write_text(json.dumps({"exact_strings": [], "patterns": []}), encoding="utf-8")
            hits = i18n_tool.scan_hardcoded(root=root, allowlist_path=allow)
            snippets = [h[2] for h in hits]
            self.assertIn("<Text>Hardcoded Title</Text>", snippets)
            self.assertIn('label="Click Me Now"', snippets)
            self.assertEqual(len(hits), 2)

    def test_sync_roundtrip_with_real_english_catalog(self) -> None:
        en_path = i18n_tool.I18N_DIR / "en" / i18n_tool.CATALOG_NAME
        en_text = en_path.read_text(encoding="utf-8")
        en_parsed, _ = i18n_tool.parse_ftl_text(en_text)
        template = i18n_tool.parse_en_template(en_text)
        serialized = i18n_tool.serialize_catalog(template, en_parsed, include_terms=True)
        reparsed, _ = i18n_tool.parse_ftl_text(serialized)
        self.assertEqual(reparsed, en_parsed)

    def test_empty_stubs_serialize_empty_and_remain_untranslated(self) -> None:
        en_src = """-app-name = DangoFBT

## Section
translated = Hello
missing-msg = Untranslated English
field =
    .label = English label
    .placeholder = English placeholder
"""
        template = i18n_tool.parse_en_template(en_src)
        loc_patterns = {
            "translated": "こんにちは",
            "field.placeholder": "ポートを入力",
        }
        empty_stubs = {"missing-msg", "field.label"}
        serialized = i18n_tool.serialize_catalog(
            template,
            loc_patterns,
            include_terms=False,
            empty_stubs=empty_stubs,
        )
        self.assertIn("missing-msg =\n", serialized)
        self.assertNotIn("Untranslated English", serialized)
        self.assertIn("    .label =\n", serialized)
        self.assertNotIn("English label", serialized)

        parsed, _ = i18n_tool.parse_ftl_text(serialized)
        self.assertEqual(parsed, loc_patterns)
        self.assertEqual(i18n_tool.parse_ftl_empty_stubs(serialized), empty_stubs)

    def test_export_template_ftl_emits_empty_stubs_for_missing_keys(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            i18n_dir = root / "i18n"
            (i18n_dir / "en").mkdir(parents=True)
            (i18n_dir / "ja").mkdir(parents=True)
            (i18n_dir / "zh-Hans").mkdir(parents=True)
            (i18n_dir / "en" / "translation.ftl").write_text(
                "hello = Hello\nmissing-key = Wait for SteamVR\n",
                encoding="utf-8",
            )
            (i18n_dir / "ja" / "translation.ftl").write_text("hello = こんにちは\n", encoding="utf-8")
            (i18n_dir / "zh-Hans" / "translation.ftl").write_text("hello = 你好\n", encoding="utf-8")
            out_dir = root / "out"

            orig_dir = i18n_tool.I18N_DIR
            try:
                i18n_tool.I18N_DIR = i18n_dir
                rc = i18n_tool.cmd_export_template(
                    i18n_tool.build_parser().parse_args(
                        ["export-template", "--locale", "ja", "--missing-only", "--format", "ftl", "--out", str(out_dir)]
                    )
                )
            finally:
                i18n_tool.I18N_DIR = orig_dir

            self.assertEqual(rc, 0)
            ftl_out = (out_dir / "ja.ftl").read_text(encoding="utf-8")
            self.assertIn("# EN: Wait for SteamVR\nmissing-key =", ftl_out)
            self.assertNotIn("missing-key = Wait for SteamVR", ftl_out)

    def test_validate_isl_dir_checks_bom_and_placeholders(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            isl_dir = Path(tmp)
            good = (
                "[LangOptions]\r\n"
                "LanguageName=LangA\r\n"
                "LanguageID=$0409\r\n"
                "LanguageCodePage=0\r\n"
                "[Messages]\r\n"
                "Hello=Install %1%nContinue?\r\n"
                "[CustomMessages]\r\n"
                "Launch=Run %1\r\n"
            )
            (isl_dir / "A.isl").write_bytes(good.encode("utf-8-sig"))
            (isl_dir / "B.isl").write_bytes(good.replace("Install %1%nContinue?", "Install%nContinue?").encode("utf-8"))
            errs = i18n_tool.validate_isl_dir(isl_dir)
            self.assertTrue(any("missing required UTF-8 BOM" in e for e in errs))

            (isl_dir / "B.isl").write_bytes(good.replace("Install %1%nContinue?", "Install%nContinue?").encode("utf-8-sig"))
            errs2 = i18n_tool.validate_isl_dir(isl_dir)
            self.assertTrue(any("placeholder mismatch" in e for e in errs2))


if __name__ == "__main__":
    unittest.main()

