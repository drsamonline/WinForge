(() => {
  const state = {
    rules: [],
    selectedIds: new Set(),
    category: "All",
    search: "",
    focusActive: false,
    snapshots: [],
    sseActive: true,
    sseSource: null,
    lastFocusedEl: null,
  };

  const els = {
    hwSubtitle: document.getElementById("hw-subtitle"),
    chipProfile: document.getElementById("chip-profile"),
    chipRam: document.getElementById("chip-ram"),
    chipCpu: document.getElementById("chip-cpu"),
    chipSvc: document.getElementById("chip-svc"),
    chipGuard: document.getElementById("chip-guard"),
    chipAdmin: document.getElementById("chip-admin"),
    streamBtn: document.getElementById("btn-stream-toggle"),
    checkedCount: document.getElementById("checked-count"),
    applyHint: document.getElementById("apply-mode-hint"),
    dryRunToggle: document.getElementById("toggle-dry-run"),
    auditLabel: document.getElementById("audit-summary-label"),
    snapLabel: document.getElementById("snap-count-label"),
    tbody: document.getElementById("rules-tbody"),
    masterCheck: document.getElementById("master-check"),
    searchInput: document.getElementById("search-input"),
    activityLog: document.getElementById("activity-log"),
    focusTitle: document.getElementById("focus-btn-title"),
    modal: document.getElementById("action-modal"),
    modalBox: document.querySelector(".modal-box"),
    modalTitle: document.getElementById("modal-title"),
    modalContent: document.getElementById("modal-content"),
    modalFoot: document.getElementById("modal-foot"),
  };

  function escapeHtml(raw) {
    return String(raw ?? "")
      .replace(/&/g, "&amp;")
      .replace(/</g, "&lt;")
      .replace(/>/g, "&gt;")
      .replace(/"/g, "&quot;")
      .replace(/'/g, "&#39;");
  }

  function appendLog(line) {
    const stamp = new Date().toLocaleTimeString();
    els.activityLog.textContent = `[${stamp}] ${line}\n${els.activityLog.textContent}`;
  }

  async function apiJson(url, options = {}) {
    const res = await fetch(url, {
      headers: { "Content-Type": "application/json" },
      ...options,
    });
    const data = await res.json();
    return { ok: res.ok, status: res.status, data };
  }

  function applyTelemetry(d) {
    if (!d || d.error) {
      els.chipRam.textContent = "RAM: unavailable";
      return;
    }
    const ff = d.form_factor || "PC";
    const st = d.storage_type || "Disk";
    els.chipProfile.textContent = `${ff} | ${st}`;
    if (d.cpu_name || d.gpu_name) {
      els.hwSubtitle.textContent = `${d.os_caption || "Windows"} • ${d.cpu_name || ""} • ${d.gpu_name || ""}`;
    }
    els.chipRam.textContent = `RAM Free: ${d.ram_free_mb} / ${d.ram_total_mb} MB`;
    els.chipCpu.textContent = `CPU: ${d.cpu_pct}%`;
    els.chipSvc.textContent = `Services: ${d.running_services}`;
    const protCount = Number(d.protected_active || 0);
    els.chipGuard.textContent = `Protected: ${protCount} Active`;
    els.chipGuard.title = `Protected essentials running: ${d.protected_summary || "None"}`;
    els.chipAdmin.textContent = d.is_admin ? "Admin Elevated" : "Standard User";
    els.chipAdmin.className = `metric-chip ${d.is_admin ? "chip-safe" : "chip-warn"}`;
  }

  function visibleRules() {
    const q = state.search.trim().toLowerCase();
    return state.rules.filter((r) => {
      const catMatch = state.category === "All" || r.category === state.category;
      const textMatch =
        !q ||
        r.id.toLowerCase().includes(q) ||
        r.title.toLowerCase().includes(q) ||
        String(r.impact || "").toLowerCase().includes(q) ||
        String(r.scope || "").toLowerCase().includes(q) ||
        r.reg_path.toLowerCase().includes(q);
      return catMatch && textMatch;
    });
  }

  function renderChecklist() {
    const rows = visibleRules();
    els.checkedCount.textContent = String(state.selectedIds.size);
    if (!rows.length) {
      els.tbody.innerHTML =
        '<tr><td colspan="7" class="empty-cell">No matching rules. <button type="button" class="mini-btn" id="btn-reset-filters">Reset Filters</button></td></tr>';
      const resetBtn = document.getElementById("btn-reset-filters");
      if (resetBtn) {
        resetBtn.addEventListener("click", () => {
          state.search = "";
          els.searchInput.value = "";
          state.category = "All";
          document.querySelectorAll(".tab-btn").forEach((b) => {
            const active = b.getAttribute("data-cat") === "All";
            b.classList.toggle("active", active);
            b.setAttribute("aria-selected", String(active));
          });
          renderChecklist();
        });
      }
      return;
    }
    els.tbody.innerHTML = rows
      .map((r) => {
        const checked = state.selectedIds.has(r.id) ? "checked" : "";
        const stClass = `st-${String(r.status || "").toLowerCase()}`;
        const actualText = r.actual === null || r.actual === undefined ? "<missing>" : r.actual;
        const fitBadge = r.recommended === false
          ? '<span class="status-badge st-drifted">Optional Here</span>'
          : '<span class="status-badge st-applied">Auto-Fit</span>';
        return `
          <tr>
            <td class="col-chk">
              <input type="checkbox" class="rule-chk" data-id="${escapeHtml(r.id)}" ${checked} aria-label="Select ${escapeHtml(r.id)}">
            </td>
            <td>
              <div class="rule-title">${escapeHtml(r.title)}</div>
              <div class="rule-impact">${escapeHtml(r.impact || "")}</div>
              <div class="rule-id">${escapeHtml(r.id)} &bull; ${escapeHtml(r.reg_path)} [${escapeHtml(r.reg_name)}]</div>
            </td>
            <td>
              <div><span class="cat-badge">${escapeHtml(r.scope || r.category)}</span></div>
              <div style="margin-top:3px">${fitBadge}</div>
            </td>
            <td><code class="num">${escapeHtml(r.expected)}</code></td>
            <td><code class="num">${escapeHtml(actualText)}</code></td>
            <td><span class="status-badge ${escapeHtml(stClass)}">${escapeHtml(r.status)}</span></td>
            <td>
              <div class="row-actions">
                <button type="button" class="mini-btn btn-preview" data-id="${escapeHtml(r.id)}">Preview</button>
                <button type="button" class="mini-btn btn-copy-cli" data-id="${escapeHtml(r.id)}" title="Copy CLI command">CLI</button>
              </div>
            </td>
          </tr>`;
      })
      .join("");
  }

  async function refreshStatus() {
    const { data } = await apiJson("/api/status");
    applyTelemetry(data.data);
  }

  async function refreshAudit() {
    const { data } = await apiJson("/api/audit");
    state.rules = data.rules || [];
    const s = data.summary || {};
    els.auditLabel.textContent = `${s.applied || 0} Applied / ${s.drifted || 0} Drifted / ${s.missing || 0} Missing`;
    renderChecklist();
  }

  async function refreshSnapshots() {
    const { data } = await apiJson("/api/snapshots");
    state.snapshots = data.snapshots || [];
    els.snapLabel.textContent = `${state.snapshots.length} Snapshot(s) stored`;
  }

  function startStream() {
    stopStream();
    if (!window.EventSource || !state.sseActive) return;
    const src = new EventSource("/api/stream");
    src.addEventListener("telemetry", (ev) => {
      try {
        const parsed = JSON.parse(ev.data);
        applyTelemetry(parsed.data);
      } catch (_err) {
        // ignore malformed telemetry chunk
      }
    });
    src.onerror = () => {
      stopStream();
      els.streamBtn.textContent = "SSE: Reconnect";
    };
    state.sseSource = src;
  }

  function stopStream() {
    if (state.sseSource) {
      state.sseSource.close();
      state.sseSource = null;
    }
  }

  function closeModal() {
    els.modal.hidden = true;
    els.modalContent.innerHTML = "";
    els.modalFoot.innerHTML = "";
    if (state.lastFocusedEl && typeof state.lastFocusedEl.focus === "function") {
      state.lastFocusedEl.focus();
    }
  }

  function openModal(title, htmlBody, buttons = []) {
    state.lastFocusedEl = document.activeElement;
    els.modalTitle.textContent = title;
    els.modalContent.innerHTML = htmlBody;
    els.modalFoot.innerHTML = "";
    buttons.forEach((btn) => {
      const b = document.createElement("button");
      b.type = "button";
      b.className = btn.primary ? "btn-primary" : "mini-btn";
      b.textContent = btn.label;
      b.addEventListener("click", btn.onClick);
      els.modalFoot.appendChild(b);
    });
    const close = document.createElement("button");
    close.type = "button";
    close.className = "mini-btn";
    close.textContent = "Close";
    close.addEventListener("click", closeModal);
    els.modalFoot.appendChild(close);
    els.modal.hidden = false;
    els.modalBox.focus();
  }

  async function runApply(ruleIds, dryRun) {
    const { ok, data } = await apiJson("/api/apply", {
      method: "POST",
      body: JSON.stringify({ rule_ids: ruleIds, dry_run: dryRun }),
    });
    appendLog(data.output || data.error || (ok ? "Completed" : "Failed"));
    await refreshAudit();
    await refreshSnapshots();
  }

  function selectByPreset(preset) {
    state.selectedIds.clear();
    state.rules.forEach((r) => {
      if (preset === "recommended" && r.recommended !== false) state.selectedIds.add(r.id);
      else if (preset === "universal_safe" && r.scope === "Universal") state.selectedIds.add(r.id);
      else if (preset === "low_ram_hdd" && (r.scope === "Universal" || r.scope === "Low-RAM / HDD")) state.selectedIds.add(r.id);
      else if (preset === "privacy_max" && r.category === "Privacy") state.selectedIds.add(r.id);
    });
    renderChecklist();
    appendLog(`Preset '${preset}' selected ${state.selectedIds.size} rule(s).`);
  }

  els.streamBtn.addEventListener("click", () => {
    state.sseActive = !state.sseActive;
    els.streamBtn.setAttribute("aria-pressed", String(state.sseActive));
    els.streamBtn.textContent = state.sseActive ? "SSE: Live" : "SSE: Paused";
    if (state.sseActive) startStream();
    else stopStream();
  });

  document.getElementById("btn-rescan").addEventListener("click", () => {
    refreshStatus();
    refreshAudit();
    refreshSnapshots();
    appendLog("Refreshed telemetry and persistence audit.");
  });

  els.dryRunToggle.addEventListener("change", () => {
    els.applyHint.textContent = els.dryRunToggle.checked
      ? "Dry-Run preview mode ON"
      : "LIVE write + Snapshot backup";
  });

  document.getElementById("btn-apply-checked").addEventListener("click", () => {
    const ids = Array.from(state.selectedIds);
    if (!ids.length) {
      appendLog("Select at least one checklist rule first.");
      return;
    }
    if (els.dryRunToggle.checked) {
      runApply(ids, true);
      return;
    }
    openModal(
      "Confirm Live Registry Apply",
      `<p>WinForge will export one atomic <strong>rollback_manifest.json</strong> backup first, then apply <strong>${ids.length}</strong> rule(s).</p>`,
      [{ label: "Create Backup & Apply", primary: true, onClick: () => { closeModal(); runApply(ids, false); } }]
    );
  });

  document.getElementById("btn-focus-toggle").addEventListener("click", async () => {
    const nextMode = state.focusActive ? "off" : "on";
    const { ok, data } = await apiJson("/api/focus", {
      method: "POST",
      body: JSON.stringify({ mode: nextMode }),
    });
    if (ok) {
      state.focusActive = nextMode === "on";
      els.focusTitle.textContent = state.focusActive ? "Focus Mode: ACTIVE" : "Focus Mode: Pause Updaters";
    }
    appendLog(data.output || data.error || "Focus updated.");
  });

  document.getElementById("btn-blueprint").addEventListener("click", async () => {
    const { data } = await apiJson("/api/blueprint", { method: "POST", body: JSON.stringify({}) });
    appendLog(data.output ? `${data.output} -> ${data.path}` : data.error || "Blueprint finished.");
  });

  document.getElementById("btn-dl-blueprint").addEventListener("click", () => {
    window.location.href = "/api/blueprint/download";
  });

  document.getElementById("btn-doctor").addEventListener("click", async () => {
    const { data } = await apiJson("/api/doctor");
    const d = data.data || {};
    const rows = [
      ["Version", d.version || "1.1.0"],
      ["Hardware Profile", `${d.form_factor || "PC"} | ${d.storage_type || "Unknown"}`],
      ["reg.exe / sc.exe", `${d.reg_exe ? "OK" : "MISSING"} / ${d.sc_exe ? "OK" : "MISSING"}`],
      ["PowerShell", d.powershell ? "OK" : "MISSING"],
      ["wgpro.exe (Optional)", d.wgpro_exe ? "OK" : "Not Installed"],
      ["Protected Running", `${d.protected_active || 0} (${d.protected_summary || "None"})`],
      ["Elevation", d.is_admin ? "Administrator" : "Standard User"],
    ];
    const html = `<div class="doc-grid">${rows
      .map(([k, v]) => `<div class="doc-card"><div class="rule-id">${escapeHtml(k)}</div><strong>${escapeHtml(v)}</strong></div>`)
      .join("")}</div><p class="rule-id" style="margin-top:10px">wgpro: ${escapeHtml(d.wgpro_path || "-")}</p>`;
    openModal("WinForge System Doctor", html);
  });

  document.getElementById("btn-rollback-open").addEventListener("click", async () => {
    await refreshSnapshots();
    if (!state.snapshots.length) {
      openModal("Snapshot Rollback", "<p>No WinForge registry snapshots stored yet. Applying changes creates one automatically.</p>");
      return;
    }
    const listHtml = state.snapshots
      .map(
        (s) => `
          <div class="snap-item">
            <div><strong>${escapeHtml(s.name)}</strong><div class="rule-id">${escapeHtml(s.path)}</div></div>
            <div class="row-actions">
              <button type="button" class="mini-btn btn-inspect-snap" data-path="${escapeHtml(s.path)}">Inspect</button>
              <button type="button" class="mini-btn btn-do-rb" data-path="${escapeHtml(s.path)}">Restore</button>
            </div>
          </div>`
      )
      .join("");
    openModal("Snapshot Rollback Manager", listHtml);
    els.modalContent.querySelectorAll(".btn-inspect-snap").forEach((btn) => {
      btn.addEventListener("click", async () => {
        const path = btn.getAttribute("data-path");
        const { data } = await apiJson("/api/snapshots/inspect", {
          method: "POST",
          body: JSON.stringify({ manifest_path: path }),
        });
        const entries = (data.entries || [])
          .map((e) => `<div class="rule-id">${escapeHtml(e.reg_path)} [${escapeHtml(e.reg_name)}] prior=${escapeHtml(e.prior)}</div>`)
          .join("");
        appendLog(`Snapshot entries (${(data.entries || []).length}):\n${(data.entries || []).map((e) => `${e.reg_path}\\${e.reg_name} -> prior=${e.prior}`).join("\n")}`);
        els.modalContent.insertAdjacentHTML("beforeend", `<div class="doc-card" style="margin-top:8px">${entries || "Empty manifest"}</div>`);
      });
    });
    els.modalContent.querySelectorAll(".btn-do-rb").forEach((btn) => {
      btn.addEventListener("click", async () => {
        const path = btn.getAttribute("data-path");
        closeModal();
        const { data } = await apiJson("/api/rollback", {
          method: "POST",
          body: JSON.stringify({ manifest_path: path }),
        });
        appendLog(data.output || data.error || "Rollback done.");
        await refreshAudit();
      });
    });
  });

  document.querySelectorAll(".tab-btn").forEach((btn) => {
    btn.addEventListener("click", () => {
      document.querySelectorAll(".tab-btn").forEach((b) => {
        b.classList.remove("active");
        b.setAttribute("aria-selected", "false");
      });
      btn.classList.add("active");
      btn.setAttribute("aria-selected", "true");
      state.category = btn.getAttribute("data-cat") || "All";
      renderChecklist();
    });
  });

  document.querySelectorAll(".preset-btn").forEach((btn) => {
    btn.addEventListener("click", () => selectByPreset(btn.getAttribute("data-preset")));
  });

  els.searchInput.addEventListener("input", () => {
    state.search = els.searchInput.value;
    renderChecklist();
  });

  document.getElementById("btn-select-drifted").addEventListener("click", () => {
    state.selectedIds.clear();
    visibleRules()
      .filter((r) => r.status !== "Applied" && r.recommended !== false)
      .forEach((r) => state.selectedIds.add(r.id));
    renderChecklist();
  });

  document.getElementById("btn-clear-sel").addEventListener("click", () => {
    state.selectedIds.clear();
    renderChecklist();
  });

  els.masterCheck.addEventListener("change", () => {
    visibleRules().forEach((r) => {
      if (els.masterCheck.checked) state.selectedIds.add(r.id);
      else state.selectedIds.delete(r.id);
    });
    renderChecklist();
  });

  els.tbody.addEventListener("change", (ev) => {
    const chk = ev.target.closest(".rule-chk");
    if (!chk) return;
    const id = chk.getAttribute("data-id");
    if (chk.checked) state.selectedIds.add(id);
    else state.selectedIds.delete(id);
    els.checkedCount.textContent = String(state.selectedIds.size);
  });

  els.tbody.addEventListener("click", async (ev) => {
    const preview = ev.target.closest(".btn-preview");
    if (preview) {
      const id = preview.getAttribute("data-id");
      if (id) runApply([id], true);
      return;
    }
    const copy = ev.target.closest(".btn-copy-cli");
    if (copy) {
      const id = copy.getAttribute("data-id");
      const cmd = `winforge apply ${id} --dry-run`;
      try {
        await navigator.clipboard.writeText(cmd);
        appendLog(`Copied CLI command: ${cmd}`);
      } catch (_err) {
        appendLog(`CLI command: ${cmd}`);
      }
    }
  });

  document.getElementById("btn-clear-log").addEventListener("click", () => {
    els.activityLog.textContent = "Log cleared.";
  });
  document.getElementById("modal-close").addEventListener("click", closeModal);
  document.addEventListener("keydown", (ev) => {
    if (ev.key === "Escape" && !els.modal.hidden) {
      closeModal();
      return;
    }
    if (ev.key === "/" && document.activeElement !== els.searchInput && els.modal.hidden) {
      ev.preventDefault();
      els.searchInput.focus();
    }
  });

  refreshStatus();
  refreshAudit();
  refreshSnapshots();
  startStream();
})();
