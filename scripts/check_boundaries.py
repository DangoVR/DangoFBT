#!/usr/bin/env python3
"""Enforce architectural and UI boundaries across TSX and Rust sources."""

from __future__ import annotations

import argparse
import posixpath
import re
import sys
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parent.parent

RAW_HEX_RE = re.compile(r"""(?<![A-Za-z0-9_&#])#(?:[0-9a-fA-F]{3}|[0-9a-fA-F]{4}|[0-9a-fA-F]{6}|[0-9a-fA-F]{8})\b""")
NSH_BASE_IMPORT_RE = re.compile(r"""from\s+["']nsh/base(?:/[^"']*)?["']""")
UI_FORBIDDEN_NATIVE_MODULE_RE = re.compile(
    r"""^dangofbt-(?:native|[A-Za-z0-9_-]+-nshm)(?:/.*)?$"""
)
_TS_REGEX_PREFIX_PUNCT = frozenset({
    "(", "[", "{", ",", ";", ":", "=", "=>", "!", "?", "&", "|", "^", "~", "+", "-", "*", "%",
})
_TS_REGEX_PREFIX_KEYWORDS = frozenset({
    "return", "case", "throw", "in", "of", "typeof", "void", "delete", "await", "yield", "new", "else", "do",
})
SIBLING_PAGE_INTERNAL_RE = re.compile(r"""from\s+["']\.\./([a-zA-Z0-9_-]+)/([^"']+)["']""")
REACT_HOOK_RE = re.compile(r"""\b(?:useState|useEffect|useMemo|useCallback|useRef)\s*\(""")
BROWSER_DOM_RE = re.compile(r"""(?<![.\w])(?:document|window)\.""")
PROP_DESTRUCTURE_RE = re.compile(r"""\bfunction\s+[A-Z][A-Za-z0-9_]*\s*\(\s*\{""")
RUST_GLOB_REEXPORT_RE = re.compile(r"""^\s*pub(?:\s*\([^)]*\))?\s+use\s+[^;]*::\*\s*;""")
SANS_IO_FORBIDDEN_RE = re.compile(
    r"""\bstd::(?:fs\b|net::(?:TcpListener|TcpStream|UdpSocket)\b|process::Command\b)"""
)

UI_FORBIDDEN_APP_LAYERS = frozenset({
    "store",
    "pages",
    "desktop",
    "app",
    "bridge",
    "components",
})
TS_EXTENSIONS = (".ts", ".tsx", ".mts", ".cts", ".js", ".jsx", ".mjs", ".cjs")
TS_SOURCE_SUFFIXES = frozenset({".ts", ".tsx", ".mts", ".cts"})
TS_DECLARATION_SUFFIXES = (".d.ts", ".d.mts", ".d.cts")

SANS_IO_CRATES = (
    "dangofbt-domain",
    "dangofbt-solver",
    "dangofbt-engine",
    "dangofbt-protocol",
)


def _strip_ts_extension(segment: str) -> str:
    for ext in TS_EXTENSIONS:
        if segment.endswith(ext):
            return segment[: -len(ext)]
    return segment


def classify_forbidden_ui_import(specifier: str, rel: Path) -> str | None:
    normalized = specifier.replace("\\", "/")
    if UI_FORBIDDEN_NATIVE_MODULE_RE.match(normalized):
        return f"native module '{specifier}'"

    resolved: str | None = None
    if normalized.startswith("."):
        resolved = posixpath.normpath(posixpath.join(rel.parent.as_posix(), normalized))
    elif normalized.startswith("src/"):
        resolved = posixpath.normpath(normalized)

    if resolved is None:
        return None

    parts = resolved.split("/")
    if len(parts) == 1 and _strip_ts_extension(parts[0]) == "App":
        return f"app entry '{specifier}'"
    if len(parts) >= 2 and parts[0] == "src":
        layer = _strip_ts_extension(parts[1]) if len(parts) == 2 else parts[1]
        if layer in UI_FORBIDDEN_APP_LAYERS:
            return f"app layer 'src/{layer}' via '{specifier}'"
    return None


