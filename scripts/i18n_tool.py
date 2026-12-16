#!/usr/bin/env python3
"""Fluent i18n validation, template export, sync, reporting, and hardcoded-UI audit tool.

Mirrors the subset Fluent parser in ``ext/dangofbt-native/src/i18n.rs`` so every
catalog validated or emitted by this tool parses identically in the native app.
"""

from __future__ import annotations

import argparse
import json
import os
import re
import sys
from collections import Counter
from dataclasses import dataclass, field
from pathlib import Path
from typing import Any

REPO_ROOT = Path(__file__).resolve().parent.parent
I18N_DIR = REPO_ROOT / "assets" / "i18n"
CATALOG_NAME = "translation.ftl"
ALLOWLIST_PATH = Path(__file__).resolve().parent / "i18n_hardcoded_allowlist.json"

BRAND_TERM_KEYS = (
    "-app-name",
    "-bundled-driver-name",
    "-bindings-provider-name",
)
BRAND_LEAK_PATTERNS = (
    ("SlimeVR-Rust", re.compile(r"SlimeVR-Rust")),
    ("slimevr_rust", re.compile(r"\bslimevr_rust\b")),
    ("slimevr-bindings-provider", re.compile(r"\bslimevr-bindings-provider\b")),
    ("DangoFBT", re.compile(r"\bDangoFBT\b")),
    ("dangofbt", re.compile(r"\bdangofbt\b")),
    ("dangofbt-bindings-provider", re.compile(r"\bdangofbt-bindings-provider\b")),
)
IDENT_RE = re.compile(r"^[A-Za-z][A-Za-z0-9_-]*$")
FLUENT_FUNC_RE = re.compile(r"^[A-Z][A-Z0-9_]*\s*\(")
TAG_RE = re.compile(r"<(/?)([A-Za-z][A-Za-z0-9_-]*)([^>]*)>")
DOCS_PATH_RE = re.compile(r"""^\s*path\s*=\s*(?:"([^"]*)"|'([^']*)')\s*$""")

PLURAL_NO_INFLECTION_PREFIXES = ("ja", "ko", "th", "vi", "zh")


@dataclass
class TemplateItem:
    """One section header or message group in the canonical English catalog."""

    kind: str  # "comments" | "entry"
    lines: list[str] = field(default_factory=list)
    msg_id: str = ""
    has_value: bool = False
    attributes: list[str] = field(default_factory=list)


def is_identifier(text: str) -> bool:
    return bool(IDENT_RE.match(text))


def split_assignment(line: str) -> tuple[str, str] | None:
    if "=" not in line:
        return None
    ident, value = line.split("=", 1)
    ident = ident.rstrip()
    bare = ident[1:] if ident.startswith("-") else ident
    if not is_identifier(bare):
        return None
    return ident, value.lstrip()


def parse_ftl_text(source: str) -> tuple[dict[str, str], list[str]]:
    """Parses a Fluent catalog using the exact state machine in ``i18n.rs``."""
    patterns: dict[str, str] = {}
    order: list[str] = []
    entry: str | None = None
    key = ""
    pattern_parts: list[str] = []
    blank_lines = 0

    def store() -> None:
        nonlocal key, pattern_parts
        if pattern_parts:
            pat = "".join(pattern_parts)
            if pat:
                if key not in patterns:
                    order.append(key)
                patterns[key] = pat
        key = ""
        pattern_parts = []

    def append_line(text: str, blanks: int) -> None:
        if pattern_parts:
            pattern_parts.append("\n" * (blanks + 1))
        pattern_parts.append(text)

    cleaned = source.lstrip("\ufeff")
    for line in cleaned.splitlines():
        text = line.strip()
        if not text:
            blank_lines += 1
            continue
        indented = line.startswith((" ", "\t"))
        if text.startswith("#"):
            store()
            entry = None
        elif indented and text.startswith("."):
            attr = split_assignment(text.lstrip("."))
            if entry is not None and attr is not None:
                store()
                attr_name, attr_val = attr
                key = f"{entry}.{attr_name}"
                if attr_val:
                    pattern_parts.append(attr_val)
            elif key:
                append_line(text, blank_lines)
        elif indented or text.startswith("}"):
            if key:
                append_line(text, blank_lines)
        else:
            store()
            assigned = split_assignment(text)
            if assigned is not None:
                msg_id, msg_val = assigned
                key = msg_id
                if msg_val:
                    pattern_parts.append(msg_val)
                entry = msg_id
            else:
                entry = None
        blank_lines = 0

    store()
    return patterns, order


def parse_ftl_empty_stubs(source: str) -> set[str]:
    """Identifies message and attribute keys declared with an empty value (`key =`)."""
    empty_stubs: set[str] = set()
    entry: str | None = None
    key = ""
    pattern_parts: list[str] = []
    blank_lines = 0

    def store() -> None:
        nonlocal key, pattern_parts
        if key:
            if pattern_parts:
                empty_stubs.discard(key)
            else:
                empty_stubs.add(key)
        key = ""
        pattern_parts = []

    def append_line(text: str, blanks: int) -> None:
        if pattern_parts:
            pattern_parts.append("\n" * (blanks + 1))
        pattern_parts.append(text)

    cleaned = source.lstrip("\ufeff")
    for line in cleaned.splitlines():
        text = line.strip()
        if not text:
            blank_lines += 1
            continue
        indented = line.startswith((" ", "\t"))
        if text.startswith("#"):
            store()
            entry = None
        elif indented and text.startswith("."):
            attr = split_assignment(text.lstrip("."))
            if entry is not None and attr is not None:
                if key == entry and not pattern_parts:
                    key = ""
                store()
                attr_name, attr_val = attr
                key = f"{entry}.{attr_name}"
                if attr_val:
                    pattern_parts.append(attr_val)
            elif key:
                append_line(text, blank_lines)
        elif indented or text.startswith("}"):
            if key:
                append_line(text, blank_lines)
        else:
            store()
            assigned = split_assignment(text)
            if assigned is not None:
                msg_id, msg_val = assigned
                key = msg_id
                if msg_val:
                    pattern_parts.append(msg_val)
                entry = msg_id
            else:
                entry = None
        blank_lines = 0

    store()
    return empty_stubs


def parse_ftl_file(path: Path) -> tuple[dict[str, str], list[str]]:
    return parse_ftl_text(path.read_text(encoding="utf-8"))


