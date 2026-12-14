# SPDX-License-Identifier: GPL-2.0-only
"""Host Cargo config, PATH shim, and running-image provenance audits (#3978, #3966)."""

from collections import deque
from pathlib import Path
import hashlib
import os
import re
import stat
import sys
import tomllib
from typing import Callable, Mapping

FORBIDDEN_ENV_EXACT = frozenset({
    "RUSTFLAGS",
    "CARGO_ENCODED_RUSTFLAGS",
    "RUSTC_WRAPPER",
    "RUSTC_WORKSPACE_WRAPPER",
    "RUSTC",
    "RUSTC_BOOTSTRAP",
    "CARGO_CONFIG",
    "CARGO_BUILD_RUSTFLAGS",
    "CARGO_BUILD_RUSTC_WRAPPER",
    "CARGO_BUILD_RUSTC_WORKSPACE_WRAPPER",
    "CARGO_BUILD_RUSTC",
    "CC",
    "CXX",
    "LD",
    "AR",
    "LD_PRELOAD",
    "LD_LIBRARY_PATH",
    "DYLD_INSERT_LIBRARIES",
    "DYLD_LIBRARY_PATH",
    "DYLD_FRAMEWORK_PATH",
})
FORBIDDEN_ENV_RE = re.compile(
    r"^(CARGO_TARGET_[A-Z0-9_]+_(RUSTFLAGS|LINKER|RUNNER|AR)"
    r"|CARGO_BUILD_(RUSTFLAGS|RUSTC|RUSTC_WRAPPER|RUSTC_WORKSPACE_WRAPPER|LINKER|RUNNER)"
    r"|CARGO_UNSTABLE_[A-Z0-9_]+)$"
)
TOOLCHAIN_BINARIES = (
    "rustc", "cargo", "cc", "gcc", "clang", "ld", "lld", "mold", "sccache", "distcc"
)
FORBIDDEN_WRAPPER_TOOLS = frozenset({"sccache", "distcc"})
WRAPPER_INTERPRETERS = frozenset({
    "sh", "bash", "dash", "zsh", "env", "python", "python3", "perl", "ruby", "node", "sccache", "distcc"
})
_FORBIDDEN_BUILD_KEYS = frozenset({
    "rustc", "rustc-wrapper", "rustc-workspace-wrapper", "linker", "runner", "rustflags"
})
_FORBIDDEN_TARGET_KEYS = frozenset({"linker", "runner"})


def check_clean_build_env(env: Mapping[str, object]) -> None:
    """Reject forbidden compiler, linker, or loader environment overrides; example: check_clean_build_env(env)."""
    if not isinstance(env, Mapping) or not all(isinstance(k, str) and isinstance(v, str) for k, v in env.items()):
        raise ValueError(f"build_env {env!r}: expected string-to-string environment mapping")
    for name in sorted(env):
        if name in FORBIDDEN_ENV_EXACT or FORBIDDEN_ENV_RE.fullmatch(name):
            raise ValueError(f"build_env {name!r}: forbidden compiler, linker, or loader override")


def _resolve_cargo_home(env: Mapping[str, str] | None, cargo_home: Path | None) -> Path | None:
    if cargo_home is not None:
        return cargo_home.expanduser().resolve()
    if env is None:
        return None
    if env.get("CARGO_HOME"):
        return Path(env["CARGO_HOME"]).expanduser().resolve()
    if env.get("HOME"):
        return (Path(env["HOME"]).expanduser() / ".cargo").resolve()
    return None


def discover_cargo_config_paths(
    workspace_root: Path,
    cargo_home: Path | None = None,
) -> list[tuple[Path, str]]:
    """Find workspace, ancestor, and CARGO_HOME config files; example: discover_cargo_config_paths(Path('.'))."""
    root = workspace_root.resolve()
    candidates: list[tuple[Path, str]] = []
    for name in ("config.toml", "config"):
        candidates.append((root / ".cargo" / name, "workspace"))
    for parent in root.parents:
        for name in ("config.toml", "config"):
            candidates.append((parent / ".cargo" / name, "ancestor"))
    if cargo_home is not None:
        for name in ("config.toml", "config"):
            candidates.append((cargo_home / name, "cargo_home"))
            candidates.append((cargo_home / ".cargo" / name, "cargo_home"))
    return _deduplicate_existing_paths(candidates)