def classify_forbidden_extension_import(specifier: str, rel: Path) -> str | None:
    normalized = specifier.replace("\\", "/")
    if UI_FORBIDDEN_NATIVE_MODULE_RE.match(normalized):
        return f"native module '{specifier}'"

    if normalized == "App" or _strip_ts_extension(normalized) == "App":
        return f"app entry '{specifier}'"
    if normalized == "src" or normalized.startswith("src/"):
        return f"host source '{specifier}'"

    if normalized.startswith("."):
        resolved = posixpath.normpath(posixpath.join(rel.parent.as_posix(), normalized))
        parts = resolved.split("/")
        if parts[0] == "src":
            return f"host source '{specifier}'"
        if len(parts) == 1 and _strip_ts_extension(parts[0]) == "App":
            return f"app entry '{specifier}'"
        if len(rel.parts) >= 2 and rel.parts[0] == "extensions":
            ext_root = f"extensions/{rel.parts[1]}"
            if resolved != ext_root and not resolved.startswith(ext_root + "/"):
                return f"path outside extension root '{specifier}' (resolves to '{resolved}')"
    return None


def is_test_ts_file(path: Path) -> bool:
    name = path.name
    return ".test." in name or ".spec." in name


def strip_ts_comments(line: str, in_block_comment: bool) -> tuple[str, bool]:
    out: list[str] = []
    in_single = False
    in_double = False
    in_tick = False
    escaped = False
    idx = 0
    length = len(line)
    while idx < length:
        if in_block_comment:
            end = line.find("*/", idx)
            if end == -1:
                break
            in_block_comment = False
            out.append(" ")
            idx = end + 2
            continue
        ch = line[idx]
        if escaped:
            out.append(ch)
            escaped = False
            idx += 1
            continue
        if ch == "\\" and (in_single or in_double or in_tick):
            out.append(ch)
            escaped = True
            idx += 1
            continue
        if ch == "'" and not in_double and not in_tick:
            in_single = not in_single
        elif ch == '"' and not in_single and not in_tick:
            in_double = not in_double
        elif ch == "`" and not in_single and not in_double:
            in_tick = not in_tick
        elif ch == "/" and not in_single and not in_double and not in_tick:
            if idx + 1 < length and line[idx + 1] == "/":
                break
            if idx + 1 < length and line[idx + 1] == "*":
                in_block_comment = True
                idx += 2
                continue
        out.append(ch)
        idx += 1
    return "".join(out), in_block_comment