def parse_en_template(source: str) -> list[TemplateItem]:
    """Extracts section comments and message/attribute grouping from ``en/translation.ftl``."""
    items: list[TemplateItem] = []
    pending_comments: list[str] = []
    current_entry: TemplateItem | None = None

    def flush_comments() -> None:
        nonlocal pending_comments
        if pending_comments:
            items.append(TemplateItem(kind="comments", lines=pending_comments))
            pending_comments = []

    cleaned = source.lstrip("\ufeff")
    for line in cleaned.splitlines():
        text = line.strip()
        if not text:
            if current_entry is None and pending_comments and pending_comments[-1] != "":
                pending_comments.append("")
            continue
        indented = line.startswith((" ", "\t"))
        if text.startswith("#"):
            current_entry = None
            pending_comments.append(line)
        elif indented and text.startswith("."):
            attr = split_assignment(text.lstrip("."))
            if current_entry is not None and attr is not None:
                attr_name = attr[0]
                if attr_name not in current_entry.attributes:
                    current_entry.attributes.append(attr_name)
        elif indented or text.startswith("}"):
            continue
        else:
            assigned = split_assignment(text)
            if assigned is not None:
                msg_id, msg_val = assigned
                flush_comments()
                current_entry = TemplateItem(
                    kind="entry",
                    msg_id=msg_id,
                    has_value=bool(msg_val),
                )
                items.append(current_entry)
            else:
                current_entry = None

    flush_comments()
    return items


def format_ftl_assignment(lhs: str, pattern: str, indent: str = "") -> list[str]:
    """Serializes one message or attribute pattern so ``parse_ftl_text`` round-trips identically."""
    if pattern == "":
        return [f"{indent}{lhs} ="]
    lines = pattern.split("\n")
    if len(lines) == 1 and not lines[0].startswith((".", "*", "[")):
        return [f"{indent}{lhs} = {lines[0]}"]
    out: list[str] = []
    first = lines[0]
    if first and not first.startswith(("{", ".", "*", "[")):
        out.append(f"{indent}{lhs} = {first}")
        rest = lines[1:]
    else:
        out.append(f"{indent}{lhs} =")
        rest = lines
    cont_indent = indent + "    "
    for line in rest:
        if line == "":
            out.append("")
        else:
            out.append(f"{cont_indent}{line}")
    return out


def normalize_pattern(value: str) -> str:
    """Normalizes line-by-line whitespace to match ``FluentCatalog::parse``."""
    return "\n".join(line.strip() for line in value.strip("\n").split("\n"))


def serialize_catalog(
    template: list[TemplateItem],
    patterns: dict[str, str],
    include_terms: bool,
    empty_stubs: set[str] | None = None,
) -> str:
    """Writes a catalog in exact canonical ``en`` section and message order."""
    stubs = empty_stubs or set()
    out_lines: list[str] = []
    pending_comments: list[str] = []
    for item in template:
        if item.kind == "comments":
            if out_lines and out_lines[-1] != "":
                pending_comments.append("")
            pending_comments.extend(item.lines)
            continue

        msg_id = item.msg_id
        if msg_id.startswith("-") and not include_terms:
            pending_comments.clear()
            continue

        msg_val = patterns.get(msg_id)
        msg_stub = msg_val is None and msg_id in stubs
        attr_vals: list[tuple[str, str]] = []
        for attr in item.attributes:
            attr_key = f"{msg_id}.{attr}"
            if attr_key in patterns:
                attr_vals.append((attr, patterns[attr_key]))
            elif attr_key in stubs:
                attr_vals.append((attr, ""))
        if msg_val is None and not msg_stub and not attr_vals:
            continue

        if pending_comments:
            while pending_comments and pending_comments[0] == "" and not out_lines:
                pending_comments.pop(0)
            out_lines.extend(pending_comments)
            pending_comments.clear()

        if msg_val is not None:
            out_lines.extend(format_ftl_assignment(msg_id, msg_val))
        else:
            out_lines.append(f"{msg_id} =")
        for attr_name, attr_val in attr_vals:
            out_lines.extend(format_ftl_assignment(f".{attr_name}", attr_val, indent="    "))

    # Any trailing extra keys not in template are intentionally omitted (pruned) unless caller kept them.
    text = "\n".join(line.rstrip() for line in out_lines).strip("\n") + "\n"
    return text


def find_placeable_end(text: str) -> int | None:
    """Mirrors ``placeable_end`` in ``i18n.rs``."""
    length = len(text)
    depth = 0
    idx = 0
    while idx < len(text):
        ch = text[idx]
        if ch == "{":
            depth += 1
            idx += 1
            # Skip quoted string literal inside placeable if present immediately after '{'
            trimmed = text[idx:].lstrip()
            if trimmed.startswith('"'):
                quote_start = len(text) - len(trimmed) + 1
                escaped = False
                pos = quote_start
                while pos < len(text):
                    c = text[pos]
                    if c == '"' and not escaped:
                        idx = pos + 1
                        break
                    escaped = c == "\\" and not escaped
                    pos += 1
                else:
                    return None
        elif ch == "}":
            depth -= 1
            idx += 1
            if depth == 0:
                return idx
        else:
            idx += 1
    return None


def find_next_variant(pattern: str, inline: bool) -> tuple[int, str, str, bool] | None:
    """Mirrors ``next_variant`` in ``i18n.rs``. Returns (start, key, body, is_default)."""
    pos = 0
    n = len(pattern)
    while pos < n:
        ch = pattern[pos]
        if ch == "{":
            end = find_placeable_end(pattern[pos:])
            if end is None:
                return None
            pos += end
            continue
        if ch in ("[", "*"):
            if inline:
                boundary = pos == 0 or pattern[pos - 1].isspace()
            else:
                # Reverse scan skipping spaces and tabs to see if preceded by '\n'
                rev = pos - 1
                while rev >= 0 and pattern[rev] in (" ", "\t"):
                    rev -= 1
                boundary = rev >= 0 and pattern[rev] == "\n"

            default = pattern[pos] == "*"
            marker = pattern[pos + 1 :] if default else pattern[pos:]
            if boundary and marker.startswith("[") and "]" in marker[1:]:
                key, body = marker[1:].split("]", 1)
                is_num = False
                try:
                    float(key)
                    is_num = key.lower() not in ("nan", "inf", "-inf", "+inf", "infinity")
                except ValueError:
                    is_num = False
                if is_identifier(key) or is_num:
                    return pos, key, body, default
        pos += 1
    return None