def _deduplicate_existing_paths(candidates: list[tuple[Path, str]]) -> list[tuple[Path, str]]:
    seen: set[Path] = set()
    found: list[tuple[Path, str]] = []
    for path, scope in candidates:
        if path in seen or not (path.exists() or path.is_symlink()):
            continue
        seen.add(path)
        found.append((path, scope))
    return found


def _check_cargo_build_table(parsed_toml: Mapping[str, object], label: str) -> None:
    build = parsed_toml.get("build")
    if not isinstance(build, dict):
        return
    for key in sorted(_FORBIDDEN_BUILD_KEYS):
        if key in build:
            raise ValueError(f"Cargo config {label}: forbidden [build].{key} override ({build[key]!r})")


def _check_target_entry(
    target_name: str, table: Mapping[str, object], forbidden: frozenset[str], label: str
) -> None:
    for key in sorted(forbidden):
        if key in table:
            raise ValueError(
                f"Cargo config {label} [target.{target_name}]: forbidden {key} override ({table[key]!r})"
            )


def _check_cargo_target_tables(parsed_toml: Mapping[str, object], label: str, scope: str) -> None:
    targets = parsed_toml.get("target")
    if not isinstance(targets, dict):
        return
    forbidden = _FORBIDDEN_TARGET_KEYS | (frozenset({"rustflags"}) if scope != "workspace" else frozenset())
    for target_name, table in sorted(targets.items()):
        if isinstance(table, dict):
            _check_target_entry(str(target_name), table, forbidden, label)


def _check_cargo_env_table(parsed_toml: Mapping[str, object], label: str) -> None:
    env_table = parsed_toml.get("env")
    if isinstance(env_table, dict) and env_table:
        keys = sorted(str(k) for k in env_table)
        raise ValueError(f"Cargo config {label}: forbidden [env] overrides {keys!r}")


def validate_cargo_config_toml(content: str, label: str, scope: str = "workspace") -> None:
    """Validate Cargo config TOML text against wrapper, linker, runner, and env overrides; example: validate_cargo_config_toml('[net]\\noffline=true', 'config.toml')."""
    try:
        parsed = tomllib.loads(content)
    except tomllib.TOMLDecodeError as error:
        raise ValueError(f"Cargo config {label}: expected valid UTF-8 TOML ({error})") from error
    _check_cargo_build_table(parsed, label)
    _check_cargo_target_tables(parsed, label, scope)
    _check_cargo_env_table(parsed, label)


def inspect_cargo_config_file(path: Path, scope: str = "workspace") -> dict[str, object]:
    """Validate one Cargo config file against wrapper, linker, runner, and env overrides; example: inspect_cargo_config_file(p)."""
    if path.is_symlink() or not path.is_file():
        raise ValueError(f"Cargo config {path}: expected a regular non-symlink file")
    raw = path.read_bytes()
    try:
        text = raw.decode("utf-8")
    except UnicodeDecodeError as error:
        raise ValueError(f"Cargo config {path}: expected valid UTF-8 TOML ({error})") from error
    validate_cargo_config_toml(text, str(path), scope)
    return {
        "path": str(path),
        "scope": scope,
        "sha256": hashlib.sha256(raw).hexdigest(),
        "content": text,
    }


def audit_workspace_cargo_configs(workspace_root: Path) -> list[dict[str, object]]:
    """Audit only committed workspace .cargo configs without inspecting host ancestors; example: audit_workspace_cargo_configs(Path('.'))."""
    root = workspace_root.resolve()
    candidates = [(root / ".cargo" / name, "workspace") for name in ("config.toml", "config")]
    discovered = _deduplicate_existing_paths(candidates)
    return [inspect_cargo_config_file(path, scope=scope) for path, scope in discovered]


def audit_cargo_configs(
    workspace_root: Path,
    env: Mapping[str, str] | None = None,
    cargo_home: Path | None = None,
) -> list[dict[str, object]]:
    """Audit workspace, ancestor, and CARGO_HOME Cargo configs; example: audit_cargo_configs(Path('.'), env)."""
    resolved_home = _resolve_cargo_home(env, cargo_home)
    discovered = discover_cargo_config_paths(workspace_root, cargo_home=resolved_home)
    return [inspect_cargo_config_file(path, scope=scope) for path, scope in discovered]