def _tokenize_ts(source: str, *, is_tsx: bool = False) -> list[tuple[str, str, int]]:
    """Tokenize TypeScript/TSX source for import/export/require scanning.

    Skips line/block comments, string literals, template literal text, regex literals,
    and JSX element text while preserving exact 1-based line numbers for every emitted token.
    """
    text = source.replace("\r\n", "\n").replace("\r", "\n")
    tokens: list[tuple[str, str, int]] = []
    # Each entry tracks brace nesting inside a sub-context: ("template", depth) or ("jsx_expr", depth).
    brace_stack: list[tuple[str, int]] = []
    # Stack of active JSX elements; entries are ("jsx_children", tag_name) or ("jsx_tag", tag_name).
    jsx_stack: list[tuple[str, str]] = []
    idx = 0
    line = 1
    length = len(text)

    def scan_template(start_idx: int, start_line: int, is_continuation: bool) -> tuple[int, int]:
        pos = start_idx
        cur_line = start_line
        chars: list[str] = []
        while pos < length:
            ch = text[pos]
            if ch == "\\":
                if pos + 1 < length:
                    nxt = text[pos + 1]
                    if nxt == "\n":
                        cur_line += 1
                    elif nxt in ("\\", "`"):
                        chars.append(nxt)
                    else:
                        chars.append("\\")
                        chars.append(nxt)
                    pos += 2
                else:
                    pos += 1
                continue
            if ch == "`":
                if is_continuation:
                    tokens.append(("TEMPLATE_TAIL", "", start_line))
                else:
                    tokens.append(("TEMPLATE_LITERAL", "".join(chars), start_line))
                return pos + 1, cur_line
            if ch == "$" and pos + 1 < length and text[pos + 1] == "{":
                tokens.append(("TEMPLATE_MIDDLE" if is_continuation else "TEMPLATE_HEAD", "", start_line))
                brace_stack.append(("template", 0))
                return pos + 2, cur_line
            if ch == "\n":
                cur_line += 1
            chars.append(ch)
            pos += 1
        return pos, cur_line

    def try_scan_jsx_open_tag(start_idx: int) -> tuple[int, str] | None:
        """If `text[start_idx]` starts a JSX opening tag or fragment, return `(next_idx, tag_name)`."""
        if start_idx + 1 >= length or text[start_idx] != "<":
            return None
        nxt = text[start_idx + 1]
        if nxt == ">":
            return start_idx + 2, ""
        if not (nxt.isalpha() or nxt in ("_", "$")):
            return None
        pos = start_idx + 2
        while pos < length and (text[pos].isalnum() or text[pos] in ("_", "$", ".", "-")):
            pos += 1
        tag_name = text[start_idx + 1 : pos]
        if pos < length and text[pos] in (" ", "\t", "\n", "\f", "\v", "/", ">"):
            return pos, tag_name
        return None

    def try_scan_jsx_close_tag(start_idx: int) -> tuple[int, int] | None:
        """If `text[start_idx:]` is `</...>` (or `</>`), return `(next_idx, newlines)`."""
        if start_idx + 2 >= length or text[start_idx : start_idx + 2] != "</":
            return None
        pos = start_idx + 2
        newlines = 0
        while pos < length and text[pos] != ">":
            if text[pos] == "\n":
                newlines += 1
            pos += 1
        if pos < length and text[pos] == ">":
            return pos + 1, newlines
        return None

    while idx < length:
        if is_tsx and jsx_stack and jsx_stack[-1][0] == "jsx_children":
            ch = text[idx]
            if ch == "\n":
                line += 1
                idx += 1
                continue
            if ch == "{":
                brace_stack.append(("jsx_expr", 0))
                jsx_stack.append(("jsx_expr_pause", ""))
                tokens.append(("PUNCT", "{", line))
                idx += 1
                continue
            if ch == "<":
                close_res = try_scan_jsx_close_tag(idx)
                if close_res is not None:
                    next_idx, added_lines = close_res
                    line += added_lines
                    idx = next_idx
                    jsx_stack.pop()
                    tokens.append(("JSX_CLOSE", ">", line))
                    continue
                open_res = try_scan_jsx_open_tag(idx)
                if open_res is not None:
                    next_idx, tag_name = open_res
                    idx = next_idx
                    if tag_name == "":
                        jsx_stack.append(("jsx_children", ""))
                    else:
                        jsx_stack.append(("jsx_tag", tag_name))
                    continue
            idx += 1
            continue

        ch = text[idx]

        if ch in " \t\f\v":
            idx += 1
            continue
        if ch == "\n":
            line += 1
            idx += 1
            continue

        if is_tsx and jsx_stack and jsx_stack[-1][0] == "jsx_tag":
            if ch == "/" and idx + 1 < length and text[idx + 1] == ">":
                jsx_stack.pop()
                tokens.append(("JSX_CLOSE", "/>", line))
                idx += 2
                continue
            if ch == ">":
                _, tag_name = jsx_stack.pop()
                jsx_stack.append(("jsx_children", tag_name))
                idx += 1
                continue
            if ch == "{":
                brace_stack.append(("jsx_expr", 0))
                jsx_stack.append(("jsx_expr_pause", ""))
                tokens.append(("PUNCT", "{", line))
                idx += 1
                continue

        if ch == "/":
            if idx + 1 < length and text[idx + 1] == "/":
                end = text.find("\n", idx + 2)
                if end == -1:
                    break
                idx = end
                continue
            if idx + 1 < length and text[idx + 1] == "*":
                end = text.find("*/", idx + 2)
                if end == -1:
                    line += text.count("\n", idx + 2)
                    break
                line += text.count("\n", idx + 2, end)
                idx = end + 2
                continue
            prev = tokens[-1] if tokens else None
            can_start_regex = (
                prev is None
                or prev[0] in ("TEMPLATE_HEAD", "TEMPLATE_MIDDLE")
                or (prev[0] == "PUNCT" and prev[1] in _TS_REGEX_PREFIX_PUNCT)
                or (prev[0] == "IDENT" and prev[1] in _TS_REGEX_PREFIX_KEYWORDS)
            )
            if can_start_regex:
                pos = idx + 1
                in_class = False
                closed = False
                while pos < length and text[pos] != "\n":
                    rc = text[pos]
                    if rc == "\\":
                        if pos + 1 < length and text[pos + 1] != "\n":
                            pos += 2
                            continue
                        break
                    if rc == "[":
                        in_class = True
                    elif rc == "]":
                        in_class = False
                    elif rc == "/" and not in_class:
                        pos += 1
                        while pos < length and text[pos].isalpha():
                            pos += 1
                        closed = True
                        break
                    pos += 1
                if closed:
                    tokens.append(("REGEX", text[idx:pos], line))
                    idx = pos
                    continue
            tokens.append(("PUNCT", "/", line))
            idx += 1
            continue

        if is_tsx and ch == "<":
            prev = tokens[-1] if tokens else None
            can_start_jsx = (
                prev is None
                or prev[0] in ("TEMPLATE_HEAD", "TEMPLATE_MIDDLE")
                or (prev[0] == "PUNCT" and prev[1] in _TS_REGEX_PREFIX_PUNCT)
                or (prev[0] == "IDENT" and prev[1] in _TS_REGEX_PREFIX_KEYWORDS)
            )
            if can_start_jsx:
                open_res = try_scan_jsx_open_tag(idx)
                if open_res is not None:
                    next_idx, tag_name = open_res
                    idx = next_idx
                    if tag_name == "":
                        jsx_stack.append(("jsx_children", ""))
                    else:
                        jsx_stack.append(("jsx_tag", tag_name))
                    continue

        if ch in ("'", '"'):
            quote = ch
            start_line = line
            idx += 1
            chars: list[str] = []
            while idx < length:
                sc = text[idx]
                if sc == "\\":
                    if idx + 1 < length:
                        nxt = text[idx + 1]
                        if nxt == "\n":
                            line += 1
                        elif nxt in ("\\", quote):
                            chars.append(nxt)
                        else:
                            chars.append("\\")
                            chars.append(nxt)
                        idx += 2
                        continue
                    idx += 1
                    break
                if sc == quote:
                    idx += 1
                    break
                if sc == "\n":
                    break
                chars.append(sc)
                idx += 1
            tokens.append(("STRING", "".join(chars), start_line))
            continue

        if ch == "`":
            idx, line = scan_template(idx + 1, line, is_continuation=False)
            continue

        if ch == "{":
            if brace_stack:
                ctx_kind, depth = brace_stack[-1]
                brace_stack[-1] = (ctx_kind, depth + 1)
            tokens.append(("PUNCT", "{", line))
            idx += 1
            continue
        if ch == "}":
            if brace_stack:
                ctx_kind, depth = brace_stack[-1]
                if depth == 0:
                    brace_stack.pop()
                    if ctx_kind == "template":
                        idx, line = scan_template(idx + 1, line, is_continuation=True)
                        continue
                    if ctx_kind == "jsx_expr" and jsx_stack and jsx_stack[-1][0] == "jsx_expr_pause":
                        jsx_stack.pop()
                        tokens.append(("PUNCT", "}", line))
                        idx += 1
                        continue
                else:
                    brace_stack[-1] = (ctx_kind, depth - 1)
            tokens.append(("PUNCT", "}", line))
            idx += 1
            continue

        if ch == "=" and idx + 1 < length and text[idx + 1] == ">":
            tokens.append(("PUNCT", "=>", line))
            idx += 2
            continue

        if ch == "." and idx + 2 < length and text[idx + 1] == "." and text[idx + 2] == ".":
            tokens.append(("PUNCT", "...", line))
            idx += 3
            continue

        if (
            ch == "?"
            and idx + 1 < length
            and text[idx + 1] == "."
            and (idx + 2 >= length or not text[idx + 2].isdigit())
        ):
            tokens.append(("PUNCT", "?.", line))
            idx += 2
            continue

        if ch.isalpha() or ch in ("_", "$"):
            start = idx
            idx += 1
            while idx < length and (text[idx].isalnum() or text[idx] in ("_", "$")):
                idx += 1
            tokens.append(("IDENT", text[start:idx], line))
            continue

        if ch.isdigit():
            start = idx
            idx += 1
            while idx < length and (text[idx].isalnum() or text[idx] == "_"):
                idx += 1
            tokens.append(("NUMBER", text[start:idx], line))
            continue

        tokens.append(("PUNCT", ch, line))
        idx += 1

    return tokens


