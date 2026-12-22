/* OmniMouse Universal Multi-Device Studio
 * Connects @openmouse/protocol (65+ brands) + generic Windows fallback mice
 * inside the native Rust WebView2 shell while keeping Cosmic Byte Sentinel
 * M019 on its verified native backend.
 */

(() => {
  const omniState = {
    devices: [],
    activeId: null,
    client: null,
    status: null,
    loading: false,
    error: null,
    mode: "sentinel", // "sentinel" | "openmouse" | "generic"
    selectionGen: 0,
    zoneDrafts: new Map(), // zoneName -> latest merged lighting zone object
  };

  function el(tag, attrs = {}, children = []) {
    const n = document.createElement(tag);
    for (const [k, v] of Object.entries(attrs)) {
      if (k === "class") n.className = v;
      else if (k === "text") n.textContent = v;
      else if (k === "html") n.innerHTML = v;
      else if (k.startsWith("on") && typeof v === "function") n.addEventListener(k.slice(2), v);
      else if (v !== undefined && v !== null) n.setAttribute(k, String(v));
    }
    for (const c of children) if (c) n.appendChild(c);
    return n;
  }

  function hex(n, len = 4) {
    return (n || 0).toString(16).toUpperCase().padStart(len, "0");
  }

  function universalMouseSvg(accentHex) {
    return `
      <svg viewBox="0 0 220 340" width="184" height="284" aria-hidden="true">
        <defs>
          <linearGradient id="um-shell" x1="15%" y1="0%" x2="85%" y2="100%">
            <stop offset="0%" stop-color="#2A313D"/>
            <stop offset="48%" stop-color="#14181F"/>
            <stop offset="100%" stop-color="#0B0E12"/>
          </linearGradient>
          <linearGradient id="um-top" x1="0%" y1="0%" x2="0%" y2="100%">
            <stop offset="0%" stop-color="#36404F"/>
            <stop offset="100%" stop-color="#1A2029"/>
          </linearGradient>
          <radialGradient id="um-glow" cx="50%" cy="68%" r="42%">
            <stop offset="0%" stop-color="${accentHex}" stop-opacity="0.48"/>
            <stop offset="100%" stop-color="${accentHex}" stop-opacity="0"/>
          </radialGradient>
          <filter id="um-blur" filterUnits="userSpaceOnUse" x="50" y="30" width="120" height="270">
            <feGaussianBlur stdDeviation="10"/>
          </filter>
        </defs>
        <ellipse cx="110" cy="312" rx="68" ry="12" fill="rgba(0,0,0,0.65)"/>
        <rect x="40" y="28" width="140" height="266" rx="70" fill="url(#um-shell)" stroke="rgba(255,255,255,0.14)" stroke-width="1.5"/>
        <path d="M44 128 C44 68 72 30 110 30 C148 30 176 68 176 128 L176 138 L44 138 Z" fill="url(#um-top)"/>
        <line x1="110" y1="30" x2="110" y2="138" stroke="rgba(0,0,0,0.65)" stroke-width="3"/>
        <line x1="44" y1="138" x2="176" y2="138" stroke="rgba(0,0,0,0.65)" stroke-width="3"/>
        <rect x="98" y="60" width="24" height="52" rx="12" fill="#0B0D11" stroke="${accentHex}" stroke-width="2.5"/>
        <rect x="104" y="70" width="12" height="32" rx="6" fill="${accentHex}" opacity="0.72" filter="url(#um-blur)"/>
        <circle cx="110" cy="214" r="56" fill="url(#um-glow)"/>
        <path d="M84 252 Q110 272 136 252" fill="none" stroke="${accentHex}" stroke-width="3.5" stroke-linecap="round" opacity="0.82"/>
      </svg>`;
  }

  function renderDevicePicker() {
    const sel = document.getElementById("device-switcher");
    if (!sel) return;
    sel.innerHTML = "";
    if (!omniState.devices.length) {
      sel.appendChild(el("option", { value: "", text: "No mice detected" }));
      const meta = document.getElementById("device-switcher-meta");
      if (meta) meta.textContent = "Connect a mouse and click Rescan";
      const badge = document.getElementById("device-count-badge");
      if (badge) badge.textContent = "0";
      return;
    }
    for (const d of omniState.devices) {
      const opt = el("option", { value: d.id, text: d.name });
      if (d.id === omniState.activeId) opt.selected = true;
      sel.appendChild(opt);
    }
    const meta = document.getElementById("device-switcher-meta");
    const active = omniState.devices.find((d) => d.id === omniState.activeId);
    if (meta) {
      meta.textContent = active
        ? `${active.badge} · ${active.subtitle}`
        : "Universal mode · Windows controls";
    }
    const badge = document.getElementById("device-count-badge");
    if (badge) badge.textContent = String(omniState.devices.length);
  }

  function setUiMode(mode, entry = null) {
    omniState.mode = mode;
    const isSentinel = mode === "sentinel";
    const shell = document.getElementById("shell");
    shell?.classList.toggle("is-universal", !isSentinel);

    const uniView = document.getElementById("page-universal");
    if (isSentinel) {
      uniView?.classList.remove("is-active");
      document.getElementById("nav")?.querySelectorAll(".nav-item").forEach((b) => {
        const pg = b.dataset.page;
        if (pg && pg !== "universal") b.classList.remove("hidden");
      });
      document.querySelector(".nav-item[data-page='universal']")?.classList.add("hidden");
      document.getElementById("btn-apply-all")?.classList.remove("hidden");
      document.getElementById("btn-save-exit")?.classList.remove("hidden");
      document.getElementById("profile-select")?.closest(".select-wrap")?.classList.remove("hidden");
      document.getElementById("auto-apply-toggle")?.closest("label")?.classList.remove("hidden");
      document.getElementById("device-title").textContent = "Cosmic Byte Sentinel";
      document.getElementById("badge-model").textContent = "M019 · PMW3325";
      const cb = document.getElementById("crumb-brand");
      if (cb) cb.textContent = "Cosmic Byte Sentinel";
      if (typeof window.setPage === "function") window.setPage("overview");
    } else {
      // Hide Sentinel-only tabs, show Universal Studio + Performance (oscilloscope) + Windows & HID
      document.getElementById("nav")?.querySelectorAll(".nav-item").forEach((b) => {
        const pg = b.dataset.page;
        const keep = pg === "universal" || pg === "performance" || pg === "system";
        b.classList.toggle("hidden", !keep);
        b.classList.toggle("is-active", pg === "universal");
      });
      document.querySelectorAll(".page").forEach((p) => p.classList.remove("is-active"));
      uniView?.classList.add("is-active");
      document.getElementById("btn-apply-all")?.classList.add("hidden");
      document.getElementById("btn-save-exit")?.classList.add("hidden");
      document.getElementById("profile-select")?.closest(".select-wrap")?.classList.add("hidden");
      document.getElementById("auto-apply-toggle")?.closest("label")?.classList.add("hidden");
      document.getElementById("pending-bar")?.classList.add("hidden");
      document.getElementById("crumb-page").textContent = entry?.kind === "openmouse" ? entry.brand : "Universal";
      const cb = document.getElementById("crumb-brand");
      if (cb) cb.textContent = entry?.name || "Universal Mouse";
      document.getElementById("device-title").textContent = entry?.name || "Universal Mouse";
      document.getElementById("badge-model").textContent = entry?.kind === "openmouse"
        ? `OpenMouse · ${entry.brand}`
        : `${hex(entry?.vendorId)}:${hex(entry?.productId)} · Universal`;
      document.getElementById("badge-sleep")?.classList.add("hidden");
      document.getElementById("badge-offline")?.classList.add("hidden");
    }
  }

  function makeToggleRow(title, desc, checked, onToggle) {
    const sw = el("button", {
      type: "button",
      class: "switch",
      role: "switch",
      "aria-checked": String(!!checked),
      "aria-label": title,
    });
    sw.addEventListener("click", () => onToggle(!checked, sw));
    return el("div", { class: "setting-row" }, [
      el("div", { class: "setting-meta" }, [
        el("span", { class: "setting-title", text: title }),
        el("span", { class: "setting-desc", text: desc }),
      ]),
      sw,
    ]);
  }

  async function runDriverWrite(label, fn) {
    try {
      await fn();
      if (typeof showToast === "function") showToast(`${label} updated`, true);
      await refreshActiveOpenMouse();
    } catch (e) {
      if (typeof showToast === "function") showToast(`${label} failed: ${e.message || e}`, false);
    }
  }

  async function copyHidDiagnostics(entry) {
    try {
      const all = await window.__omniHid.listRaw();
      const subset = entry?.vendorId
        ? all.filter((d) => d.vendorId === entry.vendorId && d.productId === entry.productId)
        : all;
      const payload = JSON.stringify({ app: "OmniMouse", version: "1.2.0", capturedAt: new Date().toISOString(), target: entry ? `${hex(entry.vendorId)}:${hex(entry.productId)}` : "all", interfaces: subset }, null, 2);
      await navigator.clipboard.writeText(payload);
      if (typeof showToast === "function") showToast(`Copied ${subset.length} HID descriptor(s) to clipboard`, true);
    } catch (e) {
      if (typeof showToast === "function") showToast(`Copy failed: ${e.message || e}`, false);
    }
  }

  async function exportHidDiagnostics(entry) {
    try {
      const all = await window.__omniHid.listRaw();
      const subset = entry?.vendorId
        ? all.filter((d) => d.vendorId === entry.vendorId && d.productId === entry.productId)
        : all;
      const payload = JSON.stringify({ app: "OmniMouse", version: "1.2.0", capturedAt: new Date().toISOString(), target: entry ? `${hex(entry.vendorId)}:${hex(entry.productId)}` : "all", interfaces: subset }, null, 2);
      const blob = new Blob([payload], { type: "application/json" });
      const a = document.createElement("a");
      a.href = URL.createObjectURL(blob);
      a.download = `omnimouse-hid-${entry ? hex(entry.vendorId) + "-" + hex(entry.productId) : "all"}.json`;
      a.click();
      setTimeout(() => URL.revokeObjectURL(a.href), 1500);
      if (typeof showToast === "function") showToast(`Exported ${subset.length} HID descriptor(s)`, true);
    } catch (e) {
      if (typeof showToast === "function") showToast(`Export failed: ${e.message || e}`, false);
    }
  }

  function renderEmptyState() {
    const mount = document.getElementById("universal-mount");
    if (!mount) return;
    mount.innerHTML = "";
    mount.appendChild(el("div", { class: "panel empty-stage" }, [
      el("div", { class: "empty-icon", html: `<svg viewBox="0 0 24 24" width="24" height="24" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"><rect x="6" y="3" width="12" height="18" rx="6"/><line x1="12" y1="7" x2="12" y2="10"/></svg>` }),
      el("h2", { text: "No supported mouse detected" }),
      el("p", { text: "Plug in a wired USB or 2.4 GHz wireless mouse receiver, then rescan. OmniMouse supports 65+ brands and Windows system controls." }),
      el("div", { class: "btn-row" }, [
        el("button", { class: "om-btn is-sm is-primary", text: "Rescan devices", onclick: () => scanAllDevices(true) }),
        el("button", { class: "om-btn is-sm", text: "Windows mouse controls", onclick: () => window.setPage("system") }),
      ]),
    ]));
  }

  function renderUniversalBody(entry) {
    const mount = document.getElementById("universal-mount");
    if (!mount) return;
    if (!entry) { renderEmptyState(); return; }
    mount.innerHTML = "";
    const accent = getComputedStyle(document.documentElement).getPropertyValue("--accent").trim() || "#3ec1e0";

    if (entry.kind === "generic") {
      mount.appendChild(el("div", { class: "hero-grid" }, [
        el("div", { class: "device-stage" }, [
          el("div", { class: "stage-header" }, [
            el("span", { class: "stage-conn" }, [el("span", { class: "status-dot is-ok" }), el("span", { text: "Connected · Generic HID" })]),
            el("span", { class: "mono stage-id", text: `${hex(entry.vendorId)}:${hex(entry.productId)}` }),
          ]),
          el("div", { class: "mouse-mount", html: universalMouseSvg(accent) }),
          el("div", { class: "stage-footer" }, [
            el("span", { class: "stage-hint", text: "No vendor protocol matched — OS controls active" }),
          ]),
        ]),
        el("div", { class: "workspace" }, [
          el("div", { class: "panel is-lit" }, [
            el("div", { class: "panel-head" }, [
              el("div", {}, [
                el("h2", { text: entry.name }),
                el("p", { text: "This mouse works universally with Windows controls, polling oscilloscope, and read-only HID diagnostics." }),
              ]),
            ]),
            el("div", { class: "cap-grid" }, [
              el("div", { class: "hid-item" }, [el("strong", { text: "Vendor : Product" }), el("div", { class: "setting-desc mono", text: `${hex(entry.vendorId)}:${hex(entry.productId)}` })]),
              el("div", { class: "hid-item" }, [el("strong", { text: "Manufacturer" }), el("div", { class: "setting-desc", text: entry.brand || "Unknown" })]),
              el("div", { class: "hid-item" }, [el("strong", { text: "HID Interfaces" }), el("div", { class: "setting-desc", text: `${entry.interfaces?.length || 1} collection(s)` })]),
            ]),
            el("div", { class: "btn-row wrap top-gap" }, [
              el("button", { class: "om-btn is-sm is-primary", text: "Windows mouse controls", onclick: () => window.setPage("system") }),
              el("button", { class: "om-btn is-sm", text: "Polling oscilloscope", onclick: () => window.setPage("performance") }),
              el("button", { class: "om-btn is-sm", text: "Export HID JSON", onclick: () => exportHidDiagnostics(entry) }),
              el("button", { class: "om-btn is-sm", text: "Copy HID JSON", onclick: () => copyHidDiagnostics(entry) }),
            ]),
          ]),
          el("div", { class: "panel" }, [
            el("div", { class: "panel-head" }, [
              el("div", {}, [
                el("h2", { text: "Want native support for this mouse?" }),
                el("p", { text: "Export the read-only HID descriptor JSON above and attach it to a GitHub issue so we can verify its vendor protocol safely." }),
              ]),
            ]),
            el("div", { class: "setting-desc", text: "OmniMouse ships verified drivers for 65+ brands via OpenMouse (Logitech, Razer, SteelSeries, Pulsar, Lamzu, ATK, VGN, MCHOSE, Glorious, Keychron, Endgame Gear, HyperX, ASUS, Redragon, and more) — plus Cosmic Byte Sentinel (M019)." }),
          ]),
        ]),
      ]));
      return;
    }

    // OpenMouse 65+ brand driver UI
    const st = omniState.status;
    const cl = omniState.client;
    const leftStage = el("div", { class: "device-stage" }, [
      el("div", { class: "stage-header" }, [
        el("span", { class: "stage-conn" }, [
          el("span", { class: `status-dot ${omniState.error ? "is-bad" : st ? "is-ok" : "is-warn"}` }),
          el("span", { text: st?.connectionType || (omniState.loading ? "Reading device…" : "Connected") }),
        ]),
        el("span", { class: "mono stage-id", text: `${hex(entry.vendorId)}:${hex(entry.productId)}` }),
      ]),
      el("div", { class: "mouse-mount", html: universalMouseSvg(st?.dpiStageColors?.[st.activeDpiStage ?? 0] || accent) }),
      el("div", { class: "stage-footer" }, [
        el("span", { class: "stage-hint", text: `OpenMouse driver · ${entry.brand} (AGPL-3.0)` }),
        el("button", { class: "om-btn is-sm", text: "Refresh status", onclick: refreshActiveOpenMouse }),
      ]),
    ]);

    const ws = el("div", { class: "workspace" });

    if (omniState.loading && !st) {
      ws.appendChild(el("div", { class: "panel" }, [el("div", { class: "setting-desc", text: `Querying ${entry.brand} HID protocol…` })]));
      mount.appendChild(el("div", { class: "hero-grid" }, [leftStage, ws]));
      return;
    }

    if (omniState.error && !st) {
      ws.appendChild(el("div", { class: "panel" }, [
        el("div", { class: "panel-head" }, [el("div", {}, [el("h2", { text: "Driver read failed" }), el("p", { text: omniState.error })])]),
        el("div", { class: "btn-row wrap" }, [
          el("button", { class: "om-btn is-sm is-primary", text: "Retry read", onclick: refreshActiveOpenMouse }),
          el("button", { class: "om-btn is-sm", text: "Export HID diagnostics", onclick: () => exportHidDiagnostics(entry) }),
          el("button", { class: "om-btn is-sm", text: "Windows mouse controls", onclick: () => window.setPage("system") }),
        ]),
      ]));
      mount.appendChild(el("div", { class: "hero-grid" }, [leftStage, ws]));
      return;
    }

    // KPI row
    const kpis = el("div", { class: "figure-grid" }, [
      el("div", { class: "panel figure-tile" }, [
        el("div", { class: "fig-label", text: "Battery" }),
        el("div", { class: "fig-value", html: st?.batteryPercent != null ? `${st.batteryPercent}<span class="fig-unit">%</span>` : "–" }),
        el("div", { class: "fig-meta", text: st?.batteryVoltageMv ? `${st.batteryVoltageMv} mV · ${st.batteryState}` : (st?.batteryState || "Not reported") }),
      ]),
      el("div", { class: "panel figure-tile" }, [
        el("div", { class: "fig-label", text: "Active DPI" }),
        el("div", { class: "fig-value", html: st?.dpi ? `${st.dpi}<span class="fig-unit">DPI</span>` : "–" }),
        el("div", { class: "fig-meta", text: st?.supportsSeparateDpiAxes && st?.dpiY ? `Y: ${st.dpiY} DPI` : (st?.activeDpiStage != null ? `Stage ${st.activeDpiStage + 1}` : "Hardware value") }),
      ]),
      el("div", { class: "panel figure-tile" }, [
        el("div", { class: "fig-label", text: "Polling rate" }),
        el("div", { class: "fig-value", html: st?.pollingRateHz ? `${st.pollingRateHz}<span class="fig-unit">Hz</span>` : "–" }),
        el("div", { class: "fig-meta", text: st?.connectionDetail || "Active link" }),
      ]),
      el("div", { class: "panel figure-tile" }, [
        el("div", { class: "fig-label", text: "Firmware" }),
        el("div", { class: "fig-value fig-text", text: st?.firmware?.[0] || entry.brand }),
        el("div", { class: "fig-meta", text: st?.modelId || "OpenMouse driver" }),
      ]),
    ]);
    ws.appendChild(kpis);

    // DPI card
    if (st && (st.dpi || (Array.isArray(st.dpiStages) && st.dpiStages.length))) {
      const card = el("div", { class: "panel" }, [
        el("div", { class: "panel-head" }, [el("div", {}, [el("h2", { text: "Sensitivity & DPI" }), el("p", { text: "Controls shown strictly match this driver's capabilities" })])]),
      ]);
      if (Array.isArray(st.dpiStages) && st.dpiStages.length) {
        const row = el("div", { class: "dpi-chip-row" });
        const uiHints = st.ui || st.uiHints || {};
        const min = uiHints.dpiStageEditor?.minDpi ?? 100;
        const max = uiHints.dpiStageEditor?.maxDpi ?? 26000;
        const step = uiHints.dpiStageEditor?.stepDpi ?? 50;
        const canEditVal = typeof cl?.setDpiStageValue === "function";
        const canEditCol = typeof cl?.setDpiStageColor === "function";

        st.dpiStages.forEach((val, idx) => {
          const b = el("button", { class: `dpi-chip ${idx === st.activeDpiStage ? "is-active" : ""}` });
          const col = st.dpiStageColors?.[idx] || accent;
          b.innerHTML = `<span class="dpi-chip-top"><span class="dpi-chip-swatch" style="background:${col}"></span>S${idx + 1}</span><span class="dpi-chip-val mono">${val}</span>`;
          if (typeof cl?.setActiveDpiStage === "function") {
            b.onclick = () => runDriverWrite(`DPI stage ${idx + 1}`, () => cl.setActiveDpiStage(idx));
          } else if (typeof cl?.setDpi === "function") {
            b.onclick = () => runDriverWrite(`DPI ${val}`, () => cl.setDpi(val));
          }
          row.appendChild(b);
        });
        card.appendChild(row);

        if (canEditVal || canEditCol) {
          const editGrid = el("div", { class: "dpi-stage-editor" });
          st.dpiStages.forEach((val, idx) => {
            const cell = el("div", { class: `dpi-stage-cell ${idx === st.activeDpiStage ? "is-active" : ""}` });
            cell.appendChild(el("span", { class: "dpi-stage-lbl mono", text: `S${idx + 1}` }));
            if (canEditVal) {
              const inp = el("input", {
                type: "number",
                class: "om-input mono dpi-stage-in",
                "aria-label": `Stage ${idx + 1} DPI value`,
                min,
                max,
                step,
                value: val,
              });
              inp.onchange = () => {
                const next = Math.max(min, Math.min(max, Math.round((parseInt(inp.value, 10) || val) / step) * step));
                inp.value = String(next);
                runDriverWrite(`Stage ${idx + 1} → ${next} DPI`, () => cl.setDpiStageValue(idx, next));
              };
              cell.appendChild(inp);
            }
            if (canEditCol) {
              const cp = el("input", {
                type: "color",
                class: "color-input dpi-stage-col",
                "aria-label": `Stage ${idx + 1} LED color`,
                value: /^#[0-9a-f]{6}$/i.test(st.dpiStageColors?.[idx] || "") ? st.dpiStageColors[idx] : accent,
              });
              cp.onchange = () => runDriverWrite(`Stage ${idx + 1} color`, () => cl.setDpiStageColor(idx, cp.value));
              cell.appendChild(cp);
            }
            editGrid.appendChild(cell);
          });
          card.appendChild(editGrid);
        }
      }
      if (typeof cl?.setDpi === "function") {
        const uiHints = st.ui || st.uiHints || {};
        const min = uiHints.dpiStageEditor?.minDpi ?? 100;
        const max = uiHints.dpiStageEditor?.maxDpi ?? 26000;
        const step = uiHints.dpiStageEditor?.stepDpi ?? 50;
        const slider = el("input", {
          type: "range",
          class: "om-range top-gap",
          "aria-label": "Direct DPI",
          min,
          max,
          step,
          value: st.dpi || 800,
        });
        const readout = el("span", { class: "mono readout-pill", text: `${st.dpi || 800} DPI` });
        slider.oninput = () => { readout.textContent = `${slider.value} DPI`; };
        slider.onchange = () => runDriverWrite(`DPI ${slider.value}`, () => cl.setDpi(parseInt(slider.value, 10)));
        card.appendChild(el("div", { class: "setting-row is-stack" }, [
          el("div", { class: "setting-head-inline" }, [el("span", { class: "setting-title", text: st.supportsSeparateDpiAxes ? "DPI (X axis)" : "Direct DPI" }), readout]),
          slider,
        ]));
        if (st.supportsSeparateDpiAxes && typeof cl?.setDpiStageAxes === "function" && st.activeDpiStage != null) {
          const yVal = st.dpiY || st.dpi || 800;
          const ySlider = el("input", {
            type: "range",
            class: "om-range top-gap",
            "aria-label": "Direct DPI Y axis",
            min,
            max,
            step,
            value: yVal,
          });
          const yReadout = el("span", { class: "mono readout-pill", text: `${yVal} DPI` });
          ySlider.oninput = () => { yReadout.textContent = `${ySlider.value} DPI`; };
          ySlider.onchange = () => runDriverWrite(
            `Y DPI ${ySlider.value}`,
            () => cl.setDpiStageAxes(st.activeDpiStage, st.dpi || parseInt(ySlider.value, 10), parseInt(ySlider.value, 10))
          );
          card.appendChild(el("div", { class: "setting-row is-stack" }, [
            el("div", { class: "setting-head-inline" }, [el("span", { class: "setting-title", text: "DPI (Y axis)" }), yReadout]),
            ySlider,
          ]));
        }
      }
      ws.appendChild(card);
    }

    // Polling rate card
    if (st && Array.isArray(st.supportedPollingRates) && st.supportedPollingRates.length && typeof cl?.setPollingRate === "function") {
      const seg = el("div", { class: "segmented is-wide" });
      for (const hz of st.supportedPollingRates) {
        const b = el("button", { class: `seg-btn ${hz === st.pollingRateHz ? "is-active" : ""}`, text: `${hz} Hz` });
        b.onclick = () => runDriverWrite(`Polling ${hz} Hz`, () => cl.setPollingRate(hz));
        seg.appendChild(b);
      }
      ws.appendChild(el("div", { class: "panel" }, [
        el("div", { class: "panel-head" }, [el("div", {}, [el("h2", { text: "Polling rate" }), el("p", { text: (st.ui || st.uiHints)?.pollingNote || "Higher Hz reduces latency but uses more wireless battery." })])]),
        seg,
      ]));
    }

    // Sensor, feel & scroll card (feature-detected strictly)
    const sensorCard = el("div", { class: "panel" }, [
      el("div", { class: "panel-head" }, [el("div", {}, [el("h2", { text: "Sensor, power & scroll" }), el("p", { text: "Only settings exposed by this mouse's firmware appear here" })])]),
    ]);
    let hasSensorControl = false;

    if (st?.liftOffDistance && typeof cl?.setLiftOffDistance === "function") {
      hasSensorControl = true;
      const choices = st.supportedLiftOffDistances?.length ? st.supportedLiftOffDistances : ["Low", "Medium", "High"];
      const seg = el("div", { class: "segmented" });
      for (const c of choices) {
        const b = el("button", { class: `seg-btn ${c === st.liftOffDistance ? "is-active" : ""}`, text: c });
        b.onclick = () => runDriverWrite(`LOD ${c}`, () => cl.setLiftOffDistance(c));
        seg.appendChild(b);
      }
      sensorCard.appendChild(el("div", { class: "setting-row" }, [el("div", { class: "setting-meta" }, [el("span", { class: "setting-title", text: "Lift-off distance" })]), seg]));
    }
    if (st?.debounceMs != null && typeof cl?.setDebounceTime === "function") {
      hasSensorControl = true;
      const inp = el("input", {
        type: "number",
        class: "om-input mono",
        "aria-label": "Debounce (ms)",
        min: 0,
        max: 30,
        value: st.debounceMs,
        style: "width:84px",
      });
      inp.onchange = () => runDriverWrite("Debounce", () => cl.setDebounceTime(parseInt(inp.value, 10) || 0));
      sensorCard.appendChild(el("div", { class: "setting-row" }, [el("div", { class: "setting-meta" }, [el("span", { class: "setting-title", text: "Debounce (ms)" })]), inp]));
    }
    if (st?.motionSync != null && typeof cl?.setMotionSync === "function") {
      hasSensorControl = true;
      sensorCard.appendChild(makeToggleRow("Motion Sync", "Synchronizes sensor frames to USB polling", st.motionSync, (v) => runDriverWrite("Motion Sync", () => cl.setMotionSync(v))));
    }
    if (st?.angleSnapping != null && typeof cl?.setAngleSnapping === "function") {
      hasSensorControl = true;
      sensorCard.appendChild(makeToggleRow("Angle snapping", "Straightens horizontal/vertical mouse lines", st.angleSnapping, (v) => runDriverWrite("Angle snapping", () => cl.setAngleSnapping(v))));
    }
    if (st?.rippleControl != null && typeof cl?.setRippleControl === "function") {
      hasSensorControl = true;
      sensorCard.appendChild(makeToggleRow("Ripple control", "Smooths sensor jitter at high DPI", st.rippleControl, (v) => runDriverWrite("Ripple control", () => cl.setRippleControl(v))));
    }
    if (st?.hiResScroll != null && typeof cl?.setHiResScroll === "function") {
      hasSensorControl = true;
      sensorCard.appendChild(makeToggleRow("Hi-Res scroll", "Smooth pixel-level wheel scrolling", st.hiResScroll, (v) => runDriverWrite("Hi-Res scroll", () => cl.setHiResScroll(v))));
    }
    if (st?.invertScroll != null && typeof cl?.setInvertScroll === "function") {
      hasSensorControl = true;
      sensorCard.appendChild(makeToggleRow("Invert scroll", "Reverse vertical scroll direction", st.invertScroll, (v) => runDriverWrite("Invert scroll", () => cl.setInvertScroll(v))));
    }
    if (st?.sleepMinutes != null && typeof cl?.setSleepTimer === "function") {
      hasSensorControl = true;
      const inp = el("input", { type: "number", class: "om-input mono", "aria-label": "Sleep timeout (minutes)", min: 1, max: 60, value: st.sleepMinutes, style: "width:84px" });
      inp.onchange = () => runDriverWrite("Sleep timer", () => cl.setSleepTimer(Math.max(1, Math.min(60, parseInt(inp.value, 10) || 1))));
      sensorCard.appendChild(el("div", { class: "setting-row" }, [el("div", { class: "setting-meta" }, [el("span", { class: "setting-title", text: "Sleep timeout (min)" })]), inp]));
    } else if (st?.sleepSeconds != null && typeof cl?.setSleepTimeout === "function") {
      hasSensorControl = true;
      const mins = Math.max(1, Math.round(st.sleepSeconds / 60));
      const inp = el("input", { type: "number", class: "om-input mono", "aria-label": "Sleep timeout (minutes)", min: 1, max: 60, value: mins, style: "width:84px" });
      inp.onchange = () => runDriverWrite("Sleep timer", () => cl.setSleepTimeout(Math.max(60, Math.min(3600, (parseInt(inp.value, 10) || 1) * 60))));
      sensorCard.appendChild(el("div", { class: "setting-row" }, [el("div", { class: "setting-meta" }, [el("span", { class: "setting-title", text: "Sleep timeout (min)" })]), inp]));
    }
    if (hasSensorControl) ws.appendChild(sensorCard);

    // Lighting zones
    const zones = st?.lightingZones?.length ? st.lightingZones : (st?.lighting ? [st.lighting] : []);
    if (zones.length && typeof cl?.setLighting === "function") {
      const lCard = el("div", { class: "panel" }, [
        el("div", { class: "panel-head" }, [el("div", {}, [el("h2", { text: "RGB lighting" }), el("p", { text: zones[0].writeOnly ? "Write-only firmware — effect shows last written value" : "Per-zone hardware lighting" })])]),
      ]);
      for (const z of zones) {
        const zKey = z.zone || "default";
        const zoneLabel = z.zone || "Main zone";
        const applyZonePatch = (label, patch) => {
          const prev = omniState.zoneDrafts.get(zKey);
          const base = prev || z;
          const next = { ...base, ...patch };
          omniState.zoneDrafts.set(zKey, next);
          return runDriverWrite(label, async () => {
            try {
              await cl.setLighting(next);
            } catch (e) {
              if (omniState.zoneDrafts.get(zKey) === next) {
                if (prev) omniState.zoneDrafts.set(zKey, prev);
                else omniState.zoneDrafts.delete(zKey);
              }
              throw e;
            }
          });
        };
        const curDraft = omniState.zoneDrafts.get(zKey) || z;
        const modeRow = el("div", { class: "mode-grid" });
        for (const m of z.modes || []) {
          const b = el("button", { class: `mode-tile ${m === curDraft.mode ? "is-active" : ""}`, text: m });
          b.onclick = () => applyZonePatch(`${zoneLabel} → ${m}`, { mode: m });
          modeRow.appendChild(b);
        }
        lCard.appendChild(el("div", { class: "setting-row is-stack" }, [
          el("span", { class: "setting-title", text: zoneLabel }),
          modeRow,
        ]));
        if (curDraft.color && z.colorModes?.includes(curDraft.mode)) {
          const cp = el("input", {
            type: "color",
            class: "color-input",
            "aria-label": `${zoneLabel} color`,
            value: curDraft.color,
          });
          cp.onchange = () => applyZonePatch(`${zoneLabel} color`, { color: cp.value });
          lCard.appendChild(el("div", { class: "setting-row" }, [el("span", { class: "setting-title", text: "Color" }), cp]));
        }
        if (curDraft.brightness != null && Array.isArray(z.brightnessLevels) && z.brightnessLevels.length > 1) {
          const seg = el("div", { class: "segmented" });
          z.brightnessLevels.slice(0, 6).forEach((lvl) => {
            const b = el("button", { class: `seg-btn ${lvl === curDraft.brightness ? "is-active" : ""}`, text: String(lvl) });
            b.onclick = () => applyZonePatch(`${zoneLabel} brightness`, { brightness: lvl });
            seg.appendChild(b);
          });
          lCard.appendChild(el("div", { class: "setting-row" }, [el("span", { class: "setting-title", text: "Brightness" }), seg]));
        } else if (typeof curDraft.brightness === "number" && (!z.brightnessModes || z.brightnessModes.includes(curDraft.mode))) {
          const maxB = curDraft.brightness > 10 ? (curDraft.brightness > 100 ? 255 : 100) : 10;
          const bSlider = el("input", { type: "range", class: "om-range", "aria-label": `${zoneLabel} brightness`, min: 0, max: maxB, step: 1, value: curDraft.brightness });
          const bRead = el("span", { class: "mono readout-pill", text: String(curDraft.brightness) });
          if (typeof setRangeFill === "function") setRangeFill(bSlider);
          bSlider.oninput = () => { bRead.textContent = bSlider.value; if (typeof setRangeFill === "function") setRangeFill(bSlider); };
          bSlider.onchange = () => applyZonePatch(`${zoneLabel} brightness`, { brightness: parseInt(bSlider.value, 10) });
          lCard.appendChild(el("div", { class: "setting-row is-stack" }, [el("div", { class: "setting-head-inline" }, [el("span", { class: "setting-title", text: "Brightness" }), bRead]), bSlider]));
        }
        if (curDraft.speed != null && Array.isArray(z.speedLevels) && z.speedLevels.length > 1) {
          const seg = el("div", { class: "segmented" });
          z.speedLevels.slice(0, 6).forEach((lvl) => {
            const b = el("button", { class: `seg-btn ${lvl === curDraft.speed ? "is-active" : ""}`, text: String(lvl) });
            b.onclick = () => applyZonePatch(`${zoneLabel} speed`, { speed: lvl });
            seg.appendChild(b);
          });
          lCard.appendChild(el("div", { class: "setting-row" }, [el("span", { class: "setting-title", text: "Speed" }), seg]));
        } else if (typeof curDraft.speed === "number" && (!z.speedModes || z.speedModes.includes(curDraft.mode))) {
          const maxS = curDraft.speed > 10 ? 100 : 10;
          const sSlider = el("input", { type: "range", class: "om-range", "aria-label": `${zoneLabel} speed`, min: 0, max: maxS, step: 1, value: curDraft.speed });
          const sRead = el("span", { class: "mono readout-pill", text: String(curDraft.speed) });
          if (typeof setRangeFill === "function") setRangeFill(sSlider);
          sSlider.oninput = () => { sRead.textContent = sSlider.value; if (typeof setRangeFill === "function") setRangeFill(sSlider); };
          sSlider.onchange = () => applyZonePatch(`${zoneLabel} speed`, { speed: parseInt(sSlider.value, 10) });
          lCard.appendChild(el("div", { class: "setting-row is-stack" }, [el("div", { class: "setting-head-inline" }, [el("span", { class: "setting-title", text: "Speed" }), sRead]), sSlider]));
        }
      }
      ws.appendChild(lCard);
    }

    // Notice / Diagnostics footer
    ws.appendChild(el("div", { class: "panel" }, [
      el("div", { class: "panel-head" }, [
        el("div", {}, [
          el("h2", { text: "Driver info & tools" }),
          el("p", { text: (st?.ui || st?.uiHints)?.statusNote || "Powered by @openmouse/protocol (AGPL-3.0) over native Win32 HID." }),
        ]),
        el("div", { class: "btn-row" }, [
          el("button", { class: "om-btn is-sm", text: "Copy JSON", onclick: () => copyHidDiagnostics(entry) }),
          el("button", { class: "om-btn is-sm", text: "Export HID JSON", onclick: () => exportHidDiagnostics(entry) }),
        ]),
      ]),
    ]));

    mount.appendChild(el("div", { class: "hero-grid" }, [leftStage, ws]));
  }

  async function refreshActiveOpenMouse() {
    const entry = omniState.devices.find((d) => d.id === omniState.activeId);
    if (!entry || entry.kind !== "openmouse") return;
    const gen = omniState.selectionGen;
    const entryId = entry.id;
    omniState.loading = true;
    omniState.error = null;
    renderUniversalBody(entry);
    let cl = omniState.client;
    try {
      if (!cl) {
        cl = window.__omniHid.createClient(entry);
        omniState.client = cl;
      }
      if (!cl) {
        throw new Error("Could not initialize OpenMouse driver client");
      }
      const nextStatus = await cl.readStatus();
      if (gen !== omniState.selectionGen || omniState.activeId !== entryId || omniState.client !== cl) {
        return;
      }
      omniState.status = nextStatus;
      omniState.zoneDrafts.clear();
      const zones = nextStatus?.lightingZones?.length ? nextStatus.lightingZones : (nextStatus?.lighting ? [nextStatus.lighting] : []);
      for (const z of zones) {
        omniState.zoneDrafts.set(z.zone || "default", { ...z });
      }
      omniState.loading = false;
      renderUniversalBody(entry);
    } catch (e) {
      if (gen !== omniState.selectionGen || omniState.activeId !== entryId || omniState.client !== cl) {
        return;
      }
      omniState.loading = false;
      omniState.error = e.message || String(e);
      renderUniversalBody(entry);
    }
  }

  async function selectDevice(id) {
    const prevClient = omniState.client;
    const gen = ++omniState.selectionGen;
    omniState.client = null;
    omniState.status = null;
    omniState.error = null;
    omniState.zoneDrafts.clear();
    omniState.activeId = id;
    renderDevicePicker();
    if (prevClient?.close) {
      try { await prevClient.close(); } catch {}
    }
    if (gen !== omniState.selectionGen) return;

    const entry = omniState.devices.find((d) => d.id === id);
    if (!entry) return;
    if (entry.kind === "sentinel") {
      setUiMode("sentinel", entry);
    } else if (entry.kind === "openmouse") {
      setUiMode("openmouse", entry);
      await refreshActiveOpenMouse();
    } else {
      setUiMode("generic", entry);
      renderUniversalBody(entry);
    }
  }

  function loadProtocolBundleOnce() {
    if (window.OpenMouseProtocol) return Promise.resolve();
    return new Promise((resolve) => {
      const s = document.createElement("script");
      s.src = "./protocol/om-protocol.js";
      s.async = true;
      s.onload = () => resolve();
      s.onerror = () => resolve();
      document.head.appendChild(s);
    });
  }

  async function scanAllDevices(autoPick = false) {
    if (!window.__omniHid) return;
    await loadProtocolBundleOnce();
    try {
      omniState.devices = await window.__omniHid.discoverMice();
      if (autoPick || !omniState.devices.some((d) => d.id === omniState.activeId)) {
        const first = omniState.devices[0];
        omniState.activeId = first?.id || null;
        renderDevicePicker();
        if (!first) {
          setUiMode("generic", null);
          renderEmptyState();
        } else if (first.kind !== "sentinel") {
          await selectDevice(first.id);
        } else {
          setUiMode("sentinel", first);
        }
      } else {
        renderDevicePicker();
      }
    } catch (e) {
      console.warn("OmniMouse discovery error:", e);
    }
  }

  document.addEventListener("DOMContentLoaded", () => {
    // Wrap global setPage so nav buttons stay coherent in universal mode
    const origSetPage = window.setPage;
    if (typeof origSetPage === "function") {
      window.setPage = (page) => {
        if (page === "universal") {
          document.querySelectorAll(".nav-item").forEach((n) => n.classList.toggle("is-active", n.dataset.page === "universal"));
          document.querySelectorAll(".page").forEach((p) => p.classList.toggle("is-active", p.dataset.page === "universal"));
          const entry = omniState.devices.find((d) => d.id === omniState.activeId);
          document.getElementById("crumb-page").textContent = entry?.kind === "openmouse" ? entry.brand : "Universal";
          return;
        }
        origSetPage(page);
      };
    }

    document.getElementById("device-switcher")?.addEventListener("change", (e) => selectDevice(e.target.value));
    document.getElementById("btn-rescan")?.addEventListener("click", () => scanAllDevices(false));
    document.getElementById("btn-sys-rescan")?.addEventListener("click", () => scanAllDevices(false));

    // Run universal discovery right after initial Sentinel IPC settles
    setTimeout(() => scanAllDevices(true), 400);
  });

  window.__omniStudio = {
    scanAllDevices,
    selectDevice,
    exportHidDiagnostics,
    copyHidDiagnostics,
    getDevices: () => omniState.devices.map((d) => ({ id: d.id, name: d.name, brand: d.brand, kind: d.kind })),
    getActiveId: () => omniState.activeId,
    getActiveDpi: () => omniState.mode === "openmouse" ? (omniState.status?.dpi || null) : null,
  };
})();