def _read_regular_file_identity(path: Path, follow_symlinks: bool) -> tuple[dict[str, object], bytes]:
    flags = os.O_RDONLY | (0 if follow_symlinks else getattr(os, "O_NOFOLLOW", 0))
    fd = os.open(str(path), flags)
    try:
        before = os.fstat(fd)
        if not stat.S_ISREG(before.st_mode):
            raise ValueError(f"file {path}: expected a regular file")
        digest, prefix = _hash_descriptor(fd)
        after = os.fstat(fd)
        if (before.st_dev, before.st_ino, before.st_size) != (after.st_dev, after.st_ino, after.st_size):
            raise ValueError(f"file {path}: metadata changed during SHA-256 hashing")
        record: dict[str, object] = {
            "dev": before.st_dev,
            "inode": before.st_ino,
            "size": before.st_size,
            "sha256": digest,
        }
        return record, prefix
    finally:
        os.close(fd)


def _hash_descriptor(fd: int) -> tuple[str, bytes]:
    hasher = hashlib.sha256()
    prefix = b""
    while chunk := os.read(fd, 1024 * 1024):
        if len(prefix) < 4:
            prefix += chunk[: 4 - len(prefix)]
        hasher.update(chunk)
    return hasher.hexdigest(), prefix


def _check_allowed_prefix(realpath: Path, tool: str, allowed_prefixes: tuple[Path, ...] | None) -> None:
    if allowed_prefixes is None:
        return
    resolved_prefixes = tuple(prefix.resolve() for prefix in allowed_prefixes)
    if not any(realpath.is_relative_to(prefix) for prefix in resolved_prefixes):
        raise ValueError(
            f"PATH toolchain {tool!r} realpath {realpath}: outside allowed prefixes {[str(p) for p in resolved_prefixes]!r}"
        )


def inspect_toolchain_binary(
    entry_path: Path,
    tool: str,
    allowed_prefixes: tuple[Path, ...] | None = None,
) -> dict[str, object]:
    """Verify one PATH toolchain executable is not a wrapper shim; example: inspect_toolchain_binary(p, 'rustc')."""
    if tool in FORBIDDEN_WRAPPER_TOOLS:
        raise ValueError(f"PATH toolchain {tool!r} at {entry_path}: forbidden compiler cache or wrapper binary")
    realpath = entry_path.resolve(strict=True)
    if realpath.name in WRAPPER_INTERPRETERS:
        raise ValueError(f"PATH toolchain {tool!r} at {entry_path}: symlink resolves to wrapper {realpath.name!r}")
    _check_allowed_prefix(realpath, tool, allowed_prefixes)
    identity, prefix = _read_regular_file_identity(realpath, follow_symlinks=False)
    if prefix.startswith(b"#!"):
        raise ValueError(f"PATH toolchain {tool!r} at {entry_path}: script wrapper shim detected")
    return {"tool": tool, "path": str(entry_path), "realpath": str(realpath), "sha256": identity["sha256"], "is_symlink": entry_path.is_symlink()}


def _parse_path_directories(path_env: str) -> list[Path]:
    if not path_env:
        return []
    directories: list[Path] = []
    for raw in path_env.split(os.pathsep):
        if not raw or not Path(raw).is_absolute():
            raise ValueError(f"PATH entry {raw!r}: expected only absolute directories")
        directories.append(Path(raw))
    return directories


def audit_path_toolchain(
    path_env: str,
    allowed_prefixes: tuple[Path, ...] | None = None,
) -> dict[str, dict[str, object]]:
    """Scan PATH for compiler/linker wrapper shims and verify canonical realpaths; example: audit_path_toolchain('/usr/bin')."""
    discovered: dict[str, dict[str, object]] = {}
    for directory in _parse_path_directories(path_env):
        if not directory.is_dir():
            continue
        _scan_path_directory(directory, discovered, allowed_prefixes)
    return discovered