def extract_variants(variants_text: str) -> tuple[list[tuple[str, str, bool]], list[str]]:
    errors: list[str] = []
    inline = not variants_text.lstrip(" \t").startswith("\n")
    marker = find_next_variant(variants_text, inline)
    if marker is None:
        return [], ["select expression has no valid variants"]

    # Check if there is non-whitespace text before first variant
    prefix = variants_text[: marker[0]].strip()
    if prefix:
        errors.append(f"unexpected text before first select variant: {prefix!r}")

    variants: list[tuple[str, str, bool]] = []
    while True:
        _, v_key, body_rest, is_default = marker
        nxt = find_next_variant(body_rest, inline)
        body = (body_rest if nxt is None else body_rest[: nxt[0]]).strip()
        variants.append((v_key, body, is_default))
        if nxt is None:
            break
        marker = nxt

    defaults = [v for v in variants if v[2]]
    if len(defaults) != 1:
        errors.append(f"select expression must have exactly 1 default '*' variant, found {len(defaults)}")
    return variants, errors


@dataclass
class PatternFeatures:
    interpolated_vars: set[str] = field(default_factory=set)
    selector_vars: set[str] = field(default_factory=set)
    terms: set[str] = field(default_factory=set)
    msg_refs: set[str] = field(default_factory=set)
    syntax_errors: list[str] = field(default_factory=list)


def analyze_pattern(pattern: str, features: PatternFeatures | None = None) -> PatternFeatures:
    if features is None:
        features = PatternFeatures()
    idx = 0
    n = len(pattern)
    while idx < n:
        ch = pattern[idx]
        if ch == "{":
            end = find_placeable_end(pattern[idx:])
            if end is None:
                features.syntax_errors.append("unclosed '{' placeable")
                break
            expr = pattern[idx + 1 : idx + end - 1].strip()
            analyze_expression(expr, features)
            idx += end
        elif ch == "}":
            features.syntax_errors.append("unmatched '}' outside placeable")
            idx += 1
        else:
            idx += 1
    return features


def analyze_expression(expr: str, features: PatternFeatures) -> None:
    if not expr:
        features.syntax_errors.append("empty '{}' placeable")
        return
    if expr.startswith('"') and expr.endswith('"') and len(expr) >= 2:
        return
    if FLUENT_FUNC_RE.match(expr):
        features.syntax_errors.append(f"unsupported Fluent function expression {{{expr}}}")
        return
    if "->" in expr:
        selector, variants_text = expr.split("->", 1)
        selector = selector.strip()
        if not selector.startswith("$") or not is_identifier(selector[1:]):
            features.syntax_errors.append(f"invalid select selector {selector!r}")
        else:
            features.selector_vars.add(selector[1:])
        variants, v_errs = extract_variants(variants_text)
        features.syntax_errors.extend(v_errs)
        for _, v_body, _ in variants:
            analyze_pattern(v_body, features)
        return
    if expr.startswith("$"):
        var_name = expr[1:]
        if not is_identifier(var_name):
            features.syntax_errors.append(f"invalid variable reference {expr!r}")
        else:
            features.interpolated_vars.add(var_name)
        return
    if expr.startswith("-"):
        bare = expr[1:]
        if "." in bare:
            base, attr = bare.split(".", 1)
            valid = is_identifier(base) and is_identifier(attr)
        else:
            valid = is_identifier(bare)
        if not valid:
            features.syntax_errors.append(f"invalid term reference {expr!r}")
        else:
            features.terms.add(expr)
        return
    if "." in expr:
        base, attr = expr.split(".", 1)
        valid = is_identifier(base) and is_identifier(attr)
    else:
        valid = is_identifier(expr)
    if not valid:
        features.syntax_errors.append(f"invalid Fluent expression {{{expr}}}")
    else:
        features.msg_refs.add(expr)


def extract_tags(pattern: str) -> tuple[Counter[tuple[str, str]], list[str]]:
    """Extracts normalized HTML/rich-text tags and validates tag balance/attributes."""
    tags: Counter[tuple[str, str]] = Counter()
    errors: list[str] = []
    stack: list[str] = []
    for m in TAG_RE.finditer(pattern):
        closing, name, raw_attrs = m.groups()
        attrs = raw_attrs.strip()
        if closing:
            if attrs:
                errors.append(f"closing tag </{name}> must not have attributes")
            if not stack or stack[-1] != name:
                errors.append(f"mismatched closing tag </{name}>")
            else:
                stack.pop()
            tags[("close", name)] += 1
        else:
            if name == "docs" and attrs:
                pm = DOCS_PATH_RE.match(attrs)
                if not pm:
                    errors.append(f"invalid <docs> attribute: {attrs!r}")
                else:
                    path_val = pm.group(1) if pm.group(1) is not None else pm.group(2)
                    tags[("docs_path", path_val)] += 1
            elif attrs:
                errors.append(f"unexpected attributes on <{name}>: {attrs!r}")
            stack.append(name)
            tags[("open", name)] += 1
    if stack:
        errors.append(f"unclosed tag(s): {', '.join(f'<{t}>' for t in stack)}")
    return tags, errors


