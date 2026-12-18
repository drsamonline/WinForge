from __future__ import annotations

import json
import os
import time
from datetime import datetime
from pathlib import Path
from typing import Any

from flask import Flask, Response, jsonify, render_template, request, send_file

from winforge_service import (
    WinForgeRunner,
    is_safe_rule_id,
    list_snapshot_manifests,
    read_snapshot_entries,
)


def _summarize_rules(rules: list[dict[str, Any]]) -> dict[str, int]:
    counts = {"total": len(rules), "applied": 0, "drifted": 0, "missing": 0}
    for rule in rules:
        status = str(rule.get("status", "")).lower()
        if status in counts:
            counts[status] += 1
    return counts


def _default_blueprint_path() -> Path:
    local_app = os.environ.get("LOCALAPPDATA") or str(Path.home() / "AppData" / "Local")
    stamp = datetime.now().strftime("%Y%m%d_%H%M%S")
    return Path(local_app) / "WinForge" / "Blueprints" / f"WinForge_Blueprint_{stamp}.json"


def _is_valid_json_path(raw_path: str) -> bool:
    if not raw_path:
        return True
    if "\n" in raw_path or "\r" in raw_path or "\0" in raw_path:
        return False
    return raw_path.lower().endswith(".json")


def create_app(runner: Any | None = None, winforge_exe: str | None = None) -> Flask:
    app = Flask(__name__, template_folder="templates", static_folder="static")
    svc = runner or WinForgeRunner(winforge_exe)

    @app.after_request
    def _no_cache_api(resp: Response) -> Response:
        if request.path.startswith("/api/"):
            resp.headers["Cache-Control"] = "no-store"
        return resp

    @app.get("/")
    def index():
        return render_template("index.html")

    @app.get("/api/status")
    def api_status():
        code, data = svc.run_json(["status"])
        return jsonify({"exit_code": code, "data": data})

    @app.get("/api/doctor")
    def api_doctor():
        code, data = svc.run_json(["doctor"])
        return jsonify({"exit_code": code, "data": data})

    @app.get("/api/audit")
    def api_audit():
        code, rules = svc.run_json(["audit"])
        rule_list = rules if isinstance(rules, list) else []
        return jsonify({
            "exit_code": code,
            "rules": rule_list,
            "summary": _summarize_rules(rule_list),
        })

    @app.get("/api/stream")
    def api_stream():
        def event_gen():
            for _ in range(30):
                code, data = svc.run_json(["status"])
                payload = json.dumps({"exit_code": code, "data": data})
                yield f"event: telemetry\ndata: {payload}\n\n"
                time.sleep(3)

        return Response(event_gen(), mimetype="text/event-stream")

    @app.post("/api/apply")
    def api_apply():
        payload = request.get_json(silent=True) or {}
        rule_ids = payload.get("rule_ids") or []
        dry_run = bool(payload.get("dry_run", True))
        if not isinstance(rule_ids, list) or not rule_ids:
            return jsonify({"error": "Select at least one tweak rule."}), 400
        cleaned = [str(rid).strip() for rid in rule_ids if str(rid).strip()]
        if not cleaned or not all(is_safe_rule_id(rid) for rid in cleaned):
            return jsonify({"error": "Invalid rule identifier supplied."}), 400

        target_arg = ",".join(cleaned)
        args = ["apply", target_arg]
        if dry_run:
            args.append("--dry-run")
        code, text = svc.run_text(args)
        status_http = 200 if code == 0 else 400
        return jsonify({
            "exit_code": code,
            "dry_run": dry_run,
            "output": text,
            "results": [{"rule_id": target_arg, "exit_code": code, "output": text}],
        }), status_http

    @app.post("/api/focus")
    def api_focus():
        payload = request.get_json(silent=True) or {}
        mode = str(payload.get("mode", "")).strip().lower()
        if mode not in {"on", "off", "status"}:
            return jsonify({"error": "mode must be 'on', 'off', or 'status'"}), 400
        code, text = svc.run_text(["focus", mode])
        return jsonify({"exit_code": code, "mode": mode, "output": text}), (200 if code == 0 else 400)

    @app.get("/api/snapshots")
    def api_snapshots():
        return jsonify({"snapshots": list_snapshot_manifests()})

    @app.post("/api/snapshots/inspect")
    def api_snapshots_inspect():
        payload = request.get_json(silent=True) or {}
        manifest_path = str(payload.get("manifest_path", "")).strip()
        entries = read_snapshot_entries(manifest_path)
        return jsonify({"manifest_path": manifest_path, "entries": entries})

    @app.post("/api/rollback")
    def api_rollback():
        payload = request.get_json(silent=True) or {}
        manifest_path = str(payload.get("manifest_path", "")).strip()
        if not manifest_path or "\n" in manifest_path or "\r" in manifest_path or "\0" in manifest_path:
            return jsonify({"error": "Valid manifest_path is required."}), 400
        code, text = svc.run_text(["rollback", "--snapshot", manifest_path])
        return jsonify({"exit_code": code, "output": text}), (200 if code == 0 else 400)

    @app.post("/api/blueprint")
    def api_blueprint():
        payload = request.get_json(silent=True) or {}
        raw_path = str(payload.get("path", "")).strip()
        if not _is_valid_json_path(raw_path):
            return jsonify({"error": "Blueprint path must be a valid .json file path."}), 400
        target = Path(raw_path) if raw_path else _default_blueprint_path()
        code, text = svc.run_text(["blueprint", "export", str(target)])
        return jsonify({
            "exit_code": code,
            "path": str(target),
            "output": text,
        }), (200 if code == 0 else 400)

    @app.get("/api/blueprint/download")
    def api_blueprint_download():
        target = _default_blueprint_path()
        code, text = svc.run_text(["blueprint", "export", str(target)])
        if code != 0 or not target.is_file():
            return jsonify({"error": text or "Blueprint generation failed."}), 500
        return send_file(target, as_attachment=True, download_name=target.name, mimetype="application/json")

    return app
