import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))

from app import create_app


class FakeWinForgeRunner:
    def __init__(self):
        self.calls = []

    def run_json(self, args):
        self.calls.append(list(args))
        if args[0] == "status":
            return 0, {
                "os_caption": "Microsoft Windows 11 Pro",
                "cpu_name": "AMD Ryzen 7",
                "gpu_name": "NVIDIA GeForce RTX 4060",
                "storage_type": "SSD",
                "form_factor": "Desktop",
                "ram_total_mb": 16384,
                "ram_free_mb": 9800,
                "cpu_pct": 3,
                "running_services": 60,
                "memory_compression": True,
                "sysmain_running": True,
                "protected_active": 5,
                "protected_summary": "SysMain, mpssvc, WlanSvc, Audiosrv",
                "is_admin": True,
            }
        if args[0] == "doctor":
            return 0, {
                "version": "1.1.0",
                "reg_exe": True,
                "sc_exe": True,
                "powershell": True,
                "wgpro_exe": False,
                "wgpro_path": "wgpro.exe",
                "is_admin": False,
                "storage_type": "SSD",
                "form_factor": "Desktop",
                "protected_active": 5,
                "protected_summary": "SysMain, mpssvc, WlanSvc, Audiosrv",
            }
        if args[0] == "audit":
            return 0, [
                {
                    "id": "mem.ndu_off",
                    "category": "Kernel",
                    "scope": "Universal",
                    "recommended": True,
                    "title": "Disable Ndu Network Usage Data Driver",
                    "impact": "Prevents non-paged pool leak.",
                    "reg_path": r"HKLM\SYSTEM\CurrentControlSet\Services\Ndu",
                    "reg_name": "Start",
                    "expected": "4",
                    "actual": "4",
                    "status": "Applied",
                },
                {
                    "id": "mem.prefetch_off",
                    "category": "Kernel",
                    "scope": "Low-RAM / HDD",
                    "recommended": False,
                    "title": "Disable Legacy Prefetch Thrashing",
                    "impact": "Optional on NVMe SSDs.",
                    "reg_path": r"HKLM\SYSTEM\CurrentControlSet\Control\Session Manager\Memory Management\PrefetchParameters",
                    "reg_name": "EnablePrefetcher",
                    "expected": "0",
                    "actual": "3",
                    "status": "Drifted",
                },
            ]
        return 0, {}

    def run_text(self, args):
        self.calls.append(list(args))
        if args[0] == "blueprint":
            return 0, "Blueprint exported"
        if args[0] == "apply":
            return 0, f"[DRY-RUN] {args[1]}"
        return 0, "OK"


def test_winforge_gui_endpoints_universal_hardware_profile():
    runner = FakeWinForgeRunner()
    app = create_app(runner=runner)
    client = app.test_client()

    home = client.get("/")
    assert home.status_code == 200
    assert b"WinForge" in home.data

    st = client.get("/api/status")
    assert st.headers.get("Cache-Control") == "no-store"
    assert st.get_json()["data"]["storage_type"] == "SSD"
    assert st.get_json()["data"]["protected_active"] == 5

    doc = client.get("/api/doctor")
    assert doc.status_code == 200
    assert doc.get_json()["data"]["form_factor"] == "Desktop"

    au = client.get("/api/audit").get_json()
    assert len(au["rules"]) == 2
    assert au["rules"][1]["recommended"] is False

    apply_res = client.post(
        "/api/apply",
        json={"rule_ids": ["mem.ndu_off"], "dry_run": True},
    )
    assert apply_res.status_code == 200
    assert ["apply", "mem.ndu_off", "--dry-run"] in runner.calls

    bad = client.post("/api/focus", json={"mode": "turbo"})
    assert bad.status_code == 400