def _scan_path_directory(
    directory: Path,
    discovered: dict[str, dict[str, object]],
    allowed_prefixes: tuple[Path, ...] | None,
) -> None:
    for tool in TOOLCHAIN_BINARIES:
        candidate = directory / tool
        if not (candidate.exists() and os.access(candidate, os.X_OK) and not candidate.is_dir()):
            continue
        if tool in FORBIDDEN_WRAPPER_TOOLS or tool not in discovered:
            discovered[tool] = inspect_toolchain_binary(candidate, tool, allowed_prefixes)


def _format_binary_provenance(
    binary_path: Path,
    realpath: Path,
    identity: Mapping[str, object],
    cargo_configs: list[dict[str, object]],
    toolchain: dict[str, dict[str, object]],
) -> dict[str, object]:
    return {
        "binary_path": str(binary_path),
        "binary_realpath": str(realpath),
        "binary_sha256": identity["sha256"],
        "binary_dev": identity["dev"],
        "binary_inode": identity["inode"],
        "binary_size": identity["size"],
        "cargo_configs": cargo_configs,
        "toolchain": toolchain,
        "clean_env_verified": True,
    }


def record_clean_binary_provenance(
    binary_path: Path,
    workspace_root: Path,
    env: Mapping[str, str],
    cargo_home: Path | None = None,
    allowed_tool_prefixes: tuple[Path, ...] | None = None,
) -> dict[str, object]:
    """Audit build environment, Cargo configs, and PATH, then record binary SHA-256 (#3978); example: record_clean_binary_provenance(Path('oblikovati'), Path('.'), env)."""
    check_clean_build_env(env)
    cargo_configs = audit_cargo_configs(workspace_root, env=env, cargo_home=cargo_home)
    toolchain = audit_path_toolchain(env.get("PATH", ""), allowed_prefixes=allowed_tool_prefixes)
    realpath = binary_path.resolve(strict=True)
    identity, _ = _read_regular_file_identity(binary_path, follow_symlinks=False)
    return _format_binary_provenance(binary_path, realpath, identity, cargo_configs, toolchain)


def verify_on_disk_binary_identity(binary_path: Path, expected_sha256: str) -> dict[str, object]:
    """Verify a non-symlink binary on disk matches expected SHA-256 (#3966); example: verify_on_disk_binary_identity(Path('oblikovati'), expected_sha)."""
    disk, _ = _read_regular_file_identity(binary_path, follow_symlinks=False)
    if disk["sha256"] != expected_sha256:
        raise ValueError(
            f"on-disk binary {binary_path} SHA-256 {disk['sha256']!r}: expected {expected_sha256!r}"
        )
    return disk


def inspect_running_image(pid: int, proc_root: Path = Path("/proc")) -> dict[str, object]:
    """Inspect /proc/<pid>/exe dev, inode, and SHA-256 of a live process (#3966); example: inspect_running_image(os.getpid())."""
    if sys.platform != "linux":
        raise ValueError(f"platform {sys.platform!r}: expected Linux /proc/<pid>/exe support")
    if isinstance(pid, bool) or not isinstance(pid, int) or pid <= 0:
        raise ValueError(f"pid {pid!r}: expected a positive integer process id")
    exe_path = proc_root / str(pid) / "exe"
    exe_link = os.readlink(exe_path)
    identity, _ = _read_regular_file_identity(exe_path, follow_symlinks=True)
    return {
        "pid": pid,
        "dev": identity["dev"],
        "inode": identity["inode"],
        "size": identity["size"],
        "sha256": identity["sha256"],
        "exe_link": exe_link,
        "deleted": exe_link.endswith(" (deleted)"),
    }


def child_process_ids(parent_pid: int, proc_root: Path = Path("/proc")) -> list[int]:
    """List direct child PIDs of a live Linux process via procfs (#3966); example: child_process_ids(os.getpid())."""
    task_dir = proc_root / str(parent_pid) / "task"
    if sys.platform != "linux" or not task_dir.is_dir():
        return []
    pids: set[int] = set()
    for children_file in task_dir.glob("*/children"):
        _collect_child_pids_file(children_file, pids)
    return sorted(pids)


def _collect_child_pids_file(children_file: Path, pids: set[int]) -> None:
    try:
        tokens = children_file.read_text(encoding="utf-8").split()
    except OSError:
        return
    for token in tokens:
        if token.isdigit() and int(token) > 0:
            pids.add(int(token))