def validate_entry(
    key: str,
    locale: str,
    value: str,
    en_value: str,
    en_features: PatternFeatures | None = None,
    en_tags: Counter[tuple[str, str]] | None = None,
) -> list[str]:
    """Validates a single translated key against English source invariants."""
    errors: list[str] = []
    if en_value.strip() and not value.strip():
        return ["empty translation for non-empty English entry"]

    if en_features is None:
        en_features = analyze_pattern(en_value)
    if en_tags is None:
        en_tags, _ = extract_tags(en_value)

    loc_features = analyze_pattern(value)
    for err in loc_features.syntax_errors:
        errors.append(f"syntax: {err}")

    en_all_vars = en_features.interpolated_vars | en_features.selector_vars
    loc_all_vars = loc_features.interpolated_vars | loc_features.selector_vars

    # No unknown variables invented in translation
    extra_vars = sorted(loc_all_vars - en_all_vars)
    if extra_vars:
        errors.append(f"unknown variable(s): {', '.join('$' + v for v in extra_vars)}")

    # Every literally interpolated variable in en must also be present in translation
    missing_interp = sorted(en_features.interpolated_vars - loc_all_vars)
    if missing_interp:
        errors.append(f"missing interpolated variable(s): {', '.join('$' + v for v in missing_interp)}")

    # For plural-inflected locales, require selector-only vars unless non-plural-inflected
    if not locale.lower().startswith(PLURAL_NO_INFLECTION_PREFIXES):
        missing_sel = sorted(en_features.selector_vars - loc_all_vars)
        if missing_sel:
            errors.append(f"missing plural selector variable(s): {', '.join('$' + v for v in missing_sel)}")

    # Terms: every term used in en must appear in translation; no unknown terms
    missing_terms = sorted(en_features.terms - loc_features.terms)
    if missing_terms:
        errors.append(f"missing brand/term ref(s): {', '.join(missing_terms)}")
    extra_terms = sorted(t for t in (loc_features.terms - en_features.terms) if t not in BRAND_TERM_KEYS)
    if extra_terms:
        errors.append(f"unknown term ref(s): {', '.join(extra_terms)}")

    # Message references
    if en_features.msg_refs != loc_features.msg_refs:
        missing_refs = sorted(en_features.msg_refs - loc_features.msg_refs)
        extra_refs = sorted(loc_features.msg_refs - en_features.msg_refs)
        if missing_refs:
            errors.append(f"missing message ref(s): {', '.join(missing_refs)}")
        if extra_refs:
            errors.append(f"unexpected message ref(s): {', '.join(extra_refs)}")

    # Tags
    loc_tags, tag_errs = extract_tags(value)
    for err in tag_errs:
        errors.append(f"markup: {err}")
    if en_tags != loc_tags:
        errors.append(f"markup tags mismatch (expected {dict(en_tags)}, got {dict(loc_tags)})")

    # Brand leak checks
    if not key.startswith("-"):
        for label, rx in BRAND_LEAK_PATTERNS:
            if rx.search(value):
                errors.append(f"hardcoded brand string {label!r} (must use Fluent term)")

    if "-app-name" in en_features.terms and "SlimeVR" not in en_value and re.search(r"slimevr", value, re.I):
        errors.append("hardcoded 'SlimeVR' where English uses { -app-name }")

    return errors


def load_brand_sources() -> dict[str, str]:
    """Reads single-source-of-truth brand values from nsh.json and dangofbt-host."""
    nsh_data = json.loads((REPO_ROOT / "nsh.json").read_text(encoding="utf-8"))
    app_name = nsh_data["name"]

    steamvr_status_rs = (REPO_ROOT / "crates/dangofbt-host/src/steamvr_status.rs").read_text(encoding="utf-8")
    m_driver = re.search(r'pub const BUNDLED_DRIVER_ID:\s*&str\s*=\s*"([^"]+)"', steamvr_status_rs)
    if not m_driver:
        raise RuntimeError("Could not locate BUNDLED_DRIVER_ID in steamvr_status.rs")

    brand_rs = (REPO_ROOT / "crates/dangofbt-host/src/brand.rs").read_text(encoding="utf-8")
    m_bp = re.search(r'pub const BINDINGS_PROVIDER_NAME:\s*&str\s*=\s*"([^"]+)"', brand_rs)
    if not m_bp:
        raise RuntimeError("Could not locate BINDINGS_PROVIDER_NAME in brand.rs")

    return {
        "-app-name": app_name,
        "-bundled-driver-name": m_driver.group(1),
        "-bindings-provider-name": m_bp.group(1),
    }


def scan_code_keys() -> list[tuple[str, str, int]]:
    """Finds static translation key calls in App.tsx, src/, and ext/dangofbt-native/src/."""
    found: list[tuple[str, str, int]] = []
    ts_files = [REPO_ROOT / "App.tsx"] + sorted((REPO_ROOT / "src").rglob("*.ts")) + sorted((REPO_ROOT / "src").rglob("*.tsx"))
    ts_call_rx = re.compile(
        r"""\b(?:(?:props|store|this)\.)?(?:t|tr|tRich|translate)\(\s*["']([a-zA-Z0-9_.-]+)["']"""
    )
    for path in ts_files:
        if ".test." in path.name or ".harness." in path.name or "fixtures" in path.parts:
            continue
        rel = str(path.relative_to(REPO_ROOT))
        for lineno, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
            for m in ts_call_rx.finditer(line):
                found.append((m.group(1), rel, lineno))

    rs_call_rx = re.compile(r"""i18n\.format(?:_rich)?\(\s*[^,]+,\s*"([a-zA-Z0-9_.-]+)" """)
    for path in sorted((REPO_ROOT / "ext/dangofbt-native/src").rglob("*.rs")):
        rel = str(path.relative_to(REPO_ROOT))
        in_test_mod = False
        for lineno, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
            if "#[cfg(test)]" in line:
                in_test_mod = True
            if in_test_mod:
                continue
            for m in rs_call_rx.finditer(line):
                found.append((m.group(1), rel, lineno))

    return found


def parse_locale_select_keys() -> set[str]:
    text = (REPO_ROOT / "src/components/LocaleSelect.tsx").read_text(encoding="utf-8")
    m = re.search(r"const localeNames:[^=]+=\s*\{(.*?)\};", text, re.S)
    if not m:
        return set()
    body = m.group(1)
    return {
        a or b for a, b in re.findall(r"""(?:"([A-Za-z0-9-]+)"|([A-Za-z0-9-]+))\s*:""", body)
    }