def _skip_braced(tokens: list[tuple[str, str, int]], start: int) -> int | None:
    if start >= len(tokens) or tokens[start][0] != "PUNCT" or tokens[start][1] != "{":
        return None
    depth = 1
    pos = start + 1
    while pos < len(tokens) and depth > 0:
        kind, value, _ = tokens[pos]
        if kind == "PUNCT" and value == "{":
            depth += 1
        elif kind == "PUNCT" and value == "}":
            depth -= 1
        pos += 1
    return pos if depth == 0 else None


def _is_member_access_prefix(tokens: list[tuple[str, str, int]], idx: int) -> bool:
    if idx == 0:
        return False
    prev_kind, prev_val, _ = tokens[idx - 1]
    return prev_kind == "PUNCT" and prev_val in (".", "?.")


def _match_from_specifier(tokens: list[tuple[str, str, int]], pos: int) -> tuple[int, str, int] | None:
    if (
        pos + 1 < len(tokens)
        and tokens[pos][0] == "IDENT"
        and tokens[pos][1] == "from"
        and tokens[pos + 1][0] == "STRING"
    ):
        return tokens[pos + 1][2], tokens[pos + 1][1], pos + 2
    return None


def _match_namespace_or_named(tokens: list[tuple[str, str, int]], pos: int) -> int | None:
    if pos >= len(tokens):
        return None
    kind, val, _ = tokens[pos]
    if kind == "PUNCT" and val == "{":
        return _skip_braced(tokens, pos)
    if (
        kind == "PUNCT"
        and val == "*"
        and pos + 2 < len(tokens)
        and tokens[pos + 1][0] == "IDENT"
        and tokens[pos + 1][1] == "as"
        and tokens[pos + 2][0] == "IDENT"
    ):
        return pos + 3
    return None


