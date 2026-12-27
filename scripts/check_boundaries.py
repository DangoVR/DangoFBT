#!/usr/bin/env python3
"""Enforce architectural and UI boundaries across TSX and Rust sources."""

from __future__ import annotations

import argparse
import re
import sys
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parent.parent

RAW_HEX_RE = re.compile(r"""(?<![A-Za-z0-9_&#])#(?:[0-9a-fA-F]{3}|[0-9a-fA-F]{4}|[0-9a-fA-F]{6}|[0-9a-fA-F]{8})\b""")
NSH_BASE_IMPORT_RE = re.compile(r"""from\s+["']nsh/base(?:/[^"']*)?["']""")
SIBLING_PAGE_INTERNAL_RE = re.compile(r"""from\s+["']\.\./([a-zA-Z0-9_-]+)/([^"']+)["']""")
REACT_HOOK_RE = re.compile(r"""\b(?:useState|useEffect|useMemo|useCallback|useRef)\s*\(""")
BROWSER_DOM_RE = re.compile(r"""(?<![.\w])(?:document|window)\.""")
PROP_DESTRUCTURE_RE = re.compile(r"""\bfunction\s+[A-Z][A-Za-z0-9_]*\s*\(\s*\{""")
RUST_GLOB_REEXPORT_RE = re.compile(r"""^\s*pub(?:\s*\([^)]*\))?\s+use\s+[^;]*::\*\s*;""")
SANS_IO_FORBIDDEN_RE = re.compile(
    r"""\bstd::(?:fs\b|net::(?:TcpListener|TcpStream|UdpSocket)\b|process::Command\b)"""
)

SANS_IO_CRATES = (
    "dangofbt-domain",
    "dangofbt-solver",
    "dangofbt-engine",
    "dangofbt-protocol",
)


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


def check_ts_file(path: Path, rel: Path, page_dirs: set[str]) -> list[str]:
    if is_test_ts_file(path):
        return []
    violations: list[str] = []
    parts = rel.parts
    in_pages = len(parts) >= 2 and parts[0] == "src" and parts[1] == "pages"
    in_ui = len(parts) >= 2 and parts[0] == "src" and parts[1] == "ui"
    own_page = parts[2] if in_pages and len(parts) >= 4 else None

    in_block_comment = False
    for lineno, raw_line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        code, in_block_comment = strip_ts_comments(raw_line, in_block_comment)
        loc = f"{rel.as_posix()}:{lineno}"

        if (in_pages or in_ui) and RAW_HEX_RE.search(code):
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
            if ts_file.suffix in {".ts", ".tsx"} and ts_file.is_file():
                violations.extend(check_ts_file(ts_file, ts_file.relative_to(root), page_dirs))

    app_tsx = root / "App.tsx"
    if app_tsx.is_file():
        violations.extend(check_ts_file(app_tsx, Path("App.tsx"), page_dirs))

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