def validate_isl_dir(isl_dir: Path = REPO_ROOT / "packaging" / "windows" / "languages") -> list[str]:
    """Validates UTF-8 BOM, required sections/options, and placeholder parity for bundled .isl files."""
    if not isl_dir.is_dir():
        return []
    files = sorted(isl_dir.glob("*.isl"))
    if not files:
        return []

    errors: list[str] = []
    parsed_files: dict[str, dict[str, dict[str, str]]] = {}

    for path in files:
        raw = path.read_bytes()
        if not raw.startswith(b"\xef\xbb\xbf"):
            errors.append(f"{path.name}: missing required UTF-8 BOM")
            continue
        try:
            text = raw.decode("utf-8-sig")
        except UnicodeDecodeError as exc:
            errors.append(f"{path.name}: invalid UTF-8 ({exc})")
            continue

        sections: dict[str, dict[str, str]] = {}
        current: str | None = None
        for lineno, line in enumerate(text.splitlines(), 1):
            s = line.strip()
            if not s or s.startswith(";"):
                continue
            if s.startswith("[") and s.endswith("]"):
                current = s[1:-1]
                sections.setdefault(current, {})
            elif current is not None and "=" in line:
                k, v = line.split("=", 1)
                sections[current][k] = v
                for m in re.finditer(r"%(.)", v):
                    if m.group(1) not in "123456789n%":
                        errors.append(f"{path.name}:{lineno} [{k}]: invalid Inno Setup escape %{m.group(1)}")
            else:
                errors.append(f"{path.name}:{lineno}: unexpected line outside section: {s!r}")

        for req_sec in ("LangOptions", "Messages", "CustomMessages"):
            if req_sec not in sections:
                errors.append(f"{path.name}: missing [{req_sec}] section")

        lang_opts = sections.get("LangOptions", {})
        if not lang_opts.get("LanguageName", "").strip():
            errors.append(f"{path.name}: missing LanguageName in [LangOptions]")
        if not lang_opts.get("LanguageID", "").strip():
            errors.append(f"{path.name}: missing LanguageID in [LangOptions]")
        if lang_opts.get("LanguageCodePage") != "0":
            errors.append(f"{path.name}: LanguageCodePage must be 0 for UTF-8 BOM .isl")

        parsed_files[path.name] = sections

    if len(parsed_files) >= 2:
        ref_name = sorted(parsed_files)[0]
        ref = parsed_files[ref_name]
        for sec in ("Messages", "CustomMessages"):
            ref_sec = ref.get(sec, {})
            for fname, sec_map in sorted(parsed_files.items()):
                if fname == ref_name:
                    continue
                cur_sec = sec_map.get(sec, {})
                missing = sorted(set(ref_sec) - set(cur_sec))
                extra = sorted(set(cur_sec) - set(ref_sec))
                if missing:
                    errors.append(f"{fname}: missing [{sec}] keys vs {ref_name}: {missing[:5]}")
                if extra:
                    errors.append(f"{fname}: extra [{sec}] keys vs {ref_name}: {extra[:5]}")
                for k, rv in ref_sec.items():
                    if k not in cur_sec:
                        continue
                    cv = cur_sec[k]
                    if bool(rv.strip()) != bool(cv.strip()):
                        errors.append(f"{fname} [{k}]: empty mismatch vs {ref_name}")
                        continue
                    if Counter(re.findall(r"%[1-9]", rv)) != Counter(re.findall(r"%[1-9]", cv)):
                        errors.append(f"{fname} [{k}]: placeholder mismatch vs {ref_name}")
                    if ("%n" in rv) != ("%n" in cv):
                        errors.append(f"{fname} [{k}]: %n line-break marker mismatch vs {ref_name}")

    return errors


def list_locale_dirs(i18n_dir: Path = I18N_DIR) -> list[str]:
    return sorted(d.name for d in i18n_dir.iterdir() if d.is_dir() and (d / CATALOG_NAME).is_file())


def check_all(
    locales_filter: list[str] | None = None,
    strict: bool = False,
) -> tuple[int, dict[str, Any]]:
    en_path = I18N_DIR / "en" / CATALOG_NAME
    en_patterns, en_order = parse_ftl_file(en_path)
    en_msg_keys = [k for k in en_order if not k.startswith("-")]
    en_msg_set = set(en_msg_keys)

    en_features = {k: analyze_pattern(en_patterns[k]) for k in en_order}
    en_tags = {k: extract_tags(en_patterns[k])[0] for k in en_order}

    global_errors: list[str] = []

    # 1. Brand single-source-of-truth check
    expected_brands = load_brand_sources()
    for term_key, expected_val in expected_brands.items():
        actual_val = en_patterns.get(term_key)
        if actual_val != expected_val:
            global_errors.append(
                f"en/translation.ftl {term_key}={actual_val!r} does not match source-of-truth {expected_val!r}"
            )

    # 2. Check English catalog syntax itself
    for k in en_order:
        errs = en_features[k].syntax_errors
        if errs:
            global_errors.append(f"en [{k}]: {'; '.join(errs)}")
        _, tag_errs = extract_tags(en_patterns[k])
        if tag_errs:
            global_errors.append(f"en [{k}] tags: {'; '.join(tag_errs)}")
        for label, rx in BRAND_LEAK_PATTERNS:
            if not k.startswith("-") and rx.search(en_patterns[k]):
                global_errors.append(f"en [{k}]: hardcoded brand {label!r} (use Fluent term)")

    # 3. Code key integrity check
    for called_key, rel, lineno in scan_code_keys():
        if called_key not in en_patterns:
            global_errors.append(f"code key missing in en: {called_key} ({rel}:{lineno})")

    # 4. LocaleSelect registry parity
    disk_locales = list_locale_dirs()
    ui_locales = parse_locale_select_keys()
    if set(disk_locales) != ui_locales:
        only_disk = sorted(set(disk_locales) - ui_locales)
        only_ui = sorted(ui_locales - set(disk_locales))
        global_errors.append(f"LocaleSelect mismatch: only_on_disk={only_disk}, only_in_ui={only_ui}")

    # 5. Bundled Inno Setup .isl language catalogs
    global_errors.extend(validate_isl_dir())

    target_locales = locales_filter if locales_filter else disk_locales
    locale_reports: dict[str, dict[str, Any]] = {}

    for loc in target_locales:
        ftl_path = I18N_DIR / loc / CATALOG_NAME
        if not ftl_path.is_file():
            global_errors.append(f"unknown locale: {loc}")
            continue
        loc_patterns, loc_order = parse_ftl_file(ftl_path)
        loc_msg_keys = [k for k in loc_order if not k.startswith("-")]
        loc_msg_set = set(loc_msg_keys)

        missing = [k for k in en_msg_keys if k not in loc_msg_set]
        extra = [k for k in loc_msg_keys if k not in en_msg_set]
        entry_errors: list[tuple[str, list[str]]] = []

        for k in loc_order:
            if k not in en_patterns:
                continue
            if loc == "en":
                continue
            errs = validate_entry(
                k,
                loc,
                loc_patterns[k],
                en_patterns[k],
                en_features=en_features[k],
                en_tags=en_tags[k],
            )
            if errs:
                entry_errors.append((k, errs))

        locale_reports[loc] = {
            "total": len(loc_msg_set),
            "en_total": len(en_msg_set),
            "missing": missing,
            "extra": extra,
            "entry_errors": entry_errors,
        }

    has_failures = bool(global_errors) or any(
        r["entry_errors"] or (strict and (r["missing"] or r["extra"]))
        for r in locale_reports.values()
    )
    return (1 if has_failures else 0), {
        "global_errors": global_errors,
        "locales": locale_reports,
        "en_total": len(en_msg_set),
    }