def extract_ts_module_specifiers(source: str, *, is_tsx: bool = False) -> list[tuple[int, str]]:
    """Return `(line, specifier)` pairs for ES imports, re-exports, dynamic `import()`, and `require()`."""
    tokens = _tokenize_ts(source, is_tsx=is_tsx)
    specifiers: list[tuple[int, str]] = []
    i = 0
    n = len(tokens)

    while i < n:
        kind, val, _ = tokens[i]
        if kind != "IDENT" or _is_member_access_prefix(tokens, i):
            i += 1
            continue

        if val == "import":
            if (
                i + 3 < n
                and tokens[i + 1][0] == "PUNCT"
                and tokens[i + 1][1] == "("
                and tokens[i + 2][0] in ("STRING", "TEMPLATE_LITERAL")
                and tokens[i + 3][0] == "PUNCT"
                and tokens[i + 3][1] in (")", ",")
            ):
                specifiers.append((tokens[i + 2][2], tokens[i + 2][1]))
                i += 4
                continue

            if i + 1 < n and tokens[i + 1][0] == "STRING":
                specifiers.append((tokens[i + 1][2], tokens[i + 1][1]))
                i += 2
                continue

            pos = i + 1
            if (
                pos + 1 < n
                and tokens[pos][0] == "IDENT"
                and tokens[pos][1] == "type"
                and (
                    (tokens[pos + 1][0] == "PUNCT" and tokens[pos + 1][1] in ("{", "*"))
                    or (
                        tokens[pos + 1][0] == "IDENT"
                        and not (
                            tokens[pos + 1][1] == "from"
                            and pos + 2 < n
                            and tokens[pos + 2][0] == "STRING"
                        )
                    )
                )
            ):
                pos += 1

            matched: tuple[int, str, int] | None = None
            if pos < n and tokens[pos][0] == "IDENT":
                matched = _match_from_specifier(tokens, pos + 1)
                if matched is None and pos + 1 < n and tokens[pos + 1][0] == "PUNCT" and tokens[pos + 1][1] == ",":
                    after_clause = _match_namespace_or_named(tokens, pos + 2)
                    if after_clause is not None:
                        matched = _match_from_specifier(tokens, after_clause)
            else:
                after_clause = _match_namespace_or_named(tokens, pos)
                if after_clause is not None:
                    matched = _match_from_specifier(tokens, after_clause)

            if matched is not None:
                spec_line, spec_val, next_idx = matched
                specifiers.append((spec_line, spec_val))
                i = next_idx
                continue

        elif val == "export":
            pos = i + 1
            if pos < n and tokens[pos][0] == "IDENT" and tokens[pos][1] == "type":
                pos += 1

            after_clause: int | None = None
            if pos < n and tokens[pos][0] == "PUNCT" and tokens[pos][1] == "*":
                after_clause = pos + 1
                if (
                    after_clause + 1 < n
                    and tokens[after_clause][0] == "IDENT"
                    and tokens[after_clause][1] == "as"
                    and tokens[after_clause + 1][0] in ("IDENT", "STRING")
                ):
                    after_clause += 2
            elif pos < n and tokens[pos][0] == "PUNCT" and tokens[pos][1] == "{":
                after_clause = _skip_braced(tokens, pos)

            if after_clause is not None:
                matched = _match_from_specifier(tokens, after_clause)
                if matched is not None:
                    spec_line, spec_val, next_idx = matched
                    specifiers.append((spec_line, spec_val))
                    i = next_idx
                    continue

        elif val == "require":
            if (
                i + 3 < n
                and tokens[i + 1][0] == "PUNCT"
                and tokens[i + 1][1] == "("
                and tokens[i + 2][0] in ("STRING", "TEMPLATE_LITERAL")
                and tokens[i + 3][0] == "PUNCT"
                and (
                    tokens[i + 3][1] == ")"
                    or (
                        tokens[i + 3][1] == ","
                        and i + 4 < n
                        and tokens[i + 4][0] == "PUNCT"
                        and tokens[i + 4][1] == ")"
                    )
                )
            ):
                specifiers.append((tokens[i + 2][2], tokens[i + 2][1]))
                i += 5 if tokens[i + 3][1] == "," else 4
                continue

        i += 1

    return specifiers