def verify_running_image_identity(
    pid: int, expected_binary: Path, expected_sha256: str, proc_root: Path = Path("/proc")
) -> dict[str, object]:
    """Verify /proc/<pid>/exe matches expected binary dev, inode, and SHA-256 (#3966); example: verify_running_image_identity(proc.pid, Path('/bin/runner'), expected_sha)."""
    running = inspect_running_image(pid, proc_root=proc_root)
    if running["deleted"]:
        raise ValueError(f"running image pid {pid} ({running['exe_link']!r}): executable was deleted or replaced on disk")
    if running["sha256"] != expected_sha256:
        raise ValueError(f"running image pid {pid} SHA-256 {running['sha256']!r}: expected {expected_sha256!r}")
    disk = verify_on_disk_binary_identity(expected_binary, expected_sha256)
    if (running["dev"], running["inode"]) != (disk["dev"], disk["inode"]):
        raise ValueError(
            f"running image pid {pid} identity ({running['dev']}, {running['inode']}): "
            f"expected on-disk ({disk['dev']}, {disk['inode']}) for {expected_binary}"
        )
    return running


def _enqueue_new_children(
    children: list[int], seen: set[int], descendants: list[int], queue: deque[int]
) -> None:
    for child_pid in children:
        if isinstance(child_pid, bool) or not isinstance(child_pid, int) or child_pid <= 0:
            continue
        if child_pid in seen:
            continue
        seen.add(child_pid)
        descendants.append(child_pid)
        queue.append(child_pid)


def descendant_process_ids(
    root_pid: int,
    proc_root: Path = Path("/proc"),
    children_of: Callable[[int], list[int]] | None = None,
) -> list[int]:
    """List all live descendant PIDs of root_pid via breadth-first traversal (#3966); example: descendant_process_ids(os.getpid())."""
    if isinstance(root_pid, bool) or not isinstance(root_pid, int) or root_pid <= 0:
        return []
    fetch = children_of if children_of is not None else lambda pid: child_process_ids(pid, proc_root=proc_root)
    seen: set[int] = {root_pid}
    descendants: list[int] = []
    queue: deque[int] = deque([root_pid])
    while queue:
        _enqueue_new_children(fetch(queue.popleft()), seen, descendants, queue)
    return descendants


def verify_desktop_binary_image(
    desktop_binary: Path,
    expected_sha256: str,
    desktop_pid: int | None = None,
    proc_root: Path = Path("/proc"),
) -> dict[str, object]:
    """Verify live desktop binary /proc/<pid>/exe identity against expected SHA-256 (#3966); example: verify_desktop_binary_image(Path('oblikovati'), sha, desktop_pid=pid)."""
    if isinstance(desktop_pid, bool) or not isinstance(desktop_pid, int) or desktop_pid <= 0:
        raise ValueError(
            f"desktop_pid {desktop_pid!r}: expected positive integer PID for live /proc/<pid>/exe verification"
        )
    return verify_running_image_identity(desktop_pid, desktop_binary, expected_sha256, proc_root=proc_root)


def find_live_desktop_child_pid(
    runner_pid: int,
    desktop_binary: Path,
    proc_root: Path = Path("/proc"),
    descendants_of: Callable[[int], list[int]] | None = None,
) -> int | None:
    """Find a live descendant PID spawned for desktop_binary (#3966); example: find_live_desktop_child_pid(pid, Path('oblikovati'))."""
    expected_real = str(desktop_binary.resolve())
    expected_name = desktop_binary.name
    pids = (
        descendants_of(runner_pid)
        if descendants_of is not None
        else descendant_process_ids(runner_pid, proc_root=proc_root)
    )
    for descendant_pid in pids:
        if _child_matches_desktop(descendant_pid, expected_real, expected_name, proc_root):
            return descendant_pid
    return None


def _child_matches_desktop(
    child_pid: int, expected_real: str, expected_name: str, proc_root: Path
) -> bool:
    try:
        exe_link = os.readlink(proc_root / str(child_pid) / "exe")
    except OSError:
        return False
    clean_link = exe_link.removesuffix(" (deleted)")
    return clean_link == expected_real or Path(clean_link).name == expected_name