def load_allowlist(path: Path = ALLOWLIST_PATH) -> tuple[set[str], list[re.Pattern[str]]]:
    if not path.is_file():
        return set(), []
    data = json.loads(path.read_text(encoding="utf-8"))
    exact = set(data.get("exact_strings", []))
    patterns = [re.compile(p) for p in data.get("patterns", [])]
    return exact, patterns


def is_allowlisted(text: str, exact: set[str], patterns: list[re.Pattern[str]]) -> bool:
    s = text.strip()
    if s in exact:
        return True
    return any(p.match(s) for p in patterns)


def scan_hardcoded(
    root: Path = REPO_ROOT,
    allowlist_path: Path = ALLOWLIST_PATH,
) -> list[tuple[str, int, str]]:
    """Scans App.tsx and src/ (excluding tests/fixtures) for hardcoded visible UI text."""
    exact, allow_patterns = load_allowlist(allowlist_path)
    files = [root / "App.tsx"] + sorted((root / "src").rglob("*.ts")) + sorted((root / "src").rglob("*.tsx"))
    files = [
        f
        for f in files
        if ".test." not in f.name and ".harness." not in f.name and "fixtures" not in f.parts
    ]

    jsx_prop_rx = re.compile(
        r"""\b(title|label|description|placeholder|accessibilityLabel|subtitle|helperText|confirmLabel|cancelLabel|emptyLabel|emptyTitle|emptyDescription)\s*=\s*"([^"]*[A-Za-z\u4e00-\u9fff]{2,}[^"]*)" """.rstrip()
    )
    text_tag_rx = re.compile(r"<Text\b[^>]*>([^<{}]+)</Text>", re.S)
    obj_prop_rx = re.compile(
        r"""\b(title|label|description|placeholder|accessibilityLabel|subtitle|helperText|confirmLabel|cancelLabel|emptyLabel)\s*:\s*"([^"\n]*[A-Za-z\u4e00-\u9fff]{2,}[^"\n]*)" """.rstrip()
    )
    i18n_key_literal_rx = re.compile(r"^[a-z][a-z0-9_]*(?:-[A-Za-z0-9_.-]+)?$")

    findings: list[tuple[str, int, str]] = []
    for path in files:
        content = path.read_text(encoding="utf-8")
        rel = str(path.relative_to(root))

        for m in text_tag_rx.finditer(content):
            s = " ".join(m.group(1).split())
            if not re.search(r"[A-Za-z\u4e00-\u9fff]{2,}", s):
                continue
            if is_allowlisted(s, exact, allow_patterns):
                continue
            lineno = content.count("\n", 0, m.start()) + 1
            findings.append((rel, lineno, f"<Text>{s}</Text>"))

        for lineno, line in enumerate(content.splitlines(), 1):
            stripped = line.strip()
            if stripped.startswith("//") or stripped.startswith("*"):
                continue
            for m in jsx_prop_rx.finditer(line):
                prop, val = m.group(1), m.group(2)
                if is_allowlisted(val, exact, allow_patterns):
                    continue
                findings.append((rel, lineno, f'{prop}="{val}"'))
            for m in obj_prop_rx.finditer(line):
                prop, val = m.group(1), m.group(2)
                if i18n_key_literal_rx.match(val) or val.startswith(("http://", "https://", "/")):
                    continue
                if re.search(r'\bkey:\s*"[a-z][a-z0-9_.-]+"', line):
                    continue
                if is_allowlisted(val, exact, allow_patterns):
                    continue
                findings.append((rel, lineno, f'{prop}: "{val}"'))

    return findings


def build_entry_metadata(key: str, en_val: str, zh_val: str | None) -> dict[str, Any]:
    feats = analyze_pattern(en_val)
    tags, _ = extract_tags(en_val)
    entry: dict[str, Any] = {
        "key": key,
        "en": en_val,
    }
    if zh_val is not None:
        entry["zh_hans"] = zh_val
    if feats.interpolated_vars:
        entry["required_vars"] = sorted(feats.interpolated_vars)
    if feats.selector_vars:
        entry["selector_vars"] = sorted(feats.selector_vars)
    if feats.terms:
        entry["required_terms"] = sorted(feats.terms)
    if feats.msg_refs:
        entry["required_refs"] = sorted(feats.msg_refs)
    if tags:
        entry["required_tags"] = sorted({k[1] for k in tags if k[0] == "open"})
        docs_paths = [k[1] for k in tags if k[0] == "docs_path"]
        if docs_paths:
            entry["required_docs_paths"] = docs_paths
    return entry