def check_ts_file(path: Path, rel: Path, page_dirs: set[str]) -> list[str]:
    if is_test_ts_file(path) or path.name.endswith(TS_DECLARATION_SUFFIXES):
        return []
    violations: list[str] = []
    parts = rel.parts
    in_pages = len(parts) >= 2 and parts[0] == "src" and parts[1] == "pages"
    in_ui = len(parts) >= 2 and parts[0] == "src" and parts[1] == "ui"
    in_extensions = len(parts) >= 2 and parts[0] == "extensions"
    own_page = parts[2] if in_pages and len(parts) >= 4 else None
    source = path.read_text(encoding="utf-8")

    if in_ui:
        for spec_line, specifier in extract_ts_module_specifiers(source, is_tsx=path.suffix == ".tsx"):
            reason = classify_forbidden_ui_import(specifier, rel)
            if reason is not None:
                violations.append(
                    f"{rel.as_posix()}:{spec_line}: [no-ui-app-imports] src/ui/ imports {reason}; "
                    f"keep src/ui/ a pure presentation library without app-layer or native bindings"
                )

    if in_extensions:
        for spec_line, specifier in extract_ts_module_specifiers(source, is_tsx=path.suffix == ".tsx"):
            normalized_spec = specifier.replace("\\", "/")
            if normalized_spec == "nsh/base" or normalized_spec.startswith("nsh/base/"):
                violations.append(
                    f"{rel.as_posix()}:{spec_line}: [no-raw-nsh-base] extension imports '{specifier}' directly; "
                    f"compose from host.ui controls instead"
                )
                continue
            reason = classify_forbidden_extension_import(specifier, rel)
            if reason is not None:
                violations.append(
                    f"{rel.as_posix()}:{spec_line}: [no-extension-internal-imports] extensions/ imports {reason}; "
                    f"extensions must only import local files, host declarations, and nsh modules"
                )

    in_block_comment = False
    for lineno, raw_line in enumerate(source.splitlines(), 1):
        code, in_block_comment = strip_ts_comments(raw_line, in_block_comment)
        loc = f"{rel.as_posix()}:{lineno}"

        if (in_pages or in_ui or in_extensions) and RAW_HEX_RE.search(code):
            violations.append(
                f"{loc}: [no-raw-hex] raw hex color in UI/page code; use semantic tokens from theme.json instead"
            )

        if in_pages and NSH_BASE_IMPORT_RE.search(code):
            violations.append(
                f"{loc}: [no-raw-nsh-base] feature page imports nsh/base directly; compose from src/ui/ controls instead"
            )

        if in_pages and own_page is not None:
            for match in SIBLING_PAGE_INTERNAL_RE.finditer(code):
                target_dir = match.group(1)
                if target_dir in page_dirs and target_dir != own_page:
                    violations.append(
                        f"{loc}: [no-sibling-page-internals] imports internal file from sibling page '{target_dir}'; "
                        f"move shared logic to src/lib/ or src/components/, or import the sibling page barrel"
                    )

        if REACT_HOOK_RE.search(code):
            violations.append(
                f"{loc}: [no-react-hooks] React hook call in NSH TSX; use nsh signal()/computed()/effect() instead"
            )

        if BROWSER_DOM_RE.search(code):
            violations.append(
                f"{loc}: [no-browser-dom] browser DOM global (document/window) in NSH TSX; use nsh APIs instead"
            )

        if PROP_DESTRUCTURE_RE.search(code):
            violations.append(
                f"{loc}: [no-prop-destructure] component destructures props in parameters (freezes reactivity); "
                f"read props.<field> inside JSX/closures or use split(props, [...])"
            )

    return violations


