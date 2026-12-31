"""Independent N-baseline planning for native Shell archives and .nshpkg packages."""

from __future__ import annotations

import re
from collections import deque
from collections.abc import Callable
from dataclasses import dataclass
from typing import Any

from release_page import effective_release_identity

_VERSION_RE = re.compile(r"[0-9a-z.-]+")


@dataclass(frozen=True)
class DeltaBaselinePlan:
    """Selected verified manifests for native Shell deltas and package deltas."""

    shell_baselines: list[dict[str, Any]]
    package_baselines: list[dict[str, Any]]


def _is_valid_version_token(value: object) -> bool:
    return isinstance(value, str) and bool(_VERSION_RE.fullmatch(value))


def _has_downloadable_platform_asset(manifest: dict[str, Any], wanted_platforms: list[str]) -> bool:
    platforms = manifest.get("platforms")
    if not isinstance(platforms, dict):
        return False
    for plat in wanted_platforms:
        asset = platforms.get(plat)
        if (
            isinstance(asset, dict)
            and isinstance(asset.get("url"), str)
            and isinstance(asset.get("sha256"), str)
            and type(asset.get("size")) is int
            and asset["size"] > 0
        ):
            return True
    return False


def _has_downloadable_package(
    manifest: dict[str, Any],
    cur_ver: str,
    cur_build: int,
) -> int | None:
    pkg = manifest.get("package")
    if not isinstance(pkg, dict):
        return None
    pkg_ver = pkg.get("version")
    pkg_build = pkg.get("build")
    url = pkg.get("url")
    sha = pkg.get("sha256")
    size = pkg.get("size")
    if (
        isinstance(pkg_ver, str)
        and type(pkg_build) is int
        and pkg_ver != cur_ver
        and pkg_build < cur_build
        and isinstance(url, str)
        and isinstance(sha, str)
        and type(size) is int
        and size > 0
    ):
        return pkg_build
    return None


def plan_delta_baselines(
    *,
    seed_manifests: list[dict[str, Any]],
    fetch_release_manifest: Callable[[str], dict[str, Any] | None],
    fetch_stable_manifest: Callable[[], dict[str, Any] | None] | None,
    cur_ver: str,
    cur_build: int,
    wanted_platforms: list[str],
    have_pkg: bool,
    channel: str,
    fast_ota: bool,
    max_baselines: int = 2,
) -> DeltaBaselinePlan:
    """Discover up to ``max_baselines`` distinct Shell versions and ``max_baselines``
    distinct Package builds independently.

    Fast OTA manifests carry an unchanged native Shell version alongside a newer
    ``.nshpkg`` build. Tracking the Shell and Package budgets independently ensures
    successive Fast OTA manifests never evict earlier native Shell baselines from
    the native delta budget.
    """
    manifest_cache: dict[str, dict[str, Any] | None] = {}
    stable_fetched = False
    stable_manifest_cached: dict[str, Any] | None = None

    for seed in seed_manifests:
        ident = effective_release_identity(seed)
        eff_ver = ident.get("version")
        if isinstance(eff_ver, str) and eff_ver not in manifest_cache:
            manifest_cache[eff_ver] = seed

    def get_release(version: str) -> dict[str, Any] | None:
        if version not in manifest_cache:
            manifest_cache[version] = fetch_release_manifest(version)
        return manifest_cache[version]

    def get_stable() -> dict[str, Any] | None:
        nonlocal stable_fetched, stable_manifest_cached
        if not stable_fetched:
            stable_fetched = True
            if fetch_stable_manifest is not None:
                stable_manifest_cached = fetch_stable_manifest()
        return stable_manifest_cached

    # 1. Native Shell baselines (up to `max_baselines` distinct Shell versions).
    shell_baselines: list[dict[str, Any]] = []
    seen_shell_versions: set[str] = set()
    shell_queue: deque[str] = deque()
    queued_shell_versions: set[str] = set()

    def record_shell(manifest: dict[str, Any] | None) -> None:
        if not manifest:
            return
        platforms = manifest.get("platforms")
        if isinstance(platforms, dict):
            for plat in wanted_platforms:
                asset = platforms.get(plat)
                if not isinstance(asset, dict):
                    continue
                for delta in asset.get("deltas", []):
                    if not isinstance(delta, dict):
                        continue
                    frm = delta.get("from")
                    if (
                        _is_valid_version_token(frm)
                        and frm != cur_ver
                        and frm not in queued_shell_versions
                    ):
                        queued_shell_versions.add(frm)
                        shell_queue.append(frm)

        shell_ver = manifest.get("version")
        shell_build = manifest.get("build")
        if (
            len(shell_baselines) < max_baselines
            and isinstance(shell_ver, str)
            and shell_ver != cur_ver
            and (shell_build is None or int(shell_build) < cur_build)
            and shell_ver not in seen_shell_versions
            and _has_downloadable_platform_asset(manifest, wanted_platforms)
        ):
            seen_shell_versions.add(shell_ver)
            shell_baselines.append(manifest)

    if wanted_platforms and not fast_ota:
        for seed in seed_manifests:
            record_shell(seed)

        while len(shell_baselines) < max_baselines and shell_queue:
            prev_ver = shell_queue.popleft()
            if prev_ver in seen_shell_versions:
                continue
            record_shell(get_release(prev_ver))

        if channel == "beta" and len(shell_baselines) < max_baselines:
            record_shell(get_stable())
            while len(shell_baselines) < max_baselines and shell_queue:
                prev_ver = shell_queue.popleft()
                if prev_ver in seen_shell_versions:
                    continue
                record_shell(get_release(prev_ver))

    # 2. Package (.nshpkg) baselines (up to `max_baselines` distinct package builds).
    package_baselines: list[dict[str, Any]] = []
    seen_pkg_builds: set[int] = set()
    pkg_queue: deque[str] = deque()
    queued_pkg_versions: set[str] = set()

    def record_package(manifest: dict[str, Any] | None) -> None:
        if not manifest:
            return
        pkg = manifest.get("package")
        if isinstance(pkg, dict):
            for delta in pkg.get("deltas", []):
                if not isinstance(delta, dict):
                    continue
                frm = delta.get("from")
                if (
                    _is_valid_version_token(frm)
                    and frm != cur_ver
                    and frm not in queued_pkg_versions
                ):
                    queued_pkg_versions.add(frm)
                    pkg_queue.append(frm)

        pkg_build = _has_downloadable_package(manifest, cur_ver, cur_build)
        if (
            len(package_baselines) < max_baselines
            and pkg_build is not None
            and pkg_build not in seen_pkg_builds
        ):
            seen_pkg_builds.add(pkg_build)
            package_baselines.append(manifest)

    if have_pkg:
        for seed in seed_manifests:
            record_package(seed)

        while len(package_baselines) < max_baselines and pkg_queue:
            prev_ver = pkg_queue.popleft()
            record_package(get_release(prev_ver))

        if not fast_ota and channel == "beta" and len(package_baselines) < max_baselines:
            record_package(get_stable())
            while len(package_baselines) < max_baselines and pkg_queue:
                prev_ver = pkg_queue.popleft()
                record_package(get_release(prev_ver))

    return DeltaBaselinePlan(
        shell_baselines=shell_baselines,
        package_baselines=package_baselines,
    )