def cmd_export_template(args: argparse.Namespace) -> int:
    en_path = I18N_DIR / "en" / CATALOG_NAME
    en_patterns, en_order = parse_ftl_file(en_path)
    zh_patterns, _ = parse_ftl_file(I18N_DIR / "zh-Hans" / CATALOG_NAME)
    template = parse_en_template(en_path.read_text(encoding="utf-8"))
    en_msg_keys = [k for k in en_order if not k.startswith("-")]

    target_locales = (
        [l for l in list_locale_dirs() if l != "en"]
        if args.locale == "all"
        else [args.locale]
    )
    out_dir = Path(args.out)
    out_dir.mkdir(parents=True, exist_ok=True)

    for loc in target_locales:
        loc_path = I18N_DIR / loc / CATALOG_NAME
        loc_patterns, _ = parse_ftl_file(loc_path) if loc_path.is_file() else ({}, [])

        selected_keys: list[str] = []
        issues_by_key: dict[str, list[str]] = {}
        for k in en_msg_keys:
            is_missing = k not in loc_patterns
            if args.missing_only and args.issues_only:
                if is_missing:
                    selected_keys.append(k)
                else:
                    errs = validate_entry(k, loc, loc_patterns[k], en_patterns[k])
                    if errs:
                        selected_keys.append(k)
                        issues_by_key[k] = errs
            elif args.missing_only:
                if is_missing:
                    selected_keys.append(k)
            elif args.issues_only:
                if not is_missing:
                    errs = validate_entry(k, loc, loc_patterns[k], en_patterns[k])
                    if errs:
                        selected_keys.append(k)
                        issues_by_key[k] = errs
            else:
                selected_keys.append(k)

        if args.format == "ftl":
            lines: list[str] = [f"# Translation template for {loc} ({len(selected_keys)} keys)"]
            selected_set = set(selected_keys)
            for k in selected_keys:
                meta = build_entry_metadata(k, en_patterns[k], zh_patterns.get(k))
                en_preview = en_patterns[k].replace("\n", "\\n")
                lines.append(f"# EN: {en_preview}")
                if k in issues_by_key:
                    lines.append(f"# ISSUES: {'; '.join(issues_by_key[k])}")
                val = loc_patterns.get(k, "")
                lines.extend(format_ftl_assignment(k, val))
                lines.append("")
            target_file = out_dir / f"{loc}.ftl"
            target_file.write_text("\n".join(lines), encoding="utf-8")
            print(f"Exported {len(selected_keys)} keys -> {target_file}")
        else:
            chunk_size = args.chunk_size if args.chunk_size > 0 else max(len(selected_keys), 1)
            entries = []
            for k in selected_keys:
                meta = build_entry_metadata(k, en_patterns[k], zh_patterns.get(k))
                if k in loc_patterns:
                    meta["current"] = loc_patterns[k]
                if k in issues_by_key:
                    meta["issues"] = issues_by_key[k]
                entries.append(meta)

            if not entries:
                print(f"Exported 0 keys for {loc} (nothing to export)")
                continue

            chunks = [entries[i : i + chunk_size] for i in range(0, len(entries), chunk_size)]
            for idx, chunk in enumerate(chunks, 1):
                target_file = out_dir / f"{loc}_chunk_{idx:02d}.json"
                payload = {
                    "locale": loc,
                    "chunk": idx,
                    "total_chunks": len(chunks),
                    "entries": chunk,
                }
                target_file.write_text(
                    json.dumps(payload, ensure_ascii=False, indent=2) + "\n",
                    encoding="utf-8",
                )
            print(f"Exported {len(entries)} keys in {len(chunks)} chunk(s) -> {out_dir}/{loc}_chunk_*.json")

    return 0


def load_translation_updates(source_path: Path) -> dict[str, str]:
    updates: dict[str, str] = {}
    files = sorted(source_path.rglob("*")) if source_path.is_dir() else [source_path]
    for f in files:
        if not f.is_file():
            continue
        if f.suffix == ".ftl":
            parsed, _ = parse_ftl_file(f)
            updates.update(parsed)
        elif f.suffix == ".json":
            data = json.loads(f.read_text(encoding="utf-8"))
            if isinstance(data, dict):
                mapping = data.get("translations") if isinstance(data.get("translations"), dict) else data
                for k, v in mapping.items():
                    if isinstance(k, str) and isinstance(v, str):
                        norm = normalize_pattern(v)
                        if norm:
                            updates[k] = norm
    return updates


def cmd_sync(args: argparse.Namespace) -> int:
    en_path = I18N_DIR / "en" / CATALOG_NAME
    en_text = en_path.read_text(encoding="utf-8")
    en_patterns, en_order = parse_ftl_file(en_path)
    template = parse_en_template(en_text)

    if args.sync_brand_terms:
        expected_brands = load_brand_sources()
        changed = False
        for term_key, expected_val in expected_brands.items():
            if en_patterns.get(term_key) != expected_val:
                en_patterns[term_key] = expected_val
                changed = True
        if changed:
            new_en = serialize_catalog(template, en_patterns, include_terms=True)
            if not args.dry_run:
                en_path.write_text(new_en, encoding="utf-8")
            print("Synced brand terms in en/translation.ftl")

    if args.locale is None:
        return 0

    target_locales = (
        [l for l in list_locale_dirs() if l != "en"]
        if args.locale == "all"
        else [args.locale]
    )

    for loc in target_locales:
        if loc == "en":
            raise SystemExit("Use --sync-brand-terms for en; do not overwrite en via locale sync")
        loc_path = I18N_DIR / loc / CATALOG_NAME
        if loc_path.is_file():
            loc_source = loc_path.read_text(encoding="utf-8")
            loc_patterns, _ = parse_ftl_text(loc_source)
            empty_stubs = parse_ftl_empty_stubs(loc_source)
        else:
            loc_patterns = {}
            empty_stubs = set()

        if args.from_path:
            from_p = Path(args.from_path)
            updates = load_translation_updates(from_p)
            validation_failures: list[str] = []
            for k, v in updates.items():
                if k.startswith("-"):
                    continue
                if k not in en_patterns:
                    if not args.prune_extra:
                        loc_patterns[k] = v
                    continue
                errs = validate_entry(k, loc, v, en_patterns[k])
                if errs:
                    validation_failures.append(f"  {k}: {'; '.join(errs)}")
                else:
                    loc_patterns[k] = v
            if validation_failures:
                print(f"Validation failed while syncing {loc}:", file=sys.stderr)
                for line in validation_failures[:30]:
                    print(line, file=sys.stderr)
                return 1

        empty_stubs -= set(loc_patterns)

        if args.add_missing_stubs:
            for k in en_order:
                if not k.startswith("-") and k not in loc_patterns:
                    empty_stubs.add(k)

        if args.prune_extra:
            loc_patterns = {k: v for k, v in loc_patterns.items() if k in en_patterns and not k.startswith("-")}
            empty_stubs = {k for k in empty_stubs if k in en_patterns and not k.startswith("-")}

        new_text = serialize_catalog(
            template,
            loc_patterns,
            include_terms=False,
            empty_stubs=empty_stubs,
        )
        # Verify round-trip parse fidelity before writing
        roundtrip, _ = parse_ftl_text(new_text)
        roundtrip_stubs = parse_ftl_empty_stubs(new_text)
        expected_keys = {k: v for k, v in loc_patterns.items() if k in en_patterns and not k.startswith("-")}
        expected_stubs = {
            k for k in empty_stubs if k in en_patterns and not k.startswith("-") and k not in expected_keys
        }
        if roundtrip != expected_keys or roundtrip_stubs != expected_stubs:
            diff_missing = set(expected_keys) - set(roundtrip)
            diff_val = [k for k in expected_keys if roundtrip.get(k) != expected_keys[k]]
            diff_stubs = expected_stubs ^ roundtrip_stubs
            raise RuntimeError(
                f"Serialization round-trip mismatch for {loc}: missing={diff_missing}, changed={diff_val}, stubs={diff_stubs}"
            )

        if not args.dry_run:
            loc_path.parent.mkdir(parents=True, exist_ok=True)
            loc_path.write_text(new_text, encoding="utf-8")
        en_msg_total = len([k for k in en_order if not k.startswith("-")])
        stub_note = f" (+{len(roundtrip_stubs)} empty stubs)" if roundtrip_stubs else ""
        print(f"Synced {loc}: {len(roundtrip)}/{en_msg_total} keys{stub_note}")

    return 0


