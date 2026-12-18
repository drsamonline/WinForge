from __future__ import annotations

import json
import os
import re
import subprocess
import sys
from pathlib import Path
from typing import Any

_CREATE_NO_WINDOW = 0x08000000 if sys.platform == "win32" else 0
_SAFE_TOKEN_RE = re.compile(r"^[A-Za-z0-9_.\-]+$")


def resolve_winforge_binary(explicit: str | None = None) -> str:
    if explicit:
        return explicit
    here = Path(__file__).resolve().parent
    candidates = [
        here / "winforge.exe",
        here.parent / "cli" / "winforge.exe",
        here.parent / "cli" / "target" / "x86_64-pc-windows-gnullvm" / "release" / "winforge.exe",
        Path.home() / ".local" / "bin" / "winforge.exe",
    ]
    for path in candidates:
        if path.is_file():
            return str(path)
    return "winforge.exe"


def is_safe_rule_id(value: str) -> bool:
    return bool(value) and bool(_SAFE_TOKEN_RE.match(value))


def sanitize_snapshot_path(raw: str) -> Path | None:
    cleaned = raw.strip()
    if not cleaned or "\n" in cleaned or "\r" in cleaned or "\0" in cleaned:
        return None
    target = Path(cleaned).resolve()
    if target.name.lower() != "rollback_manifest.json" or not target.is_file():
        return None
    return target


class WinForgeRunner:
    def __init__(self, exe_path: str | None = None) -> None:
        self.exe_path = resolve_winforge_binary(exe_path)

    def _run_raw(self, args: list[str]) -> tuple[int, str, str]:
        try:
            proc = subprocess.run(
                [self.exe_path, *args],
                capture_output=True,
                text=True,
                timeout=30,
                check=False,
                creationflags=_CREATE_NO_WINDOW,
            )
            return proc.returncode, proc.stdout, proc.stderr
        except OSError as exc:
            return 1, "", f"Failed launching {self.exe_path}: {exc}"
        except subprocess.TimeoutExpired:
            return 1, "", "Command timed out after 30s"

    def run_json(self, args: list[str]) -> tuple[int, Any]:
        code, stdout, stderr = self._run_raw([*args, "--json"])
        if not stdout.strip():
            return code, {"error": stderr.strip() or "Empty CLI JSON output"}
        try:
            return code, json.loads(stdout)
        except json.JSONDecodeError as exc:
            return 1, {"error": f"Invalid JSON from CLI: {exc}"}

    def run_text(self, args: list[str]) -> tuple[int, str]:
        code, stdout, stderr = self._run_raw(args)
        combined = "\n".join(p for p in (stdout.strip(), stderr.strip()) if p)
        return code, combined or ("OK" if code == 0 else f"Exit {code}")


def list_snapshot_manifests() -> list[dict[str, str]]:
    local_app = os.environ.get("LOCALAPPDATA") or str(Path.home() / "AppData" / "Local")
    root = Path(local_app) / "WinForge" / "Snapshots"
    if not root.is_dir():
        return []
    items: list[dict[str, str]] = []
    for snap_dir in sorted(root.iterdir(), reverse=True):
        manifest = snap_dir / "rollback_manifest.json"
        if manifest.is_file():
            items.append({"name": snap_dir.name, "path": str(manifest)})
    return items[:12]


def read_snapshot_entries(manifest_path: str) -> list[dict[str, Any]]:
    target = sanitize_snapshot_path(manifest_path)
    if target is None:
        return []
    try:
        parsed = json.loads(target.read_text(encoding="utf-8"))
        return parsed if isinstance(parsed, list) else []
    except (OSError, json.JSONDecodeError):
        return []