def check_rust_file(path: Path, rel: Path, enforce_sans_io: bool) -> list[str]:
    violations: list[str] = []
    for lineno, raw_line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        code = raw_line.split("//", 1)[0]
        loc = f"{rel.as_posix()}:{lineno}"

        if RUST_GLOB_REEXPORT_RE.search(code):
            violations.append(
                f"{loc}: [no-rust-glob-reexport] glob re-export (`pub use ...::*`); use explicit named re-exports instead"
            )

        if enforce_sans_io and SANS_IO_FORBIDDEN_RE.search(code):
            violations.append(
                f"{loc}: [sans-io-core-crates] filesystem/socket/process I/O in Sans-I/O crate; "
                f"keep I/O in dangofbt-host or dangofbt-state"
            )

    return violations


def check_repo(root: Path = REPO_ROOT) -> list[str]:
    violations: list[str] = []

    pages_root = root / "src" / "pages"
    page_dirs = {p.name for p in pages_root.iterdir() if p.is_dir()} if pages_root.is_dir() else set()

    src_root = root / "src"
    if src_root.is_dir():
        for ts_file in sorted(src_root.rglob("*")):
            if ts_file.suffix in TS_SOURCE_SUFFIXES and ts_file.is_file():
                violations.extend(check_ts_file(ts_file, ts_file.relative_to(root), page_dirs))

    app_tsx = root / "App.tsx"
    if app_tsx.is_file():
        violations.extend(check_ts_file(app_tsx, Path("App.tsx"), page_dirs))

    extensions_root = root / "extensions"
    if extensions_root.is_dir():
        for ts_file in sorted(extensions_root.rglob("*")):
            if ts_file.suffix in TS_SOURCE_SUFFIXES and ts_file.is_file():
                rel = ts_file.relative_to(root)
                if ".nsh" in rel.parts:
                    continue
                violations.extend(check_ts_file(ts_file, rel, page_dirs))

    crates_root = root / "crates"
    if crates_root.is_dir():
        for crate_dir in sorted(p for p in crates_root.iterdir() if p.is_dir()):
            src_dir = crate_dir / "src"
            if not src_dir.is_dir():
                continue
            enforce_sans_io = crate_dir.name in SANS_IO_CRATES
            for rs_file in sorted(src_dir.rglob("*.rs")):
                violations.extend(check_rust_file(rs_file, rs_file.relative_to(root), enforce_sans_io))

    ext_root = root / "ext"
    if ext_root.is_dir():
        for ext_dir in sorted(p for p in ext_root.iterdir() if p.is_dir()):
            src_dir = ext_dir / "src"
            if not src_dir.is_dir():
                continue
            for rs_file in sorted(src_dir.rglob("*.rs")):
                violations.extend(check_rust_file(rs_file, rs_file.relative_to(root), enforce_sans_io=False))

    return violations


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Check DangoFBT UI and crate boundaries.")
    parser.add_argument("--root", type=Path, default=REPO_ROOT, help="Repository root to check.")
    args = parser.parse_args(argv)

    violations = check_repo(args.root)
    if violations:
        for item in violations:
            print(item, file=sys.stderr)
        print(f"\nFound {len(violations)} boundary violation(s).", file=sys.stderr)
        return 1
    print("Boundary checks passed (0 violations).")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