def cmd_check(args: argparse.Namespace) -> int:
    code, report = check_all(locales_filter=args.locale, strict=args.strict)
    for err in report["global_errors"]:
        print(f"ERROR: {err}", file=sys.stderr)
    for loc, info in sorted(report["locales"].items()):
        problems = []
        if info["missing"] and (args.strict or loc in ("en", "zh-Hans")):
            problems.append(f"missing={len(info['missing'])}")
        if info["extra"] and (args.strict or loc in ("en", "zh-Hans")):
            problems.append(f"extra={len(info['extra'])}")
        if info["entry_errors"]:
            problems.append(f"entry_errors={len(info['entry_errors'])}")
        if problems:
            print(f"[{loc}] {', '.join(problems)}")
            if args.verbose:
                for k in info["missing"][:15]:
                    print(f"  missing: {k}")
                for k in info["extra"][:15]:
                    print(f"  extra: {k}")
            for k, errs in info["entry_errors"][:20]:
                print(f"  {k}: {'; '.join(errs)}")
    if code == 0:
        print(
            f"i18n check OK ({len(report['locales'])} locales, {report['en_total']} English message keys)"
        )
    return code


def cmd_scan_hardcoded(args: argparse.Namespace) -> int:
    findings = scan_hardcoded()
    for rel, lineno, snippet in findings:
        print(f"{rel}:{lineno}: {snippet}")
    if findings:
        print(f"Found {len(findings)} hardcoded UI string(s)")
        return 1 if args.strict else 0
    print("scan-hardcoded OK (0 unallowlisted hardcoded UI strings)")
    return 0


def cmd_report(args: argparse.Namespace) -> int:
    _, report = check_all()
    en_total = report["en_total"]
    if args.format == "markdown":
        print("| Locale | Keys | Coverage | Missing | Extra | Validation Errors |")
        print("|---|---:|---:|---:|---:|---:|")
        for loc, info in sorted(report["locales"].items()):
            pct = (info["total"] - len(info["extra"])) / en_total * 100.0 if en_total else 100.0
            print(
                f"| `{loc}` | {info['total']} | {pct:.1f}% | {len(info['missing'])} | {len(info['extra'])} | {len(info['entry_errors'])} |"
            )
    else:
        print(f"English baseline: {en_total} message keys")
        for loc, info in sorted(report["locales"].items()):
            pct = (info["total"] - len(info["extra"])) / en_total * 100.0 if en_total else 100.0
            print(
                f"{loc:10s}: {info['total']:4d}/{en_total} ({pct:5.1f}%)  missing={len(info['missing']):4d}  extra={len(info['extra']):3d}  errors={len(info['entry_errors']):3d}"
            )
    return 0


def build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(description="DangoFBT Fluent i18n helper tool")
    sub = parser.add_subparsers(dest="command", required=True)

    p_check = sub.add_parser("check", help="Validate locale catalogs, placeholders, brands, and code keys")
    p_check.add_argument("--strict", action="store_true", help="Fail if any locale has missing or extra keys")
    p_check.add_argument("--locale", action="append", help="Check specific locale(s) only")
    p_check.add_argument("-v", "--verbose", action="store_true", help="Print sample missing/extra keys")

    p_scan = sub.add_parser("scan-hardcoded", help="Scan TSX/TS UI sources for unlocalized strings")
    p_scan.add_argument("--strict", action="store_true", help="Exit non-zero if any unallowlisted string is found")

    p_exp = sub.add_parser("export-template", help="Export missing or broken keys as .ftl or chunked .json")
    p_exp.add_argument("--locale", required=True, help="Target locale code or 'all'")
    p_exp.add_argument("--missing-only", action="store_true", help="Export only keys absent from target locale")
    p_exp.add_argument("--issues-only", action="store_true", help="Export existing keys failing validation")
    p_exp.add_argument("--format", choices=("ftl", "json"), default="json")
    p_exp.add_argument("--chunk-size", type=int, default=180, help="JSON entries per file (0 = single file)")
    p_exp.add_argument("--out", required=True, help="Output directory")

    p_sync = sub.add_parser("sync", help="Merge translations, canonicalize order, prune stale keys, or sync brand terms")
    p_sync.add_argument("--locale", help="Target locale code or 'all'")
    p_sync.add_argument("--from", dest="from_path", help="JSON or FTL file/directory of translations to merge")
    p_sync.add_argument("--prune-extra", action="store_true", help="Remove keys not present in English")
    p_sync.add_argument("--add-missing-stubs", action="store_true", help="Add empty placeholder stubs (key =) for missing keys awaiting translation")
    p_sync.add_argument("--sync-brand-terms", action="store_true", help="Sync -app-name/-bundled-driver-name/-bindings-provider-name in en/translation.ftl")
    p_sync.add_argument("--dry-run", action="store_true")

    p_rep = sub.add_parser("report", help="Print per-locale coverage and error summary")
    p_rep.add_argument("--format", choices=("text", "markdown"), default="text")

    return parser


def main(argv: list[str] | None = None) -> int:
    parser = build_parser()
    args = parser.parse_args(argv)
    if args.command == "check":
        return cmd_check(args)
    if args.command == "scan-hardcoded":
        return cmd_scan_hardcoded(args)
    if args.command == "export-template":
        return cmd_export_template(args)
    if args.command == "sync":
        return cmd_sync(args)
    if args.command == "report":
        return cmd_report(args)
    return 2


if __name__ == "__main__":
    raise SystemExit(main())

