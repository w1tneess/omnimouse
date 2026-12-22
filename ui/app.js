/* OmniMouse v1.2.0 — Universal Mouse Studio (65+ brands + verified Sentinel M019) */

const escHtml = (v) => String(v ?? "")
  .replace(/&/g, "&amp;")
  .replace(/</g, "&lt;")
  .replace(/>/g, "&gt;")
  .replace(/"/g, "&quot;")
  .replace(/'/g, "&#39;");

const PMW3325_LADDER = [
  200,300,400,500,600,700,800,900,1000,1100,1200,1300,1400,1500,1600,1700,1800,1900,2000,2100,
  2200,2300,2400,2500,2600,2700,2800,2900,3000,3100,3200,3300,3400,3500,3600,3700,3800,3900,4000,
  4100,4200,4300,4400,4500,4600,4700,4800,4900,5000,5500,6000,6400,7000,7500,8000,8500,9000,9500,10000,
];

const BUTTON_LABELS = ["Left button", "Right button", "Middle button", "Forward", "Backward", "DPI loop"];

const LIGHTING_MODES = [
  { id: "ColorfulStreaming", label: "Streaming",       desc: "Flowing spectrum wave with direction control",           colors: 0, dir: true,  speed: true,  bright: true,  pip: "linear-gradient(90deg,#ec6d75,#e0a952,#3dbd7e,#3ec1e0,#a792f6)" },
  { id: "Breathing",         label: "Breathing",       desc: "Smoothly cycles and pulses through 1–7 custom colors",   colors: 7, dir: false, speed: true,  bright: true,  pip: "linear-gradient(90deg,#1a1f25,var(--accent),#1a1f25)" },
  { id: "Steady",            label: "Steady",          desc: "Solid static illumination in a single RGB color",        colors: 1, dir: false, speed: false, bright: true,  pip: "var(--accent)" },
  { id: "Neon",              label: "Neon",            desc: "Continuous full-spectrum smooth hue cycle",              colors: 0, dir: false, speed: true,  bright: true,  pip: "linear-gradient(90deg,#f43f5e,#f59e0b,#10b981,#3b82f6)" },
  { id: "Tail",              label: "Tail",            desc: "Sweeping comet trail glow along the lightbar",           colors: 0, dir: false, speed: true,  bright: true,  pip: "linear-gradient(90deg,transparent,var(--accent))" },
  { id: "ColorfulSteady",    label: "Colorful steady", desc: "Displays 7 static palette colors across zones",          colors: 7, dir: false, speed: false, bright: true,  pip: "linear-gradient(90deg,#ff4d4d,#4dff88,#4da6ff,#ffd24d,#d24dff)" },
  { id: "Flicker",           label: "Flicker",         desc: "Alternating dual-color flash pulse",                     colors: 2, dir: false, speed: true,  bright: true,  pip: "linear-gradient(90deg,#00ff88 50%,#fa006a 50%)" },
  { id: "Tailing",           label: "Tailing",         desc: "Chasing RGB ribbon orbiting the rear shell",             colors: 0, dir: false, speed: true,  bright: true,  pip: "linear-gradient(90deg,#0ea5e9,#22c55e,#eab308)" },
  { id: "Wave",              label: "Wave",            desc: "Rippling multi-color sine wave",                         colors: 0, dir: false, speed: true,  bright: true,  pip: "linear-gradient(90deg,#7e9dff,#3ec1e0,#3dbd7e,#ec6d75)" },
  { id: "Off",               label: "Off",             desc: "Turn off all LED zones for maximum battery life",        colors: 0, dir: false, speed: false, bright: false, pip: "#272b32" },
];

const THEMES = [
  { id: "glacier",  rust: "IceCyan",       label: "Glacier",  hex: "#3ec1e0" },
  { id: "cobalt",   rust: "IceCyan",       label: "Cobalt",   hex: "#7e9dff" },
  { id: "jade",     rust: "PhosphorGreen", label: "Jade",     hex: "#39ba92" },
  { id: "brass",    rust: "SignalAmber",   label: "Brass",    hex: "#e0a952" },
  { id: "iris",     rust: "VioletDusk",    label: "Iris",     hex: "#a792f6" },
  { id: "coral",    rust: "Crimson",       label: "Coral",    hex: "#ec6d75" },
  { id: "titanium", rust: "PhosphorGreen", label: "Titanium", hex: "#e6ebf2" },
];

const ACTION_GROUPS = [
  { title: "Mouse", items: [
    ["Left Click",[0x10,0x01,0x00]],["Right Click",[0x10,0x02,0x00]],["Middle Click",[0x10,0x04,0x00]],
    ["Backward",[0x10,0x08,0x00]],["Forward",[0x10,0x10,0x00]],["Triple Click",[0x30,0x32,0x03]],
  ]},
  { title: "DPI & lighting", items: [
    ["DPI Loop",[0x40,0x01,0x00]],["DPI +",[0x40,0x02,0x00]],["DPI -",[0x40,0x03,0x00]],["Switch Effect",[0x60,0x04,0x00]],
  ]},
  { title: "Media", items: [
    ["Play / Pause",[0x80,0xCD,0x00]],["Stop",[0x80,0xB7,0x00]],["Next Track",[0x80,0xB5,0x00]],
    ["Prev Track",[0x80,0xB6,0x00]],["Mute",[0x80,0xE2,0x00]],["Volume +",[0x80,0xE9,0x00]],
    ["Volume -",[0x80,0xEA,0x00]],["Calculator",[0x80,0x92,0x01]],["Mail",[0x80,0x8A,0x01]],
  ]},
  { title: "Shortcuts", items: [
    ["Copy",[0x70,0x01,0x06]],["Paste",[0x70,0x01,0x19]],["Cut",[0x70,0x01,0x1B]],
    ["Undo",[0x70,0x01,0x1D]],["Select All",[0x70,0x01,0x04]],["Save",[0x70,0x01,0x16]],
    ["Alt + F4",[0x70,0x04,0x3D]],["Win + D",[0x70,0x08,0x07]],["Win + E",[0x70,0x08,0x08]],
  ]},
  { title: "System", items: [["Disabled",[0x00,0x00,0x00]]] },
];

const HID_KEYS = [
  [0x04,"A"],[0x05,"B"],[0x06,"C"],[0x07,"D"],[0x08,"E"],[0x09,"F"],[0x0A,"G"],[0x0B,"H"],
  [0x0C,"I"],[0x0D,"J"],[0x0E,"K"],[0x0F,"L"],[0x10,"M"],[0x11,"N"],[0x12,"O"],[0x13,"P"],
  [0x14,"Q"],[0x15,"R"],[0x16,"S"],[0x17,"T"],[0x18,"U"],[0x19,"V"],[0x1A,"W"],[0x1B,"X"],
  [0x1C,"Y"],[0x1D,"Z"],[0x1E,"1"],[0x1F,"2"],[0x20,"3"],[0x21,"4"],[0x22,"5"],[0x23,"6"],
  [0x24,"7"],[0x25,"8"],[0x26,"9"],[0x27,"0"],[0x28,"Enter"],[0x29,"Esc"],[0x2A,"Backspace"],
  [0x2B,"Tab"],[0x2C,"Space"],[0x3A,"F1"],[0x3B,"F2"],[0x3C,"F3"],[0x3D,"F4"],[0x3E,"F5"],
  [0x3F,"F6"],[0x40,"F7"],[0x41,"F8"],[0x42,"F9"],[0x43,"F10"],[0x44,"F11"],[0x45,"F12"],
];
const MOD_CODES = [[0x01,"Left Ctrl"],[0x02,"Left Shift"],[0x04,"Left Alt"],[0x08,"Left Win"],[0x10,"Right Ctrl"],[0x20,"Right Shift"],[0x40,"Right Alt"]];
const MOUSE_CODES = [[0x01,"Left Click"],[0x02,"Right Click"],[0x04,"Middle Click"],[0x08,"Back"],[0x10,"Forward"]];

const state = {
  app: null,
  snap: { link_mode: "Disconnected", status: null, collections: [] },
  logs: [],
  win: { pointer_speed: 10, enhance_precision: false, scroll_lines: 3, scroll_one_page: false, double_click_ms: 500, swap_buttons: false },
  page: "overview",
  dirty: 0,
  selectedBtn: 0,
  selectedMacroSlot: null,
  uiTheme: localStorage.getItem("omnimouse_theme") || "glacier",
  lastSavedSnapshot: null,
  tester: { intervals: [], samples: [], lastT: 0, peak: 0, events: 0, cur: 0, avg: 0, low5: 0, stability: 0, dropouts: 0, startT: 0 },
  switches: { counts: [0,0,0,0,0], lastDown: [0,0,0,0,0], chatter: [0,0,0,0,0], scrollUp: 0, scrollDown: 0 },
  battHistory: (() => { try { return JSON.parse(localStorage.getItem("omnimouse_batt_hist") || "[]"); } catch { return []; } })(),
  dblLast: 0,
  ledEpoch: performance.now(),
};

function resetLedEpoch() {
  state.ledEpoch = performance.now();
}

function closestThemeToRgb(rgb) {
  let best = THEMES[0], bestD = Infinity;
  for (const t of THEMES) {
    const tr = hexToRgb(t.hex);
    const d = (tr[0]-rgb[0])**2 + (tr[1]-rgb[1])**2 + (tr[2]-rgb[2])**2;
    if (d < bestD) { bestD = d; best = t; }
  }
  return best;
}

function matchUiThemeToMouseLed() {
  const p = activeProfile();
  if (!p) return;
  const l = p.lighting;
  let refRgb = p.dpi.stages[p.dpi.active_stage]?.color || [93, 222, 137];
  if (l.mode === "Steady") refRgb = l.steady_color;
  else if (l.mode === "Breathing" && l.breathing_colors?.length) refRgb = l.breathing_colors[0];
  else if (l.mode === "Flicker" && l.flicker_colors?.length) refRgb = l.flicker_colors[0];
  else if (l.mode === "ColorfulSteady" && l.multi_colors?.length) refRgb = l.multi_colors[0];
  const t = closestThemeToRgb(refRgb);
  applyTheme(t.id);
  if (state.app) { state.app.accent = t.rust; send("save_state", { state: state.app }); }
  showToast(`Matched app theme to ${t.label}`, true);
}

function send(type, payload = {}) {
  if (window.ipc && window.ipc.postMessage) {
    window.ipc.postMessage(JSON.stringify({ type, ...payload }));
  }
}

const rgbToHex = (rgb) => "#" + rgb.map((v) => v.toString(16).padStart(2, "0")).join("");
const hexToRgb = (hex) => {
  const h = hex.replace("#", "");
  return [parseInt(h.slice(0,2),16)||0, parseInt(h.slice(2,4),16)||0, parseInt(h.slice(4,6),16)||0];
};
const hsvRgb = (h, s, v) => {
  const hh = (((h % 1) + 1) % 1) * 6;
  const i = Math.floor(hh);
  const f = hh - i;
  const p = v * (1 - s), q = v * (1 - f * s), t = v * (1 - (1 - f) * s);
  const map = [[v,t,p],[q,v,p],[p,v,t],[p,q,v],[t,p,v],[v,p,q]][i % 6];
  return map.map((c) => Math.round(c * 255));
};
const rgbCss = (rgb, a = 1) => a === 1 ? `rgb(${rgb[0]},${rgb[1]},${rgb[2]})` : `rgba(${rgb[0]},${rgb[1]},${rgb[2]},${a})`;

function activeProfile() {
  return state.app?.profiles[state.app.active_profile];
}

function setRangeFill(el) {
  const min = parseFloat(el.min || 0), max = parseFloat(el.max || 100), val = parseFloat(el.value || 0);
  const pct = max === min ? 0 : ((val - min) / (max - min)) * 100;
  el.style.setProperty("--pct", `${pct}%`);
}

function showToast(message, ok = true) {
  const stack = document.getElementById("toast-stack");
  const el = document.createElement("div");
  el.className = `toast ${ok ? "is-ok" : "is-err"}`;
  el.setAttribute("role", ok ? "status" : "alert");
  el.innerHTML = `<span class="status-dot ${ok ? "is-ok" : "is-bad"}" aria-hidden="true"></span><span class="toast-msg"></span><button type="button" class="toast-close" aria-label="Dismiss notification">×</button>`;
  el.querySelector(".toast-msg").textContent = message;
  let removed = false;
  const dismiss = () => {
    if (removed) return;
    removed = true;
    el.style.opacity = "0";
    setTimeout(() => el.remove(), 180);
  };
  el.querySelector(".toast-close").onclick = dismiss;
  stack.appendChild(el);
  if (ok) {
    let remaining = 3400;
    let startedAt = Date.now();
    let timer = setTimeout(dismiss, remaining);
    const pause = () => {
      if (timer) {
        clearTimeout(timer);
        timer = null;
        remaining = Math.max(800, remaining - (Date.now() - startedAt));
      }
    };
    const resume = () => {
      if (!removed && !timer) {
        startedAt = Date.now();
        timer = setTimeout(dismiss, remaining);
      }
    };
    el.addEventListener("mouseenter", pause);
    el.addEventListener("mouseleave", resume);
    el.addEventListener("focusin", pause);
    el.addEventListener("focusout", resume);
  }
}

function applyTheme(id) {
  state.uiTheme = id;
  localStorage.setItem("omnimouse_theme", id);
  document.documentElement.classList.add("theme-switching");
  document.documentElement.dataset.theme = id;
  document.documentElement.offsetHeight; // force style flush
  requestAnimationFrame(() => document.documentElement.classList.remove("theme-switching"));
  renderThemeSelectors();
  if (typeof window.__paintAsciiField === "function") window.__paintAsciiField();
}

const POLL_HINTS = {
  125:  "125 Hz (8 ms) — longest wireless battery life (~4× vs 1000 Hz), ideal for desktop & office.",
  250:  "250 Hz (4 ms) — strong battery savings (~2× vs 1000 Hz) with smooth cursor response.",
  500:  "500 Hz (2 ms) — balanced latency and wireless runtime for everyday gaming.",
  1000: "1000 Hz (1 ms) — lowest click/sensor latency for competitive FPS; highest battery draw.",
};

const JS_CODE_TO_HID = {
  KeyA:0x04,KeyB:0x05,KeyC:0x06,KeyD:0x07,KeyE:0x08,KeyF:0x09,KeyG:0x0A,KeyH:0x0B,KeyI:0x0C,
  KeyJ:0x0D,KeyK:0x0E,KeyL:0x0F,KeyM:0x10,KeyN:0x11,KeyO:0x12,KeyP:0x13,KeyQ:0x14,KeyR:0x15,
  KeyS:0x16,KeyT:0x17,KeyU:0x18,KeyV:0x19,KeyW:0x1A,KeyX:0x1B,KeyY:0x1C,KeyZ:0x1D,
  Digit1:0x1E,Digit2:0x1F,Digit3:0x20,Digit4:0x21,Digit5:0x22,Digit6:0x23,Digit7:0x24,
  Digit8:0x25,Digit9:0x26,Digit0:0x27,Enter:0x28,Escape:0x29,Backspace:0x2A,Tab:0x2B,
  Space:0x2C,F1:0x3A,F2:0x3B,F3:0x3C,F4:0x3D,F5:0x3E,F6:0x3F,F7:0x40,F8:0x41,F9:0x42,
  F10:0x43,F11:0x44,F12:0x45,
};
const JS_MOD_TO_MASK = {
  ControlLeft:0x01,ShiftLeft:0x02,AltLeft:0x04,MetaLeft:0x08,
  ControlRight:0x10,ShiftRight:0x20,AltRight:0x40,
};

let macroRec = { active: false, lastT: 0 };

/* Real Cosmic Byte Sentinel HD studio render with live animated RGB & DPI wheel masks */
function createMouseSvg(prefix, showPins = true) {
  const pins = showPins ? `
    <button type="button" class="sentinel-pin" data-btn="0" style="left:26%;top:18%" title="Left button" aria-label="Button 1: Left button">1</button>
    <button type="button" class="sentinel-pin" data-btn="1" style="left:74%;top:18%" title="Right button" aria-label="Button 2: Right button">2</button>
    <button type="button" class="sentinel-pin" data-btn="2" style="left:50%;top:7.5%" title="Middle button" aria-label="Button 3: Middle button">3</button>
    <button type="button" class="sentinel-pin" data-btn="3" style="left:-7%;top:33%" title="Forward" aria-label="Button 4: Forward">4</button>
    <button type="button" class="sentinel-pin" data-btn="4" style="left:-7%;top:48%" title="Backward" aria-label="Button 5: Backward">5</button>
    <button type="button" class="sentinel-pin" data-btn="5" style="left:50%;top:33.5%" title="DPI loop" aria-label="Button 6: DPI loop">6</button>
  ` : "";
  return `
  <div class="sentinel-photo-stage" data-prefix="${prefix}">
    <div class="sentinel-photo-shadow" aria-hidden="true"></div>
    <img class="sentinel-photo-base" src="./mouse/sentinel-base.png" alt="Cosmic Byte Sentinel wireless gaming mouse" draggable="false" />
    <div class="sentinel-rgb-bloom ${prefix}-rgb-bloom" aria-hidden="true"></div>
    <div class="sentinel-rgb-layer ${prefix}-rgb-layer" aria-hidden="true"></div>
    <div class="sentinel-wheel-layer ${prefix}-wheel-layer" aria-hidden="true"></div>
    ${pins}
  </div>`;
}

function sampleLed(cfg, timeSec, zone) {
  if (!cfg) return [93, 222, 137];
  const bright = [0.36, 0.58, 0.8, 1.0][cfg.brightness] ?? 1.0;
  const speed = [0.38, 0.78, 1.4][cfg.speed] ?? 0.78;
  const t = timeSec * speed;
  const dir = cfg.direction === 1 ? -1 : 1;
  const scale = (rgb, f) => rgb.map((v) => Math.round(v * Math.max(0, Math.min(1, f))));

  switch (cfg.mode) {
    case "Off": return [44, 48, 56];
    case "ColorfulStreaming": return scale(hsvRgb(t * 0.24 * dir + zone * 0.85, 0.92, 1), bright);
    case "Breathing": {
      const list = cfg.breathing_colors?.length ? cfg.breathing_colors : [[93,222,137]];
      const idx = Math.floor(t * 0.35) % list.length;
      const pulse = Math.max(0.08, 0.5 - 0.5 * Math.cos(t * Math.PI * 2 * 0.35));
      return scale(list[idx], bright * pulse);
    }
    case "Steady": return scale(cfg.steady_color || [93,222,137], bright);
    case "Neon": return scale(hsvRgb(t * 0.2, 0.95, 1), bright);
    case "Tail": {
      const head = ((t * 0.65) % 1 + 1) % 1;
      const d = ((zone - head) % 1 + 1) % 1;
      return scale(hsvRgb(t * 0.14 + zone * 0.22, 0.9, 1), bright * Math.max(0.1, 1 - d * 1.4));
    }
    case "ColorfulSteady": {
      const cols = cfg.multi_colors || [[255,0,0],[0,255,0],[0,0,255],[255,255,0],[0,255,255],[255,0,255],[255,255,255]];
      const i = Math.min(cols.length - 1, Math.round(zone * (cols.length - 1)));
      return scale(cols[i], bright);
    }
    case "Flicker": {
      const cols = cfg.flicker_colors || [[0,255,0],[250,0,106]];
      const ph = ((t * 1.4) % 2 + 2) % 2;
      return scale(ph < 1 ? cols[0] : cols[1], bright);
    }
    case "Tailing": {
      const head = ((t * 0.85 * dir) % 1 + 1) % 1;
      const d = Math.min(Math.abs(zone - head), 1 - Math.abs(zone - head));
      return scale(hsvRgb(head + zone * 0.4, 0.92, 1), bright * Math.max(0.12, 1 - d * 3));
    }
    case "Wave": {
      const w = 0.5 + 0.5 * Math.sin(t * 2.4 + zone * 5);
      return scale(hsvRgb(t * 0.16 + zone * 0.5, 0.92, 0.4 + 0.6 * w), bright);
    }
    default: return [93, 222, 137];
  }
}

/* Static ambient dot matrix (painted once on load, resize, and theme switch — zero idle CPU) */
function initAsciiField() {
  const canvas = document.getElementById("ascii-field");
  if (!canvas) return;
  const ctx = canvas.getContext("2d");

  function draw() {
    const dpr = Math.min(window.devicePixelRatio || 1, 2);
    const w = canvas.clientWidth;
    const h = canvas.clientHeight;
    if (!w || !h) return;
    canvas.width = w * dpr;
    canvas.height = h * dpr;
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    ctx.clearRect(0, 0, w, h);
    const accent = getComputedStyle(document.documentElement).getPropertyValue("--accent-rgb").trim() || "62 193 224";
    const [r, g, b] = accent.split(/\s+/).map(Number);
    const step = 24;
    for (let y = step; y < h; y += step) {
      for (let x = step; x < w; x += step) {
        const nx = x / w, ny = y / h;
        const falloff = Math.max(0, (nx - 0.12) * 1.15) * Math.max(0, (1 - ny) * 1.1);
        const alpha = Math.min(0.16, falloff * 0.16);
        if (alpha < 0.02) continue;
        ctx.fillStyle = `rgba(${r},${g},${b},${alpha.toFixed(3)})`;
        ctx.fillRect(x, y, 1.5, 1.5);
      }
    }
  }
  window.__paintAsciiField = draw;
  window.addEventListener("resize", draw);
  draw();
}

/* Animate all mounted real Sentinel photos + honeycomb RGB & DPI wheel masks */
const prefersReducedMotion = window.matchMedia("(prefers-reduced-motion: reduce)");
let ledRaf = 0;
function renderLedFrame(now) {
  const prof = activeProfile();
  if (!prof) return;
  const t = prefersReducedMotion.matches ? 0 : Math.max(0, (now - state.ledEpoch) * 0.001);
  const isOff = prof.lighting.mode === "Off";
  const stopCount = prof.lighting.mode === "ColorfulSteady" ? 6 : 5;
  const stops = [];
  for (let i = 0; i <= stopCount; i++) {
    stops.push(`${rgbCss(sampleLed(prof.lighting, t, i / stopCount))} ${Math.round((i / stopCount) * 100)}%`);
  }
  const cMid = sampleLed(prof.lighting, t, 0.5);
  const dpiRgb = prof.dpi.stages[prof.dpi.active_stage]?.color || [93, 222, 137];
  const angle = (prof.lighting.mode === "ColorfulSteady" || prof.lighting.mode === "ColorfulStreaming" || prof.lighting.mode === "Wave") ? "90deg" : "125deg";
  const grad = isOff
    ? "none"
    : `linear-gradient(${angle}, ${stops.join(",")})`;
  const wheelCss = rgbCss(dpiRgb);

  ["ov", "lt", "bt"].forEach((p) => {
    document.querySelectorAll(`.${p}-rgb-layer, .${p}-rgb-bloom`).forEach((el) => {
      el.style.background = grad;
      el.style.opacity = isOff ? "0" : (el.classList.contains("sentinel-rgb-bloom") ? "0.75" : "1");
    });
    document.querySelectorAll(`.${p}-wheel-layer`).forEach((el) => {
      el.style.background = wheelCss;
      el.style.opacity = "0.98";
    });
  });

  const glowCss = isOff ? "transparent" : rgbCss(cMid);
  ["overview-glow", "light-glow", "btn-glow"].forEach((id) => {
    const el = document.getElementById(id);
    if (el) el.style.background = glowCss;
  });

  const bar = document.getElementById("lightbar-preview");
  if (bar) {
    if (isOff) {
      bar.style.background = "#1a1e24";
      bar.style.boxShadow = "inset 0 0 0 1px rgba(255,255,255,0.06)";
    } else {
      bar.style.background = `linear-gradient(90deg, ${stops.join(",")})`;
      bar.style.boxShadow = `inset 0 0 0 1px rgba(255,255,255,0.08), 0 0 24px -6px ${rgbCss(cMid, 0.75)}`;
    }
  }
}

function animateLeds(now) {
  ledRaf = 0;
  renderLedFrame(now);
  if (!prefersReducedMotion.matches && !document.hidden) {
    ledRaf = requestAnimationFrame(animateLeds);
  }
}

/* Rendering Helpers */
function markDirty(autoCmd = null) {
  state.dirty += 1;
  send("save_state", { state: state.app });
  if (autoCmd && (autoCmd.type === "apply_lighting" || autoCmd.type === "apply_profile")) {
    resetLedEpoch();
  }
  if (state.app?.auto_apply && autoCmd) {
    send(autoCmd.type, autoCmd);
    state.dirty = 0;
  }
  updatePendingBar();
}

function updatePendingBar() {
  const bar = document.getElementById("pending-bar");
  const applyLabel = document.getElementById("btn-apply-label");
  if (state.dirty > 0 && !state.app?.auto_apply) {
    bar.classList.remove("hidden");
    document.getElementById("pending-text").textContent = `${state.dirty} change${state.dirty === 1 ? "" : "s"} ready to write to Sentinel`;
    applyLabel.textContent = `Apply (${state.dirty})`;
  } else {
    bar.classList.add("hidden");
    applyLabel.textContent = "Apply";
  }
}

function renderThemeSelectors() {
  const dots = document.getElementById("theme-dots");
  dots.innerHTML = "";
  THEMES.forEach((t) => {
    const b = document.createElement("button");
    b.type = "button";
    b.className = `theme-dot ${state.uiTheme === t.id ? "is-active" : ""}`;
    b.style.background = t.hex;
    b.title = t.label;
    b.setAttribute("aria-label", `${t.label} accent theme`);
    b.setAttribute("aria-pressed", String(state.uiTheme === t.id));
    b.onclick = () => {
      applyTheme(t.id);
      if (state.app) { state.app.accent = t.rust; send("save_state", { state: state.app }); }
    };
    dots.appendChild(b);
  });

  const gal = document.getElementById("theme-gallery");
  if (gal) {
    gal.innerHTML = "";
    THEMES.forEach((t) => {
      const b = document.createElement("button");
      b.type = "button";
      b.className = `theme-tile ${state.uiTheme === t.id ? "is-active" : ""}`;
      b.setAttribute("aria-pressed", String(state.uiTheme === t.id));
      b.innerHTML = `<span class="theme-swatch" style="background:${t.hex}" aria-hidden="true"></span><span>${escHtml(t.label)}</span>`;
      b.onclick = () => {
        applyTheme(t.id);
        if (state.app) { state.app.accent = t.rust; send("save_state", { state: state.app }); }
      };
      gal.appendChild(b);
    });
  }
}

function renderStatus() {
  const s = state.snap;
  const st = s.status;
  const connected = s.link_mode !== "Disconnected";
  const linked = st?.linked === true;

  const dotCls = !connected ? "is-bad" : linked ? "is-ok" : "is-warn";
  document.getElementById("sb-dot").className = `status-dot ${dotCls}`;
  document.getElementById("hero-dot").className = `status-dot ${dotCls}`;
  document.getElementById("tb-dot").className = `status-dot ${dotCls}`;
  document.getElementById("sb-link").textContent = !connected ? "Offline" : s.link_mode;
  document.getElementById("hero-conn-text").textContent = !connected ? "Not connected" : (linked ? s.link_mode : `${s.link_mode} · sleeping`);
  document.getElementById("hero-vidpid").textContent = s.link_mode === "Wired USB" ? "248A:5B2E" : "248A:5B2F";

  const batt = st ? st.battery_percent : null;
  document.getElementById("sb-batt").textContent = batt !== null ? `${batt}%` : "–";
  document.getElementById("tb-batt").textContent = batt !== null ? `${batt}%` : "–";
  document.getElementById("fig-batt").textContent = batt !== null ? `${batt}` : "–";
  document.getElementById("fig-batt-meta").textContent = st ? (st.charge_state === 1 ? "Charging" : st.charge_state === 2 ? "Fully charged" : "On battery") : "Connect mouse";
  const fill = document.getElementById("sb-batt-fill");
  const battWrap = document.getElementById("sb-batt-wrap");
  if (batt !== null) {
    fill.setAttribute("width", String(Math.max(1.5, (batt / 100) * 14.6)));
    const col = batt <= 20 ? "var(--bad)" : batt <= 45 ? "var(--warn)" : "var(--ok)";
    battWrap.style.color = col;
    recordBatterySample(batt);
  } else {
    fill.setAttribute("width", "0");
    battWrap.style.color = "var(--text-4)";
  }
  renderBatterySparkline();

  document.getElementById("sb-meta").textContent = st ? `${st.model_tag} · ${sensorName(st.sensor_code)}` : "248A:5B2F · Waiting";
  const isUni = document.getElementById("shell")?.classList.contains("is-universal");
  if (!isUni) {
    document.getElementById("badge-model").textContent = st ? `${st.model_tag} · ${sensorName(st.sensor_code)}` : "M019 · PMW3325";
    document.getElementById("badge-sleep").classList.toggle("hidden", !(connected && st && !st.linked));
    document.getElementById("badge-offline").classList.toggle("hidden", connected);
  }

  const prof = activeProfile();
  if (prof) {
    document.getElementById("fig-poll").textContent = String(st?.polling_hz || prof.polling_hz);
    document.getElementById("fig-poll-meta").textContent = st?.polling_hz ? "Hardware report" : "Profile target";
  }
}

function sensorName(code) {
  return ({0x04:"PAW3104",0x12:"PAW3212",0x25:"PMW3325",0x27:"PMW3327",0x35:"PAW3335",0x60:"PMW3360",0x70:"PAW3370",0x89:"PMW3389",0x95:"PAW3395",0x99:"PAW3399"})[code] || "Sensor";
}

function renderAll() {
  if (!state.app) return;
  const prof = activeProfile();
  renderStatus();

  // Topbar profile dropdown
  const sel = document.getElementById("profile-select");
  sel.innerHTML = "";
  state.app.profiles.forEach((p, i) => {
    const opt = document.createElement("option");
    opt.value = String(i);
    opt.textContent = `${i + 1}. ${p.name}`;
    opt.selected = i === state.app.active_profile;
    sel.appendChild(opt);
  });
  document.getElementById("profile-rename-input").value = prof.name;
  document.getElementById("auto-apply-toggle").setAttribute("aria-checked", String(!!state.app.auto_apply));

  // Overview figures
  const activeStage = prof.dpi.stages[prof.dpi.active_stage] || prof.dpi.stages[0];
  const enCount = prof.dpi.stages.filter((s) => s.enabled).length;
  document.getElementById("fig-dpi").textContent = String(activeStage.dpi);
  document.getElementById("fig-dpi-meta").textContent = `Stage ${prof.dpi.active_stage + 1} of ${enCount}`;
  document.getElementById("overview-dpi-readout").textContent = `${activeStage.dpi} DPI`;
  const mObj = LIGHTING_MODES.find((m) => m.id === prof.lighting.mode) || LIGHTING_MODES[0];
  document.getElementById("fig-led").textContent = mObj.label;
  document.getElementById("fig-led-meta").textContent = prof.lighting.mode === "Off" ? "Disabled" : `${(prof.lighting.brightness + 1) * 25}% brightness`;

  // Overview DPI stage chips
  const chips = document.getElementById("overview-dpi-chips");
  chips.innerHTML = "";
  prof.dpi.stages.forEach((st, i) => {
    const b = document.createElement("button");
    b.className = `dpi-chip ${i === prof.dpi.active_stage ? "is-active" : ""}`;
    b.disabled = !st.enabled;
    b.innerHTML = `<span class="dpi-chip-top"><span class="dpi-chip-swatch" style="background:${rgbToHex(st.color)}"></span>S${i + 1}</span><span class="dpi-chip-val mono">${st.dpi}</span>`;
    b.onclick = () => {
      prof.dpi.active_stage = i;
      markDirty({ type: "apply_dpi", profile: prof });
      renderAll();
    };
    chips.appendChild(b);
  });

  // Overview quick tune dock (polling, LOD, top 6 LED effects)
  renderSegmented("ov-seg-polling", [[125,"125"],[250,"250"],[500,"500"],[1000,"1000"]], prof.polling_hz, (v) => {
    prof.polling_hz = v; markDirty({ type: "apply_polling", hz: v }); renderAll();
  });
  renderSegmented("ov-seg-lod", [[1,"1 mm"],[2,"2 mm"]], prof.lift_off_mm, (v) => {
    prof.lift_off_mm = v; markDirty({ type: "apply_lod", mm: v }); renderAll();
  });
  const ledQuick = document.getElementById("ov-led-chips");
  ledQuick.innerHTML = "";
  ["Off", "Steady", "Breathing", "ColorfulStreaming", "Neon", "Wave"].forEach((id) => {
    const m = LIGHTING_MODES.find((x) => x.id === id);
    if (!m) return;
    const b = document.createElement("button");
    b.className = `qt-chip ${prof.lighting.mode === id ? "is-active" : ""}`;
    b.textContent = m.label;
    b.onclick = () => {
      prof.lighting.mode = id; markDirty({ type: "apply_lighting", profile: prof }); renderAll();
    };
    ledQuick.appendChild(b);
  });

  // Overview summary chips
  const sc = document.getElementById("overview-summary-chips");
  sc.innerHTML = [
    ["LOD", `${prof.lift_off_mm} mm`],
    ["Debounce", `${prof.debounce_ms} ms`],
    ["Auto-sleep", `${prof.sleep_minutes} min`],
    ["Move LED off", prof.lights_off_on_move ? "On" : "Off"],
    ["Motion wake", prof.motion_wakeup ? "On" : "Off"],
  ].map(([k, v]) => `<span class="chip">${k} <strong>${v}</strong></span>`).join("");

  renderDpiPage();
  renderLightingPage();
  renderPerformancePage();
  renderButtonsPage();
  renderMacrosPage();
  renderSystemPage();
  updatePendingBar();
}

function renderDpiPage() {
  const prof = activeProfile();
  const list = document.getElementById("dpi-list");
  list.innerHTML = "";
  const enCount = prof.dpi.stages.filter((s) => s.enabled).length;

  prof.dpi.stages.forEach((st, i) => {
    const idx = Math.max(0, PMW3325_LADDER.indexOf(st.dpi));
    const isAct = i === prof.dpi.active_stage;
    const row = document.createElement("div");
    row.className = `dpi-row ${isAct ? "is-active" : ""} ${!st.enabled ? "is-disabled" : ""}`;
    row.innerHTML = `
      <button type="button" class="switch" role="switch" aria-checked="${st.enabled}" aria-label="Enable DPI stage ${i+1}" title="Enable stage ${i+1}"></button>
      <button type="button" class="dpi-stage-btn">Stage ${i + 1}</button>
      <input type="range" class="om-range" aria-label="Stage ${i+1} DPI" min="0" max="${PMW3325_LADDER.length - 1}" step="1" value="${idx}" ${!st.enabled ? "disabled" : ""}/>
      <span class="dpi-num mono">${st.dpi} DPI</span>
      <span class="dpi-code mono">0x${(idx + 1).toString(16).toUpperCase().padStart(2, "0")}</span>
      <input type="color" class="color-input" aria-label="Stage ${i+1} LED color" value="${rgbToHex(st.color)}" title="Stage ${i+1} LED color"/>
    `;
    const [sw, stageBtn, range, numSpan, codeSpan, color] = row.children;
    setRangeFill(range);

    sw.onclick = () => {
      if (st.enabled && enCount <= 1) { showToast("At least one DPI stage must remain enabled", false); return; }
      st.enabled = !st.enabled;
      if (!st.enabled && prof.dpi.active_stage === i) {
        prof.dpi.active_stage = prof.dpi.stages.findIndex((s) => s.enabled);
      }
      markDirty({ type: "apply_dpi", profile: prof });
      renderAll();
    };
    stageBtn.onclick = () => {
      if (!st.enabled) return;
      prof.dpi.active_stage = i;
      markDirty({ type: "apply_dpi", profile: prof });
      renderAll();
    };
    range.oninput = () => {
      const ni = parseInt(range.value, 10);
      st.dpi = PMW3325_LADDER[ni];
      numSpan.textContent = `${st.dpi} DPI`;
      codeSpan.textContent = `0x${(ni + 1).toString(16).toUpperCase().padStart(2, "0")}`;
      setRangeFill(range);
      if (isAct) document.getElementById("overview-dpi-readout").textContent = `${st.dpi} DPI`;
    };
    range.onchange = () => { markDirty({ type: "apply_dpi", profile: prof }); renderAll(); };
    color.onchange = () => { st.color = hexToRgb(color.value); markDirty({ type: "apply_dpi", profile: prof }); renderAll(); };
    list.appendChild(row);
  });
}

function renderSegmented(elId, items, activeVal, onPick) {
  const el = document.getElementById(elId);
  el.innerHTML = "";
  items.forEach(([val, label]) => {
    const b = document.createElement("button");
    b.className = `seg-btn ${val === activeVal ? "is-active" : ""}`;
    b.textContent = label;
    b.onclick = () => onPick(val);
    el.appendChild(b);
  });
}

function renderLightingPage() {
  const prof = activeProfile();
  const l = prof.lighting;
  const meta = LIGHTING_MODES.find((m) => m.id === l.mode) || LIGHTING_MODES[0];

  document.getElementById("light-stage-mode").textContent = meta.label;
  document.getElementById("light-stage-meta").textContent = l.mode === "Off" ? "LEDs disabled" : `${(l.brightness + 1) * 25}% · ${["Slow","Medium","Fast"][l.speed]}`;
  document.getElementById("led-mode-desc").textContent = meta.desc;

  const grid = document.getElementById("led-mode-grid");
  grid.innerHTML = "";
  LIGHTING_MODES.forEach((m) => {
    const b = document.createElement("button");
    b.className = `mode-tile ${l.mode === m.id ? "is-active" : ""}`;
    b.innerHTML = `<span>${m.label}</span><span class="mode-pip" style="background:${m.pip}"></span>`;
    b.onclick = () => {
      l.mode = m.id;
      markDirty({ type: "apply_lighting", profile: prof });
      renderAll();
    };
    grid.appendChild(b);
  });

  document.getElementById("row-brightness").classList.toggle("hidden", !meta.bright);
  document.getElementById("row-speed").classList.toggle("hidden", !meta.speed);
  document.getElementById("row-direction").classList.toggle("hidden", !meta.dir);
  document.getElementById("sw-move-led").setAttribute("aria-checked", String(prof.lights_off_on_move));
  const moveHint = document.getElementById("move-led-hint");
  if (moveHint) moveHint.classList.toggle("hidden", !prof.lights_off_on_move || l.mode === "Off");

  renderSegmented("seg-brightness", [[0,"25%"],[1,"50%"],[2,"75%"],[3,"100%"]], l.brightness, (v) => {
    l.brightness = v; markDirty({ type: "apply_lighting", profile: prof }); renderAll();
  });
  renderSegmented("seg-speed", [[0,"Slow"],[1,"Medium"],[2,"Fast"]], l.speed, (v) => {
    l.speed = v; markDirty({ type: "apply_lighting", profile: prof }); renderAll();
  });
  renderSegmented("seg-direction", [[0,"← Forward"],[1,"Reverse →"]], l.direction, (v) => {
    l.direction = v; markDirty({ type: "apply_lighting", profile: prof }); renderAll();
  });

  const pal = document.getElementById("led-palette-section");
  if (meta.colors === 0) { pal.innerHTML = ""; pal.classList.add("hidden"); return; }
  pal.classList.remove("hidden");

  if (l.mode === "Steady") {
    pal.innerHTML = `<span class="setting-title">Static color</span><div class="palette-row"><div class="palette-chip"><input type="color" class="color-input" id="steady-col" aria-label="Static LED color" value="${rgbToHex(l.steady_color)}"/><span class="mono">${rgbToHex(l.steady_color).toUpperCase()}</span></div></div>`;
    document.getElementById("steady-col").onchange = (e) => {
      l.steady_color = hexToRgb(e.target.value); markDirty({ type: "apply_lighting", profile: prof }); renderAll();
    };
  } else if (l.mode === "Breathing") {
    pal.innerHTML = `<span class="setting-title">Breathing palette (1–7 colors)</span><div class="palette-row" id="br-row"></div>`;
    const row = document.getElementById("br-row");
    l.breathing_colors.forEach((rgb, i) => {
      const chip = document.createElement("div");
      chip.className = "palette-chip";
      chip.innerHTML = `<input type="color" class="color-input" aria-label="Breathing color ${i+1}" value="${rgbToHex(rgb)}"/>${l.breathing_colors.length > 1 ? `<button type="button" class="icon-btn" title="Remove" aria-label="Remove breathing color ${i+1}">×</button>` : ""}`;
      chip.querySelector("input").onchange = (e) => {
        l.breathing_colors[i] = hexToRgb(e.target.value); markDirty({ type: "apply_lighting", profile: prof }); renderAll();
      };
      const rm = chip.querySelector("button");
      if (rm) rm.onclick = () => {
        l.breathing_colors.splice(i, 1); markDirty({ type: "apply_lighting", profile: prof }); renderAll();
      };
      row.appendChild(chip);
    });
    if (l.breathing_colors.length < 7) {
      const add = document.createElement("button");
      add.className = "om-btn is-sm";
      add.textContent = "+ Add color";
      add.onclick = () => {
        const curAcc = THEMES.find((t) => t.id === state.uiTheme)?.hex || "#3ec1e0";
        l.breathing_colors.push(hexToRgb(curAcc));
        markDirty({ type: "apply_lighting", profile: prof }); renderAll();
      };
      row.appendChild(add);
    }
  } else if (l.mode === "ColorfulSteady") {
    pal.innerHTML = `<span class="setting-title">7-zone static palette</span><div class="palette-row" id="ms-row"></div>`;
    const row = document.getElementById("ms-row");
    l.multi_colors.forEach((rgb, i) => {
      const inp = document.createElement("input");
      inp.type = "color"; inp.className = "color-input"; inp.value = rgbToHex(rgb);
      inp.setAttribute("aria-label", `Zone ${i+1} static color`);
      inp.onchange = () => { l.multi_colors[i] = hexToRgb(inp.value); markDirty({ type: "apply_lighting", profile: prof }); renderAll(); };
      row.appendChild(inp);
    });
  } else if (l.mode === "Flicker") {
    pal.innerHTML = `<span class="setting-title">Dual flicker colors</span><div class="palette-row" id="fl-row"></div>`;
    const row = document.getElementById("fl-row");
    l.flicker_colors.forEach((rgb, i) => {
      const inp = document.createElement("input");
      inp.type = "color"; inp.className = "color-input"; inp.value = rgbToHex(rgb);
      inp.setAttribute("aria-label", `Flicker color ${i+1}`);
      inp.onchange = () => { l.flicker_colors[i] = hexToRgb(inp.value); markDirty({ type: "apply_lighting", profile: prof }); renderAll(); };
      row.appendChild(inp);
    });
  }
  renderLedFrame(performance.now());
}

function renderPerformancePage() {
  const prof = activeProfile();
  renderSegmented("seg-polling", [[125,"125 Hz"],[250,"250 Hz"],[500,"500 Hz"],[1000,"1000 Hz"]], prof.polling_hz, (v) => {
    prof.polling_hz = v; markDirty({ type: "apply_polling", hz: v }); renderAll();
  });
  const hint = document.getElementById("poll-battery-hint");
  if (hint) hint.textContent = POLL_HINTS[prof.polling_hz] || "";
  renderSegmented("seg-lod", [[1,"1 mm · Low"],[2,"2 mm · High"]], prof.lift_off_mm, (v) => {
    prof.lift_off_mm = v; markDirty({ type: "apply_lod", mm: v }); renderAll();
  });

  const deb = document.getElementById("range-debounce");
  deb.value = String(prof.debounce_ms);
  setRangeFill(deb);
  document.getElementById("debounce-readout").textContent = `${prof.debounce_ms} ms`;

  const slp = document.getElementById("range-sleep");
  slp.value = String(prof.sleep_minutes);
  setRangeFill(slp);
  document.getElementById("sleep-readout").textContent = `${prof.sleep_minutes} min`;

  document.getElementById("sw-perf-move-led").setAttribute("aria-checked", String(prof.lights_off_on_move));
  document.getElementById("sw-motion-wake").setAttribute("aria-checked", String(prof.motion_wakeup));
}

function renderButtonsPage() {
  const prof = activeProfile();
  const idx = state.selectedBtn;

  document.querySelectorAll("#btn-mouse-mount .sentinel-pin").forEach((g) => {
    g.classList.toggle("is-selected", parseInt(g.dataset.btn, 10) === idx);
  });
  document.getElementById("btn-stage-sel").textContent = `Button ${idx + 1}`;
  document.getElementById("btn-editor-title").textContent = `Button ${idx + 1} · ${BUTTON_LABELS[idx]}`;

  const list = document.getElementById("btn-list-panel");
  list.innerHTML = "";
  BUTTON_LABELS.forEach((lbl, i) => {
    const b = document.createElement("button");
    b.className = `btn-list-item ${i === idx ? "is-active" : ""}`;
    b.innerHTML = `<span><span class="btn-idx">${i + 1}</span>${lbl}</span><span class="btn-val">${prof.buttons[i].label}</span>`;
    b.onclick = () => { state.selectedBtn = i; renderButtonsPage(); };
    list.appendChild(b);
  });

  const curCode = prof.buttons[idx].code;
  const groups = document.getElementById("btn-action-groups");
  groups.innerHTML = "";
  ACTION_GROUPS.forEach((grp) => {
    const wrap = document.createElement("div");
    wrap.innerHTML = `<div class="action-group-title">${grp.title}</div><div class="action-chip-grid"></div>`;
    const grid = wrap.querySelector(".action-chip-grid");
    grp.items.forEach(([label, code]) => {
      const ch = document.createElement("button");
      const active = code[0]===curCode[0] && code[1]===curCode[1] && code[2]===curCode[2];
      ch.className = `action-chip ${active ? "is-active" : ""}`;
      ch.textContent = label;
      ch.onclick = () => assignButton(idx, grp.title, label, code);
      grid.appendChild(ch);
    });
    groups.appendChild(wrap);
  });

  const mSel = document.getElementById("bind-macro-slot");
  mSel.innerHTML = "";
  if (state.app.macros.length === 0) {
    mSel.innerHTML = `<option value="">No macros yet</option>`;
  } else {
    state.app.macros.forEach((m) => {
      const o = document.createElement("option");
      o.value = String(m.slot);
      o.textContent = `Slot ${m.slot} · ${m.name}`;
      mSel.appendChild(o);
    });
  }
}

function assignButton(idx, category, label, code) {
  const prof = activeProfile();
  const isLeft = (c) => c[0] === 0x10 && c[1] === 0x01 && c[2] === 0x00;
  const leftCount = prof.buttons.filter((b) => isLeft(b.code)).length;
  if (isLeft(prof.buttons[idx].code) && !isLeft(code) && leftCount <= 1) {
    showToast("Safety guard: at least one button must stay assigned to Left Click", false);
    return;
  }
  prof.buttons[idx] = { category, label, code };
  markDirty({ type: "apply_button", index: idx, code });
  renderButtonsPage();
}

function renderMacrosPage() {
  const slots = document.getElementById("macro-slots");
  slots.innerHTML = "";
  if (!state.app.macros.length) {
    slots.innerHTML = `<div class="well-stat"><span class="setting-desc">No macros yet. Click "New macro" to build one.</span></div>`;
  } else {
    if (state.selectedMacroSlot === null) state.selectedMacroSlot = state.app.macros[0].slot;
    state.app.macros.forEach((m) => {
      const card = document.createElement("div");
      card.className = `macro-slot-card ${m.slot === state.selectedMacroSlot ? "is-active" : ""}`;
      card.innerHTML = `<button type="button" class="macro-slot-btn"><strong>Slot ${m.slot} · ${escHtml(m.name)}</strong><div class="setting-desc">${m.events.length} / 125 events</div></button><button type="button" class="om-btn is-sm is-ghost" aria-label="Delete macro ${escHtml(m.name)}">Delete</button>`;
      card.querySelector(".macro-slot-btn").onclick = () => { state.selectedMacroSlot = m.slot; renderMacrosPage(); };
      const delBtn = card.querySelector(".om-btn");
      let armed = false;
      let armTimer = null;
      delBtn.onclick = (e) => {
        e.stopPropagation();
        if (!armed) {
          armed = true;
          delBtn.textContent = "Confirm?";
          delBtn.classList.add("is-danger-confirm");
          armTimer = setTimeout(() => {
            armed = false;
            delBtn.textContent = "Delete";
            delBtn.classList.remove("is-danger-confirm");
          }, 3500);
          return;
        }
        if (armTimer) clearTimeout(armTimer);
        state.app.macros = state.app.macros.filter((x) => x.slot !== m.slot);
        state.selectedMacroSlot = state.app.macros[0]?.slot ?? null;
        send("save_state", { state: state.app });
        renderMacrosPage();
      };
      slots.appendChild(card);
    });
  }

  const m = state.app.macros.find((x) => x.slot === state.selectedMacroSlot);
  const upload = document.getElementById("btn-upload-macro");
  const body = document.getElementById("macro-editor-body");
  if (!m) {
    document.getElementById("macro-editor-title").textContent = "Select a macro";
    document.getElementById("macro-editor-meta").textContent = "Up to 125 events per slot, delay 0–4095 ms";
    upload.disabled = true;
    body.innerHTML = `<div class="setting-desc">Create or select a macro slot on the left to add events.</div>`;
    return;
  }

  upload.disabled = false;
  document.getElementById("macro-editor-title").textContent = `Slot ${m.slot} · ${m.name}`;
  document.getElementById("macro-editor-meta").textContent = `${m.events.length} / 125 events · onboard safe finite-repeat mode (1–255×)`;
  body.innerHTML = `
    <div class="form-row">
      <label>Macro name <input type="text" class="om-input" id="macro-name-in" value="${m.name.replace(/"/g,"&quot;")}" maxlength="24"/></label>
    </div>
    <div class="divider"></div>
    <div class="form-row">
      <label>Type <select class="om-select" id="ev-kind"><option value="Key">Key</option><option value="Modifier">Modifier</option><option value="MouseButton">Mouse</option></select></label>
      <label>Code <select class="om-select mono" id="ev-code"></select></label>
      <label>Delay (ms) <input type="number" class="om-input mono" id="ev-delay" min="0" max="4095" value="35"/></label>
    </div>
    <div class="btn-row wrap top-gap">
      <button class="rec-badge ${macroRec.active ? "is-live" : ""}" id="ev-record-btn">${macroRec.active ? `<svg viewBox="0 0 12 12" width="10" height="10" fill="currentColor" aria-hidden="true"><rect x="2" y="2" width="8" height="8" rx="1.5"/></svg>Stop recording` : `<svg viewBox="0 0 12 12" width="10" height="10" fill="currentColor" aria-hidden="true"><circle cx="6" cy="6" r="4"/></svg>Record keys`}</button>
      <button class="om-btn is-sm is-primary" id="ev-add-pair">Add press + release</button>
      <button class="om-btn is-sm" id="ev-add-down">Down</button>
      <button class="om-btn is-sm" id="ev-add-up">Up</button>
      <button class="om-btn is-sm is-ghost" id="ev-clear-all">Clear</button>
    </div>
    <div class="macro-events" id="ev-list"></div>
  `;

  document.getElementById("ev-record-btn").onclick = () => {
    macroRec.active = !macroRec.active;
    macroRec.lastT = performance.now();
    showToast(macroRec.active ? "Recording keys — press keys now, click Stop when done" : "Stopped macro recording", true);
    renderMacrosPage();
  };
  document.getElementById("ev-clear-all").onclick = () => {
    m.events = []; send("save_state", { state: state.app }); renderMacrosPage();
  };

  const kindEl = document.getElementById("ev-kind");
  const codeEl = document.getElementById("ev-code");
  const fillCodes = () => {
    const src = kindEl.value === "Key" ? HID_KEYS : kindEl.value === "Modifier" ? MOD_CODES : MOUSE_CODES;
    codeEl.innerHTML = src.map(([c, n]) => `<option value="${c}">${n}</option>`).join("");
  };
  fillCodes();
  kindEl.onchange = fillCodes;

  document.getElementById("macro-name-in").onchange = (e) => {
    m.name = e.target.value.trim() || `Macro ${m.slot}`;
    send("save_state", { state: state.app });
    renderMacrosPage();
  };

  const pushEv = (release, delay) => {
    if (m.events.length >= 125) return;
    m.events.push({ kind: kindEl.value, release, delay_ms: Math.max(0, Math.min(4095, delay)), code: parseInt(codeEl.value, 10) });
  };
  document.getElementById("ev-add-pair").onclick = () => {
    const d = parseInt(document.getElementById("ev-delay").value, 10) || 0;
    pushEv(false, d); pushEv(true, 25);
    send("save_state", { state: state.app }); renderMacrosPage();
  };
  document.getElementById("ev-add-down").onclick = () => {
    pushEv(false, parseInt(document.getElementById("ev-delay").value, 10) || 0);
    send("save_state", { state: state.app }); renderMacrosPage();
  };
  document.getElementById("ev-add-up").onclick = () => {
    pushEv(true, parseInt(document.getElementById("ev-delay").value, 10) || 0);
    send("save_state", { state: state.app }); renderMacrosPage();
  };

  const evList = document.getElementById("ev-list");
  const labelFor = (ev) => {
    const src = ev.kind === "Key" ? HID_KEYS : ev.kind === "Modifier" ? MOD_CODES : MOUSE_CODES;
    const n = src.find(([c]) => c === ev.code)?.[1] || `0x${ev.code.toString(16)}`;
    return `${n} ${ev.release ? "UP" : "DN"}`;
  };
  m.events.forEach((ev, idx) => {
    const row = document.createElement("div");
    row.className = "macro-ev-row mono";
    row.innerHTML = `
      <span style="color:${ev.release ? "var(--warn)" : "var(--ok)"}">${String(idx+1).padStart(2,"0")}. ${labelFor(ev)}</span>
      <div class="btn-row">
        <input type="number" class="ev-delay-in" min="0" max="4095" value="${ev.delay_ms}" title="Delay ms" aria-label="Event ${idx+1} delay in milliseconds"/>
        <button type="button" class="icon-btn" data-mv="-1" title="Move up" aria-label="Move event ${idx+1} up"><svg viewBox="0 0 16 16" width="13" height="13" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><polyline points="4 10 8 6 12 10"/></svg></button>
        <button type="button" class="icon-btn" data-mv="1" title="Move down" aria-label="Move event ${idx+1} down"><svg viewBox="0 0 16 16" width="13" height="13" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><polyline points="4 6 8 10 12 6"/></svg></button>
        <button type="button" class="icon-btn" data-rm="1" title="Remove" aria-label="Remove event ${idx+1}"><svg viewBox="0 0 16 16" width="13" height="13" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" aria-hidden="true"><line x1="4.5" y1="4.5" x2="11.5" y2="11.5"/><line x1="11.5" y1="4.5" x2="4.5" y2="11.5"/></svg></button>
      </div>`;
    row.querySelector(".ev-delay-in").onchange = (e) => {
      ev.delay_ms = Math.max(0, Math.min(4095, parseInt(e.target.value, 10) || 0));
      send("save_state", { state: state.app });
    };
    row.querySelectorAll("[data-mv]").forEach((b) => {
      b.onclick = () => {
        const dst = idx + parseInt(b.dataset.mv, 10);
        if (dst < 0 || dst >= m.events.length) return;
        const [item] = m.events.splice(idx, 1);
        m.events.splice(dst, 0, item);
        send("save_state", { state: state.app }); renderMacrosPage();
      };
    });
    row.querySelector("[data-rm]").onclick = () => {
      m.events.splice(idx, 1); send("save_state", { state: state.app }); renderMacrosPage();
    };
    evList.appendChild(row);
  });
}

function renderSystemPage() {
  const w = state.win;
  const spd = document.getElementById("win-speed");
  spd.value = String(w.pointer_speed); setRangeFill(spd);
  document.getElementById("win-speed-readout").textContent = `${w.pointer_speed} / 20`;
  document.getElementById("win-accel").setAttribute("aria-checked", String(w.enhance_precision));
  document.getElementById("win-swap").setAttribute("aria-checked", String(w.swap_buttons));
  document.getElementById("win-page").setAttribute("aria-checked", String(w.scroll_one_page));
  document.getElementById("win-lines-row").classList.toggle("hidden", w.scroll_one_page);
  const lines = document.getElementById("win-lines");
  lines.value = String(w.scroll_lines); setRangeFill(lines);
  document.getElementById("win-lines-readout").textContent = `${w.scroll_lines} lines`;
  const dbl = document.getElementById("win-dbl");
  dbl.value = String(w.double_click_ms); setRangeFill(dbl);
  document.getElementById("win-dbl-readout").textContent = `${w.double_click_ms} ms`;

  // Tray & Auto-switch controls
  if (state.app) {
    document.getElementById("sw-tray-mode").setAttribute("aria-checked", String(!!state.app.tray_mode));
    document.getElementById("sw-low-batt").setAttribute("aria-checked", String(state.app.low_battery_alert !== false));
    document.getElementById("sw-auto-switch").setAttribute("aria-checked", String(!!state.app.auto_switch_enabled));

    const fb = document.getElementById("fallback-profile-select");
    const rs = document.getElementById("rule-profile-sel");
    const opts = state.app.profiles.map((p, i) => `<option value="${i}">${i+1}. ${escHtml(p.name)}</option>`).join("");
    fb.innerHTML = opts; fb.value = String(state.app.fallback_profile || 0);
    rs.innerHTML = opts;

    const rulesEl = document.getElementById("app-rules-list");
    const rules = state.app.app_rules || [];
    if (!rules.length) {
      rulesEl.innerHTML = `<div class="setting-desc">No app rules yet (e.g. add <code>cs2.exe</code> → Esports).</div>`;
    } else {
      rulesEl.innerHTML = "";
      rules.forEach((r, ri) => {
        const pn = state.app.profiles[r.profile_index]?.name || `Profile ${r.profile_index+1}`;
        const row = document.createElement("div");
        row.className = "hid-item";
        row.innerHTML = `<div class="hid-item-top"><span class="mono" style="color:var(--accent)">${escHtml(r.exe_name)}</span><div class="btn-row"><span class="badge">${escHtml(pn)}</span><button type="button" class="icon-btn" title="Remove" aria-label="Remove rule for ${escHtml(r.exe_name)}">×</button></div></div>`;
        row.querySelector("button").onclick = () => {
          state.app.app_rules.splice(ri, 1);
          send("save_state", { state: state.app }); renderSystemPage();
        };
        rulesEl.appendChild(row);
      });
    }
  }

  renderSystemLive();
}

function renderSystemLive() {
  // HID list
  const hid = document.getElementById("hid-list");
  hid.innerHTML = "";
  if (!state.snap.collections.length) {
    hid.innerHTML = `<div class="setting-desc">No HID mice detected.</div>`;
  } else {
    state.snap.collections.forEach((c) => {
      const item = document.createElement("div");
      item.className = "hid-item";
      const isSen = c.vid === 0x248a;
      item.innerHTML = `
        <div class="hid-item-top">
          <strong class="mono" style="color:${isSen ? "var(--accent)" : "var(--text-1)"}">${c.vid.toString(16).toUpperCase().padStart(4,"0")}:${c.pid.toString(16).toUpperCase().padStart(4,"0")}</strong>
          <span class="badge ${isSen ? "is-accent" : ""}">${c.role}</span>
        </div>
        <div class="hid-item-meta mono">${c.product ? escHtml(c.product) + " · " : ""}FW 0x${c.version.toString(16).toUpperCase().padStart(4,"0")} · UP 0x${c.usage_page.toString(16).toUpperCase().padStart(4,"0")} · In ${c.input_len} · Out ${c.output_len} · Feat ${c.feature_len}</div>
      `;
      hid.appendChild(item);
    });
  }

  // Packet log
  const log = document.getElementById("packet-log");
  if (!state.logs.length) {
    log.innerHTML = `<span class="setting-desc">No packets logged yet.</span>`;
  } else {
    log.innerHTML = state.logs.slice(-80).map((e, i) => `
      <div class="log-row ${e.hex ? "is-copyable" : ""}" data-lidx="${i}" ${e.hex ? `title="Click to copy hex frame"` : ""}>
        <span style="color:var(--text-4)">${escHtml(e.timestamp)}</span>
        <span class="log-dir ${escHtml(e.direction)}">${escHtml(e.direction)}</span>
        <span style="color:var(--text-1)">${escHtml(e.summary)}</span>
        ${e.hex ? `<div class="log-hex">${escHtml(e.hex)}</div>` : ""}
      </div>
    `).join("");
    const slice = state.logs.slice(-80);
    log.querySelectorAll(".log-row.is-copyable").forEach((row) => {
      row.onclick = async () => {
        const entry = slice[parseInt(row.dataset.lidx, 10)];
        if (!entry?.hex) return;
        try {
          await navigator.clipboard.writeText(entry.hex);
          showToast("Copied raw HID hex frame", true);
        } catch {
          showToast("Clipboard unavailable", false);
        }
      };
    });
    log.scrollTop = log.scrollHeight;
  }
}

function recordBatterySample(pct) {
  const now = Date.now();
  const hist = state.battHistory;
  const last = hist[hist.length - 1];
  if (!last || last.p !== pct || now - last.t >= 5 * 60 * 1000) {
    hist.push({ t: now, p: pct });
    if (hist.length > 48) hist.splice(0, hist.length - 48);
    try { localStorage.setItem("omnimouse_batt_hist", JSON.stringify(hist)); } catch {}
  }
}

function renderBatterySparkline() {
  const wrap = document.getElementById("batt-history-wrap");
  const svg = document.getElementById("batt-history-svg");
  const meta = document.getElementById("batt-history-meta");
  if (!wrap || !svg || !meta) return;
  const hist = state.battHistory;
  if (!hist || hist.length < 2) {
    wrap.classList.add("hidden");
    return;
  }
  wrap.classList.remove("hidden");
  const W = 360, H = 54, padX = 4, padY = 6;
  const minT = hist[0].t, maxT = hist[hist.length - 1].t;
  const spanT = Math.max(1, maxT - minT);
  const pts = hist.map((pt) => {
    const x = padX + ((pt.t - minT) / spanT) * (W - padX * 2);
    const y = padY + (1 - Math.max(0, Math.min(100, pt.p)) / 100) * (H - padY * 2);
    return [x, y];
  });
  const lineD = pts.map(([x, y], i) => `${i === 0 ? "M" : "L"}${x.toFixed(1)},${y.toFixed(1)}`).join(" ");
  const areaD = `${lineD} L${pts[pts.length - 1][0].toFixed(1)},${(H - padY).toFixed(1)} L${pts[0][0].toFixed(1)},${(H - padY).toFixed(1)} Z`;
  svg.innerHTML = `<defs><linearGradient id="bh-fill" x1="0" y1="0" x2="0" y2="1"><stop offset="0%" stop-color="var(--accent)" stop-opacity="0.28"/><stop offset="100%" stop-color="var(--accent)" stop-opacity="0"/></linearGradient></defs><path d="${areaD}" fill="url(#bh-fill)"/><path d="${lineD}" fill="none" stroke="var(--accent)" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/><circle cx="${pts[pts.length - 1][0].toFixed(1)}" cy="${pts[pts.length - 1][1].toFixed(1)}" r="3.2" fill="var(--accent)"/>`;
  const mins = Math.max(1, Math.round(spanT / 60000));
  const spanLbl = mins >= 60 ? `${(mins / 60).toFixed(1)}h` : `${mins}m`;
  meta.textContent = `${hist[0].p}% → ${hist[hist.length - 1].p}% · ${spanLbl} (${hist.length} pts)`;
}

/* Polling Rate Oscilloscope Canvas (ported from OpenMouse polling-stats.ts, auto-scaling up to 8000 Hz) */
function computePollingStats(intervals) {
  const filtered = intervals.filter((ms) => ms > 0.05 && ms <= 1000);
  if (filtered.length < 2) {
    return { avgHz: 0, peakHz: 0, low5Hz: 0, stability: 0, dropouts: 0 };
  }
  const sortedInts = [...filtered].sort((a, b) => a - b);
  const medianInt = sortedInts[Math.floor(sortedInts.length / 2)] || 1;
  const hzValues = filtered.map((ms) => 1000 / ms).filter((h) => h > 0 && h < 20000);
  const sortedHz = [...hzValues].sort((a, b) => a - b);
  const sumMs = filtered.reduce((s, v) => s + v, 0);
  const avgHz = (filtered.length * 1000) / sumMs;
  const medianHz = 1000 / medianInt;
  const minValid = medianInt * 0.9;
  const peakHz = Math.min(
    filtered.reduce((mx, ms) => (ms >= minValid ? Math.max(mx, 1000 / ms) : mx), 0),
    medianHz
  ) || medianHz;
  const low5Hz = sortedHz[Math.max(0, Math.floor(sortedHz.length * 0.05))] || 0;
  const tol = medianInt * 0.5;
  const inBand = filtered.filter((ms) => ms >= medianInt - tol && ms <= medianInt + tol).length;
  const stability = (inBand / filtered.length) * 100;
  const dropouts = filtered.filter((ms) => ms > medianInt * 2.5).length;
  return { avgHz, peakHz, low5Hz, stability, dropouts };
}

function drawPollingCanvas() {
  const c = document.getElementById("polling-canvas");
  if (!c) return;
  const dpr = Math.min(window.devicePixelRatio || 1, 2);
  const w = c.clientWidth, h = c.clientHeight;
  if (w === 0 || h === 0) return;
  c.width = w * dpr; c.height = h * dpr;
  const ctx = c.getContext("2d");
  ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
  ctx.clearRect(0, 0, w, h);

  const acc = getComputedStyle(document.documentElement).getPropertyValue("--accent-rgb").trim() || "62 193 224";
  const [ar, ag, ab] = acc.split(/\s+/).map(Number);

  const s = state.tester.samples;
  const maxObs = s.length ? Math.max(...s) : 1000;
  const ceiling = maxObs > 4400 ? 8800 : maxObs > 2200 ? 4400 : maxObs > 1200 ? 2200 : 1200;
  const refs = ceiling === 8800 ? [1000, 4000, 8000] : ceiling === 4400 ? [1000, 2000, 4000] : ceiling === 2200 ? [500, 1000, 2000] : [250, 500, 1000];

  const tint = getComputedStyle(document.documentElement).getPropertyValue("--tint-rgb").trim() || "210 222 238";
  const [tr, tg, tb] = tint.split(/\s+/).map(Number);
  refs.forEach((ref) => {
    const y = h - (ref / ceiling) * (h - 20) - 10;
    ctx.strokeStyle = `rgba(${tr},${tg},${tb},0.09)`;
    ctx.setLineDash([4, 4]);
    ctx.beginPath(); ctx.moveTo(46, y); ctx.lineTo(w - 10, y); ctx.stroke();
    ctx.setLineDash([]);
    ctx.fillStyle = "rgba(141,152,168,0.85)";
    ctx.font = "10px Cascadia Mono, monospace";
    ctx.fillText(`${ref}`, 8, y + 3);
  });

  if (s.length >= 2) {
    document.getElementById("tester-overlay").style.opacity = "0";
    ctx.beginPath();
    s.forEach((hz, i) => {
      const x = 46 + (i / 119) * (w - 58);
      const y = h - Math.min(1, hz / ceiling) * (h - 20) - 10;
      if (i === 0) ctx.moveTo(x, y); else ctx.lineTo(x, y);
    });
    ctx.strokeStyle = `rgb(${ar},${ag},${ab})`;
    ctx.lineWidth = 2;
    ctx.stroke();

    ctx.lineTo(46 + ((s.length - 1) / 119) * (w - 58), h - 10);
    ctx.lineTo(46, h - 10);
    ctx.closePath();
    const grad = ctx.createLinearGradient(0, 0, 0, h);
    grad.addColorStop(0, `rgba(${ar},${ag},${ab},0.28)`);
    grad.addColorStop(1, `rgba(${ar},${ag},${ab},0)`);
    ctx.fillStyle = grad;
    ctx.fill();
  } else {
    document.getElementById("tester-overlay").style.opacity = "1";
  }
}

/* Navigation & Wiring */
function setPage(page) {
  state.page = page;
  if (page !== "universal") localStorage.setItem("omnimouse_last_page", page);
  document.querySelectorAll(".nav-item").forEach((n) => {
    const active = n.dataset.page === page;
    n.classList.toggle("is-active", active);
    if (active) n.setAttribute("aria-current", "page");
    else n.removeAttribute("aria-current");
  });
  document.querySelectorAll(".page").forEach((p) => p.classList.toggle("is-active", p.dataset.page === page));
  const titles = { universal:"Device studio", overview:"Overview", dpi:"DPI stages", lighting:"LED lighting", performance:"Performance", buttons:"Buttons", macros:"Macros", system:"Windows & HID" };
  document.getElementById("crumb-page").textContent = titles[page] || page;
  if (page === "performance") requestAnimationFrame(drawPollingCanvas);
}

window.__sentinelReceive = (msg) => {
  if (msg.type === "init") {
    state.app = msg.state;
    state.snap = msg.snapshot;
    state.logs = msg.logs || [];
    state.win = msg.win_mouse;
    state.lastSavedSnapshot = JSON.stringify(msg.state);
    renderAll();
  } else if (msg.type === "snapshot") {
    state.snap = msg.snapshot;
    if (msg.logs) state.logs = msg.logs;
    renderStatus();
    if (state.page === "system") renderSystemLive();
  } else if (msg.type === "toast") {
    showToast(msg.message, msg.ok);
  } else if (msg.type === "live_input") {
    const prof = activeProfile();
    if (prof) {
      const maxStage = Math.max(0, prof.dpi.stages.length - 1);
      prof.dpi.active_stage = Math.max(0, Math.min(maxStage, msg.active_stage || 0));
      if (msg.polling_hz) prof.polling_hz = msg.polling_hz;
      renderAll();
    }
  } else if (msg.type === "win_mouse") {
    state.win = msg.win_mouse;
    renderSystemPage();
  } else if (msg.type === "running_apps") {
    const wrap = document.getElementById("running-app-wrap");
    const sel = document.getElementById("running-app-select");
    const apps = msg.apps || [];
    if (!apps.length) {
      showToast("No other desktop app windows detected", false);
      return;
    }
    sel.innerHTML = `<option value="">Choose an open app…</option>` + apps.map((a) => `<option value="${escHtml(a)}">${escHtml(a)}</option>`).join("");
    wrap.classList.remove("hidden");
    sel.focus();
  } else if (msg.type === "imported_profiles") {
    state.app = msg.state;
    state.lastSavedSnapshot = JSON.stringify(msg.state);
    state.dirty = msg.state?.auto_apply ? 0 : state.dirty + 1;
    renderAll();
  } else if (msg.type === "export_json_ready") {
    const blob = new Blob([msg.json], { type: "application/json" });
    const a = document.createElement("a");
    const dt = new Date().toISOString().slice(0, 10);
    a.href = URL.createObjectURL(blob);
    a.download = `omnimouse-backup-${dt}.json`;
    a.click();
    setTimeout(() => URL.revokeObjectURL(a.href), 1500);
    showToast(`Exported backup (${a.download})`, true);
  } else if (msg.type === "auto_switched") {
    if (state.app) {
      state.app.active_profile = msg.profile_index;
      renderAll();
      showToast(`Auto-switched to ${activeProfile()?.name} (${msg.exe})`, true);
    }
  }
};

document.addEventListener("DOMContentLoaded", () => {
  // Mount real Cosmic Byte Sentinel photos with live RGB & DPI wheel masks
  document.getElementById("overview-mouse-mount").innerHTML = createMouseSvg("ov", true);
  document.getElementById("light-mouse-mount").innerHTML = createMouseSvg("lt", false);
  document.getElementById("btn-mouse-mount").innerHTML = createMouseSvg("bt", true);

  document.querySelectorAll("#overview-mouse-mount .sentinel-pin").forEach((g) => {
    const btnIdx = parseInt(g.dataset.btn, 10);
    g.onclick = () => { state.selectedBtn = btnIdx; setPage("buttons"); renderButtonsPage(); };
    g.onmouseenter = () => {
      const p = activeProfile();
      const pill = document.getElementById("overview-hover-pill");
      if (p && pill) {
        pill.textContent = `${btnIdx + 1} · ${BUTTON_LABELS[btnIdx]} → ${p.buttons[btnIdx].label}`;
        pill.classList.remove("hidden");
      }
    };
    g.onmouseleave = () => {
      const pill = document.getElementById("overview-hover-pill");
      if (pill) pill.classList.add("hidden");
    };
  });
  document.querySelectorAll("#btn-mouse-mount .sentinel-pin").forEach((g) => {
    g.onclick = () => { state.selectedBtn = parseInt(g.dataset.btn, 10); renderButtonsPage(); };
  });

  // Inline DPI stepper on hero stage
  const stepDpi = (dir) => {
    const p = activeProfile();
    if (!p || !p.dpi.stages.length) return;
    const clamped = Math.max(0, Math.min(p.dpi.stages.length - 1, p.dpi.active_stage || 0));
    p.dpi.active_stage = clamped;
    const st = p.dpi.stages[clamped];
    const curIdx = Math.max(0, PMW3325_LADDER.indexOf(st.dpi));
    const nextIdx = Math.max(0, Math.min(PMW3325_LADDER.length - 1, curIdx + dir));
    if (nextIdx === curIdx) return;
    st.dpi = PMW3325_LADDER[nextIdx];
    markDirty({ type: "apply_dpi", profile: p });
    renderAll();
  };
  document.getElementById("ov-dpi-minus").onclick = () => stepDpi(-1);
  document.getElementById("ov-dpi-plus").onclick = () => stepDpi(1);
  const dpiStepper = document.querySelector(".stage-dpi-stepper");
  if (dpiStepper) {
    dpiStepper.title = "Click − / + or scroll wheel to adjust DPI";
    dpiStepper.addEventListener("wheel", (e) => {
      e.preventDefault();
      stepDpi(e.deltaY < 0 ? 1 : -1);
    }, { passive: false });
  }

  // Command Palette (Ctrl+K) & Keyboard shortcuts
  const cmdBackdrop = document.getElementById("cmd-backdrop");
  const cmdInput = document.getElementById("cmd-input");
  const cmdList = document.getElementById("cmd-list");
  let cmdSel = 0;
  let cmdMatches = [];
  let cmdReturnFocus = null;

  const buildCommands = () => {
    const p = activeProfile();
    const list = [
      { label: "Apply all changes to mouse", group: "Action", run: applyAll },
      { label: "Save to onboard memory & exit", group: "Action", run: saveAndExit },
      { label: "Export JSON backup", group: "Backup", run: () => send("export_json") },
      { label: "Import JSON backup", group: "Backup", run: triggerImportJson },
      { label: "Refresh mouse status (0x20)", group: "Action", run: () => send("query_status") },
      { label: "Wake / ping mouse (0x0F)", group: "Action", run: () => send("ping") },
      { label: "Rescan HID devices", group: "Action", run: () => { send("rescan"); window.__omniStudio?.scanAllDevices?.(false); } },
      { label: "Open config folder (%APPDATA%\\omnimouse)", group: "System", run: () => send("open_config_folder") },
      { label: "Open Windows Mouse Settings", group: "System", run: () => send("open_win_mouse_settings") },
      { label: "Toggle minimize to system tray", group: "System", run: () => { if (state.app) { state.app.tray_mode = !state.app.tray_mode; send("save_state", { state: state.app }); renderSystemPage(); showToast(state.app.tray_mode ? "Tray mode enabled" : "Tray mode disabled", true); } } },
      { label: "Import official Sentinel .psf profiles", group: "Action", run: () => send("import_official_profiles") },
      { label: "Toggle compact sidebar", group: "View", run: () => { const c = document.getElementById("shell").classList.toggle("is-collapsed"); localStorage.setItem("omnimouse_sidebar_collapsed", c ? "1" : "0"); } },
      { label: "Keyboard shortcuts", group: "View", run: () => openShortcuts() },
      ...[["overview","Overview"],["dpi","DPI stages"],["lighting","LED lighting"],["performance","Performance"],["buttons","Buttons"],["macros","Macros"],["system","Windows & HID"]].map(([id, name]) => ({
        label: `Go to ${name}`, group: "Page", run: () => setPage(id),
      })),
    ];
    const devs = window.__omniStudio?.getDevices?.() || [];
    devs.forEach((d) => list.push({
      label: `Switch mouse: ${d.name}`, group: "Device",
      run: () => window.__omniStudio?.selectDevice?.(d.id),
    }));
    if (p) {
      list.push({ label: "DPI +1 step", group: "DPI", run: () => stepDpi(1) });
      list.push({ label: "DPI −1 step", group: "DPI", run: () => stepDpi(-1) });
      list.push({ label: state.app.auto_apply ? "Disable auto-apply" : "Enable auto-apply", group: "Action", run: () => { state.app.auto_apply = !state.app.auto_apply; send("save_state", { state: state.app }); renderAll(); } });
      p.dpi.stages.forEach((st, i) => {
        if (st.enabled) {
          list.push({
            label: `Active DPI stage S${i + 1} (${st.dpi} DPI)`, group: "DPI",
            run: () => { p.dpi.active_stage = i; markDirty({ type: "apply_dpi", profile: p }); renderAll(); },
          });
        }
      });
      [125,250,500,1000].forEach((hz) => list.push({
        label: `Set polling rate to ${hz} Hz`, group: "Performance",
        run: () => { p.polling_hz = hz; markDirty({ type: "apply_polling", hz }); renderAll(); },
      }));
      [1,2].forEach((mm) => list.push({
        label: `Set lift-off distance to ${mm} mm`, group: "Performance",
        run: () => { p.lift_off_mm = mm; markDirty({ type: "apply_lod", mm }); renderAll(); },
      }));
      LIGHTING_MODES.forEach((m) => list.push({
        label: `LED mode: ${m.label}`, group: "Lighting",
        run: () => { p.lighting.mode = m.id; markDirty({ type: "apply_lighting", profile: p }); renderAll(); },
      }));
      state.app.profiles.forEach((prof, i) => list.push({
        label: `Switch profile: ${prof.name}`, group: "Profile",
        run: () => { state.app.active_profile = i; markDirty({ type: "apply_profile", profile: activeProfile() }); renderAll(); },
      }));
      list.push({ label: "Match UI theme to active LED", group: "Appearance", run: matchUiThemeToMouseLed });
    }
    THEMES.forEach((t) => list.push({
      label: `Theme: ${t.label}`, group: "Appearance",
      run: () => { applyTheme(t.id); if (state.app) { state.app.accent = t.rust; send("save_state", { state: state.app }); } },
    }));
    return list;
  };

  const renderCmdList = () => {
    const q = cmdInput.value.trim().toLowerCase();
    cmdMatches = buildCommands().filter((c) => !q || c.label.toLowerCase().includes(q) || c.group.toLowerCase().includes(q));
    if (cmdSel >= cmdMatches.length) cmdSel = 0;
    cmdList.innerHTML = cmdMatches.length
      ? cmdMatches.slice(0, 14).map((c, i) => `<button type="button" class="cmd-item ${i === cmdSel ? "is-selected" : ""}" data-ci="${i}"><span>${escHtml(c.label)}</span><small>${escHtml(c.group)}</small></button>`).join("")
      : `<div class="setting-desc" style="padding:14px">No matching commands</div>`;
    cmdList.querySelectorAll(".cmd-item").forEach((el) => {
      el.onclick = () => { const c = cmdMatches[parseInt(el.dataset.ci, 10)]; closeCmd(); c?.run(); };
    });
  };
  const openCmd = () => {
    cmdReturnFocus = document.activeElement;
    cmdBackdrop.classList.remove("hidden");
    cmdBackdrop.setAttribute("aria-hidden", "false");
    cmdInput.value = "";
    cmdSel = 0;
    renderCmdList();
    cmdInput.focus();
  };
  const closeCmd = () => {
    cmdBackdrop.classList.add("hidden");
    cmdBackdrop.setAttribute("aria-hidden", "true");
    if (cmdReturnFocus && typeof cmdReturnFocus.focus === "function") {
      cmdReturnFocus.focus();
      cmdReturnFocus = null;
    }
  };

  // Keyboard Shortcuts modal (?)
  const scBackdrop = document.getElementById("shortcuts-backdrop");
  let scReturnFocus = null;
  const openShortcuts = () => {
    if (!scBackdrop) return;
    scReturnFocus = document.activeElement;
    scBackdrop.classList.remove("hidden");
    scBackdrop.setAttribute("aria-hidden", "false");
    document.getElementById("btn-close-shortcuts")?.focus();
  };
  const closeShortcuts = () => {
    if (!scBackdrop) return;
    scBackdrop.classList.add("hidden");
    scBackdrop.setAttribute("aria-hidden", "true");
    if (scReturnFocus && typeof scReturnFocus.focus === "function") {
      scReturnFocus.focus();
      scReturnFocus = null;
    }
  };
  document.getElementById("btn-open-shortcuts")?.addEventListener("click", openShortcuts);
  document.getElementById("btn-close-shortcuts")?.addEventListener("click", closeShortcuts);
  scBackdrop?.addEventListener("click", (e) => { if (e.target === scBackdrop) closeShortcuts(); });

  document.getElementById("btn-open-cmd").onclick = openCmd;
  cmdBackdrop.onclick = (e) => { if (e.target === cmdBackdrop) closeCmd(); };
  cmdInput.oninput = () => { cmdSel = 0; renderCmdList(); };
  cmdInput.onkeydown = (e) => {
    const max = Math.min(cmdMatches.length, 14);
    if (e.key === "ArrowDown") { e.preventDefault(); cmdSel = (cmdSel + 1) % Math.max(1, max); renderCmdList(); }
    else if (e.key === "ArrowUp") { e.preventDefault(); cmdSel = (cmdSel - 1 + Math.max(1, max)) % Math.max(1, max); renderCmdList(); }
    else if (e.key === "Enter" && cmdMatches[cmdSel]) { e.preventDefault(); const c = cmdMatches[cmdSel]; closeCmd(); c.run(); }
    else if (e.key === "Escape") closeCmd();
  };

  window.addEventListener("keydown", (e) => {
    if (macroRec.active && !e.repeat) {
      const m = state.app?.macros.find((x) => x.slot === state.selectedMacroSlot);
      const isMod = JS_MOD_TO_MASK[e.code];
      const isKey = JS_CODE_TO_HID[e.code];
      if (m && (isMod || isKey) && m.events.length < 125) {
        e.preventDefault();
        const now = performance.now();
        const delay = Math.max(0, Math.min(4095, Math.round(now - macroRec.lastT)));
        macroRec.lastT = now;
        m.events.push({ kind: isMod ? "Modifier" : "Key", release: false, delay_ms: delay, code: isMod || isKey });
        send("save_state", { state: state.app });
        renderMacrosPage();
        return;
      }
    }
    const isUniversal = document.getElementById("shell")?.classList.contains("is-universal");
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "k") { e.preventDefault(); openCmd(); return; }
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "s") {
      e.preventDefault();
      if (isUniversal) showToast("Settings apply immediately for this device", true);
      else applyAll();
      return;
    }
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "q") {
      e.preventDefault();
      if (isUniversal) showToast("Settings apply immediately — close the window to exit", true);
      else saveAndExit();
      return;
    }
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "r") {
      e.preventDefault();
      send("rescan");
      send("query_status");
      window.__omniStudio?.scanAllDevices?.(false);
      showToast("Rescanned devices & refreshed status", true);
      return;
    }
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "b") {
      e.preventDefault();
      const collapsed = document.getElementById("shell").classList.toggle("is-collapsed");
      localStorage.setItem("omnimouse_sidebar_collapsed", collapsed ? "1" : "0");
      return;
    }
    if (e.key === "Escape" && scBackdrop && !scBackdrop.classList.contains("hidden")) { closeShortcuts(); return; }
    if (e.key === "Escape" && !cmdBackdrop.classList.contains("hidden")) { closeCmd(); return; }
    const tag = (e.target.tagName || "").toLowerCase();
    if (!e.ctrlKey && !e.metaKey && !e.altKey && tag !== "input" && tag !== "select" && tag !== "textarea" && !e.target.isContentEditable && cmdBackdrop.classList.contains("hidden") && (!scBackdrop || scBackdrop.classList.contains("hidden"))) {
      if (e.key === "?") { e.preventDefault(); openShortcuts(); return; }
      const pages = isUniversal
        ? ["universal","performance","system"]
        : ["overview","dpi","lighting","performance","buttons","macros","system"];
      const num = parseInt(e.key, 10);
      if (num >= 1 && num <= pages.length) setPage(pages[num - 1]);
    }
  });
  window.addEventListener("keyup", (e) => {
    if (!macroRec.active) return;
    const m = state.app?.macros.find((x) => x.slot === state.selectedMacroSlot);
    const isMod = JS_MOD_TO_MASK[e.code];
    const isKey = JS_CODE_TO_HID[e.code];
    if (m && (isMod || isKey) && m.events.length < 125) {
      e.preventDefault();
      const now = performance.now();
      const delay = Math.max(0, Math.min(4095, Math.round(now - macroRec.lastT)));
      macroRec.lastT = now;
      m.events.push({ kind: isMod ? "Modifier" : "Key", release: true, delay_ms: delay, code: isMod || isKey });
      send("save_state", { state: state.app });
      renderMacrosPage();
    }
  });

  // Nav
  document.querySelectorAll(".nav-item").forEach((n) => n.onclick = () => setPage(n.dataset.page));
  document.querySelectorAll("[data-goto]").forEach((b) => b.onclick = () => setPage(b.dataset.goto));
  document.getElementById("sidebar-toggle").onclick = () => {
    const collapsed = document.getElementById("shell").classList.toggle("is-collapsed");
    localStorage.setItem("omnimouse_sidebar_collapsed", collapsed ? "1" : "0");
  };

  // Topbar & pending bar
  document.getElementById("profile-select").onchange = (e) => {
    state.app.active_profile = parseInt(e.target.value, 10);
    markDirty({ type: "apply_profile", profile: activeProfile() }); renderAll();
  };
  document.getElementById("auto-apply-toggle").onclick = () => {
    state.app.auto_apply = !state.app.auto_apply;
    send("save_state", { state: state.app });
    renderAll();
  };
  const applyAll = () => { resetLedEpoch(); send("apply_profile", { profile: activeProfile() }); state.dirty = 0; state.lastSavedSnapshot = JSON.stringify(state.app); updatePendingBar(); };
  const saveAndExit = () => { send("save_and_exit", { profile: activeProfile() }); };
  document.getElementById("btn-apply-all").onclick = applyAll;
  document.getElementById("btn-save-exit").onclick = saveAndExit;
  document.getElementById("btn-pending-apply").onclick = applyAll;

  // JSON Export / Import
  const triggerImportJson = () => document.getElementById("json-file-input").click();
  document.getElementById("btn-export-json").onclick = () => send("export_json");
  document.getElementById("btn-import-json").onclick = triggerImportJson;
  document.getElementById("btn-sys-export-json").onclick = () => send("export_json");
  document.getElementById("btn-sys-import-json").onclick = triggerImportJson;
  document.getElementById("json-file-input").onchange = async (e) => {
    const file = e.target.files?.[0];
    if (!file) return;
    const text = await file.text();
    send("import_json", { json: text });
    e.target.value = "";
  };

  // Tray & Auto-switch handlers
  document.getElementById("sw-tray-mode").onclick = () => {
    state.app.tray_mode = !state.app.tray_mode;
    send("save_state", { state: state.app }); renderSystemPage();
    showToast(state.app.tray_mode ? "Tray mode enabled — closing hides to system tray" : "Tray mode disabled — zero-daemon on close", true);
  };
  document.getElementById("sw-low-batt").onclick = () => {
    state.app.low_battery_alert = state.app.low_battery_alert === false ? true : false;
    send("save_state", { state: state.app }); renderSystemPage();
  };
  document.getElementById("sw-auto-switch").onclick = () => {
    state.app.auto_switch_enabled = !state.app.auto_switch_enabled;
    send("save_state", { state: state.app }); renderSystemPage();
    showToast(state.app.auto_switch_enabled ? "Per-app auto-switch enabled" : "Per-app auto-switch disabled", true);
  };
  document.getElementById("fallback-profile-select").onchange = (e) => {
    state.app.fallback_profile = parseInt(e.target.value, 10);
    send("save_state", { state: state.app });
  };
  const addAppRule = () => {
    const exe = document.getElementById("rule-exe-in").value.trim().toLowerCase();
    const idx = parseInt(document.getElementById("rule-profile-sel").value, 10);
    if (!exe) { showToast("Enter an executable name like cs2.exe", false); return; }
    if (!state.app.app_rules) state.app.app_rules = [];
    state.app.app_rules = state.app.app_rules.filter((r) => r.exe_name.toLowerCase() !== exe);
    state.app.app_rules.push({ exe_name: exe, profile_index: idx });
    document.getElementById("rule-exe-in").value = "";
    send("save_state", { state: state.app }); renderSystemPage();
    showToast(`Added rule: ${exe} → ${state.app.profiles[idx]?.name}`, true);
  };
  document.getElementById("btn-add-rule").onclick = addAppRule;
  document.getElementById("rule-exe-in").onkeydown = (e) => { if (e.key === "Enter") { e.preventDefault(); addAppRule(); } };
  document.getElementById("btn-pick-running").onclick = () => send("list_running_apps");
  document.getElementById("running-app-select").onchange = (e) => {
    if (e.target.value) {
      document.getElementById("rule-exe-in").value = e.target.value;
      e.target.value = "";
    }
  };
  document.getElementById("btn-open-config").onclick = () => send("open_config_folder");
  document.getElementById("btn-open-win-settings").onclick = () => send("open_win_mouse_settings");
  document.getElementById("btn-pending-discard").onclick = () => {
    if (state.lastSavedSnapshot) {
      state.app = JSON.parse(state.lastSavedSnapshot);
      send("save_state", { state: state.app });
    }
    state.dirty = 0;
    renderAll();
    showToast("Reverted unsaved changes", true);
  };

  // Actions
  document.getElementById("btn-rescan").onclick = () => send("rescan");
  document.getElementById("btn-sys-rescan").onclick = () => send("rescan");
  document.getElementById("btn-query-status").onclick = () => send("query_status");
  document.getElementById("btn-ping").onclick = () => send("ping");
  document.getElementById("btn-log-status").onclick = () => send("query_status");
  document.getElementById("btn-log-ping").onclick = () => send("ping");
  document.getElementById("btn-log-clear").onclick = () => { send("clear_logs"); state.logs = []; renderSystemPage(); };

  document.getElementById("btn-apply-dpi").onclick = () => { send("apply_dpi", { profile: activeProfile() }); state.dirty = 0; updatePendingBar(); };
  document.getElementById("btn-apply-lighting").onclick = () => { resetLedEpoch(); send("apply_lighting", { profile: activeProfile() }); state.dirty = 0; updatePendingBar(); };
  document.getElementById("btn-match-ui-led").onclick = matchUiThemeToMouseLed;

  // Quick presets
  document.querySelectorAll("[data-preset]").forEach((b) => {
    b.onclick = () => {
      const p = activeProfile();
      const k = b.dataset.preset;
      if (k === "power") { p.polling_hz=125; p.debounce_ms=12; p.sleep_minutes=3; p.lights_off_on_move=true; p.lighting.mode="Off"; }
      if (k === "office") { p.polling_hz=250; p.debounce_ms=8; p.sleep_minutes=5; p.lights_off_on_move=true; p.lighting.mode="Steady"; p.lighting.brightness=1; }
      if (k === "gaming") { p.polling_hz=1000; p.lift_off_mm=1; p.debounce_ms=2; p.sleep_minutes=8; p.lights_off_on_move=false; p.lighting.mode="ColorfulStreaming"; p.lighting.brightness=2; }
      if (k === "esports") { p.polling_hz=1000; p.lift_off_mm=1; p.debounce_ms=0; p.sleep_minutes=10; p.lights_off_on_move=true; p.motion_wakeup=true; p.lighting.mode="Off"; }
      markDirty({ type: "apply_profile", profile: p }); renderAll(); showToast(`Loaded "${b.querySelector(".preset-name").textContent}" preset`);
    };
  });

  // DPI presets
  document.querySelectorAll("[data-dpi-preset]").forEach((b) => {
    b.onclick = () => {
      const p = activeProfile();
      const map = { fps:[400,800,1600,3200,6400,10000], balanced:[800,1200,1600,2400,3200,6400], high:[1200,2000,3200,4800,7000,10000] };
      map[b.dataset.dpiPreset].forEach((v, i) => { p.dpi.stages[i].dpi = v; p.dpi.stages[i].enabled = i < 4; });
      if (p.dpi.active_stage >= 4) p.dpi.active_stage = 1;
      markDirty({ type: "apply_dpi", profile: p }); renderAll();
    };
  });

  // Profile rename / import / reset
  const renameProfile = () => {
    const v = document.getElementById("profile-rename-input").value.trim();
    if (!v) return;
    activeProfile().name = v; send("save_state", { state: state.app }); renderAll(); showToast(`Renamed profile to "${v}"`);
  };
  document.getElementById("btn-rename-profile").onclick = renameProfile;
  document.getElementById("profile-rename-input").onkeydown = (e) => { if (e.key === "Enter") { e.preventDefault(); renameProfile(); } };
  document.getElementById("btn-copy-profile").onclick = () => {
    if (!state.app || state.app.profiles.length < 2) return;
    const srcIdx = state.app.active_profile;
    const dstIdx = (srcIdx + 1) % state.app.profiles.length;
    const dstName = state.app.profiles[dstIdx].name;
    const copy = JSON.parse(JSON.stringify(state.app.profiles[srcIdx]));
    copy.name = dstName;
    state.app.profiles[dstIdx] = copy;
    state.app.active_profile = dstIdx;
    markDirty({ type: "apply_profile", profile: copy });
    renderAll();
    showToast(`Copied "${state.app.profiles[srcIdx].name}" → "${dstName}"`, true);
  };
  document.getElementById("btn-import-psf").onclick = () => send("import_official_profiles");
  let resetArmed = false;
  let resetTimer = null;
  const resetBtn = document.getElementById("btn-reset-profile");
  resetBtn.onclick = () => {
    if (!resetArmed) {
      resetArmed = true;
      resetBtn.textContent = "Confirm reset?";
      resetBtn.classList.add("is-danger-confirm");
      resetTimer = setTimeout(() => {
        resetArmed = false;
        resetBtn.textContent = "Reset";
        resetBtn.classList.remove("is-danger-confirm");
      }, 3500);
      return;
    }
    if (resetTimer) clearTimeout(resetTimer);
    resetArmed = false;
    resetBtn.textContent = "Reset";
    resetBtn.classList.remove("is-danger-confirm");
    send("reset_profile");
  };

  // Switches & sliders on Lighting & Performance
  const toggleMoveLed = () => {
    const p = activeProfile();
    p.lights_off_on_move = !p.lights_off_on_move;
    markDirty({ type: "apply_power", minutes: p.sleep_minutes, lights_off_on_move: p.lights_off_on_move });
    renderAll();
  };
  document.getElementById("sw-move-led").onclick = toggleMoveLed;
  document.getElementById("sw-perf-move-led").onclick = toggleMoveLed;
  document.getElementById("sw-motion-wake").onclick = () => {
    const p = activeProfile();
    p.motion_wakeup = !p.motion_wakeup;
    markDirty({ type: "apply_motion_wake", enabled: p.motion_wakeup });
    renderAll();
  };

  const deb = document.getElementById("range-debounce");
  deb.oninput = () => { setRangeFill(deb); document.getElementById("debounce-readout").textContent = `${deb.value} ms`; };
  deb.onchange = () => {
    const v = parseInt(deb.value, 10);
    activeProfile().debounce_ms = v; markDirty({ type: "apply_debounce", ms: v }); renderAll();
  };

  const slp = document.getElementById("range-sleep");
  slp.oninput = () => { setRangeFill(slp); document.getElementById("sleep-readout").textContent = `${slp.value} min`; };
  slp.onchange = () => {
    const p = activeProfile();
    p.sleep_minutes = parseInt(slp.value, 10);
    markDirty({ type: "apply_power", minutes: p.sleep_minutes, lights_off_on_move: p.lights_off_on_move });
    renderAll();
  };

  // High-precision Polling Analyzer (getCoalescedEvents / pointerrawupdate, up to 8000 Hz)
  const pad = document.getElementById("tester-pad");
  const handleSampleTime = (ts) => {
    const t = state.tester;
    t.events += 1;
    if (t.lastT > 0) {
      const dtMs = ts - t.lastT;
      if (dtMs > 0.08 && dtMs < 250) {
        t.intervals.push(dtMs);
        if (t.intervals.length > 600) t.intervals.shift();
        const hz = Math.min(10000, 1000 / dtMs);
        t.samples.push(hz);
        if (t.samples.length > 120) t.samples.shift();
      }
    }
    t.lastT = ts;
  };
  let lastDraw = 0;
  const onPointerSample = (ev) => {
    const list = typeof ev.getCoalescedEvents === "function" ? ev.getCoalescedEvents() : [ev];
    if (list && list.length) {
      for (const ce of list) handleSampleTime(ce.timeStamp || performance.now());
    } else {
      handleSampleTime(ev.timeStamp || performance.now());
    }
    const now = performance.now();
    if (now - lastDraw >= 32) {
      lastDraw = now;
      const t = state.tester;
      const recent = t.intervals.slice(-24).filter((ms) => ms > 0.05);
      const medLive = recent.length >= 3
        ? recent.map((ms) => 1000 / ms).sort((a, b) => a - b)[Math.floor(recent.length / 2)]
        : 0;
      const st = computePollingStats(t.intervals);
      document.getElementById("test-cur").textContent = `${Math.round(medLive || st.avgHz)} Hz`;
      document.getElementById("test-avg").textContent = `${Math.round(st.avgHz)} Hz`;
      document.getElementById("test-peak").textContent = `${Math.round(st.peakHz)} Hz`;
      document.getElementById("test-low5").textContent = `${Math.round(st.low5Hz)} Hz`;
      const stabEl = document.getElementById("test-stability");
      if (st.avgHz > 0) {
        stabEl.textContent = `${Math.round(st.stability)}%`;
        stabEl.className = `mono ${st.stability >= 90 ? "is-good" : st.stability >= 70 ? "is-mid" : "is-poor"}`;
      } else {
        stabEl.textContent = "–";
        stabEl.className = "mono";
      }
      document.getElementById("test-dropouts").textContent = String(st.dropouts);
      drawPollingCanvas();
    }
  };
  if ("onpointerrawupdate" in window) {
    pad.addEventListener("pointerrawupdate", onPointerSample);
  } else {
    pad.addEventListener("pointermove", onPointerSample);
  }
  document.getElementById("btn-reset-tester").onclick = () => {
    state.tester = { intervals: [], samples: [], lastT: 0, peak: 0, events: 0, cur: 0, avg: 0, low5: 0, stability: 0, dropouts: 0, startT: 0 };
    ["test-cur","test-avg","test-peak","test-low5"].forEach((id) => document.getElementById(id).textContent = "0 Hz");
    const stabEl = document.getElementById("test-stability");
    stabEl.textContent = "–";
    stabEl.className = "mono";
    document.getElementById("test-dropouts").textContent = "0";
    drawPollingCanvas();
  };

  // Switch & Scroll Tester (works with any mouse)
  const swPad = document.getElementById("switch-test-pad");
  if (swPad) {
    swPad.addEventListener("contextmenu", (e) => e.preventDefault());
    swPad.addEventListener("pointerdown", (e) => {
      if (e.button === 3 || e.button === 4 || e.button === 1) e.preventDefault();
      const idx = e.button;
      if (idx < 0 || idx > 4) return;
      const now = performance.now();
      const prev = state.switches.lastDown[idx];
      state.switches.lastDown[idx] = now;
      state.switches.counts[idx] += 1;
      const cntEl = document.getElementById(`sw-cnt-${idx}`);
      const chipEl = document.getElementById(`sw-btn-${idx}`);
      const chEl = document.getElementById(`sw-ch-${idx}`);
      if (cntEl) cntEl.textContent = String(state.switches.counts[idx]);
      if (chipEl) chipEl.classList.add("is-pressed");
      if (prev > 0 && now - prev < 80) {
        state.switches.chatter[idx] += 1;
        if (chipEl) chipEl.classList.add("has-chatter");
        if (chEl) {
          chEl.textContent = `Chatter (${state.switches.chatter[idx]})`;
          chEl.classList.remove("hidden");
        }
      }
    });
    swPad.addEventListener("pointerup", (e) => {
      document.getElementById(`sw-btn-${e.button}`)?.classList.remove("is-pressed");
    });
    swPad.addEventListener("pointerleave", () => {
      for (let i = 0; i <= 4; i++) document.getElementById(`sw-btn-${i}`)?.classList.remove("is-pressed");
    });
    swPad.addEventListener("wheel", (e) => {
      e.preventDefault();
      if (e.deltaY < 0) state.switches.scrollUp += 1;
      else if (e.deltaY > 0) state.switches.scrollDown += 1;
      const scEl = document.getElementById("sw-scroll-cnt");
      if (scEl) scEl.textContent = `${state.switches.scrollUp} / ${state.switches.scrollDown}`;
    }, { passive: false });
    document.getElementById("btn-reset-switches").onclick = () => {
      state.switches = { counts: [0,0,0,0,0], lastDown: [0,0,0,0,0], chatter: [0,0,0,0,0], scrollUp: 0, scrollDown: 0 };
      for (let i = 0; i <= 4; i++) {
        const cntEl = document.getElementById(`sw-cnt-${i}`);
        const chipEl = document.getElementById(`sw-btn-${i}`);
        const chEl = document.getElementById(`sw-ch-${i}`);
        if (cntEl) cntEl.textContent = "0";
        if (chipEl) chipEl.classList.remove("is-pressed", "has-chatter");
        if (chEl) chEl.classList.add("hidden");
      }
      const scEl = document.getElementById("sw-scroll-cnt");
      if (scEl) scEl.textContent = "0 / 0";
    };
  }

  // Offline eDPI & cm/360° Sensitivity Calculator (works with every mouse)
  const calcGame = document.getElementById("calc-game");
  const calcDpi = document.getElementById("calc-dpi");
  const calcSens = document.getElementById("calc-sens");
  const calcYaw = document.getElementById("calc-yaw");
  const updateCalc = () => {
    if (!calcDpi || !calcSens || !calcYaw) return;
    const dpi = Math.max(1, parseFloat(calcDpi.value) || 800);
    const sens = Math.max(0.001, parseFloat(calcSens.value) || 1);
    const yaw = Math.max(0.0001, parseFloat(calcYaw.value) || 0.022);
    const edpi = Math.round(dpi * sens);
    const in360 = 360 / (dpi * sens * yaw);
    const cm360 = in360 * 2.54;
    const tier = cm360 >= 55 ? "Low (arm)" : cm360 >= 38 ? "Low–medium" : cm360 >= 25 ? "Balanced" : cm360 >= 16 ? "Fast" : "Very fast (wrist)";
    const edpiEl = document.getElementById("calc-out-edpi");
    const cmEl = document.getElementById("calc-out-cm");
    const inEl = document.getElementById("calc-out-in");
    const tierEl = document.getElementById("calc-out-tier");
    if (edpiEl) edpiEl.textContent = edpi.toLocaleString();
    if (cmEl) cmEl.textContent = `${cm360.toFixed(2)} cm`;
    if (inEl) inEl.textContent = `${in360.toFixed(2)} in`;
    if (tierEl) tierEl.textContent = tier;
  };
  if (calcGame && calcYaw) {
    calcGame.addEventListener("change", () => {
      if (calcGame.value !== "custom") calcYaw.value = calcGame.value;
      updateCalc();
    });
    calcYaw.addEventListener("input", () => {
      if (calcGame.value !== "custom") calcGame.value = "custom";
      updateCalc();
    });
    calcDpi?.addEventListener("input", updateCalc);
    calcSens?.addEventListener("input", updateCalc);
    document.getElementById("btn-calc-use-dpi")?.addEventListener("click", () => {
      const uniDpi = window.__omniStudio?.getActiveDpi?.();
      const prof = activeProfile();
      const senDpi = prof?.dpi?.stages?.[prof.dpi.active_stage]?.dpi;
      const picked = uniDpi || senDpi || 800;
      calcDpi.value = String(picked);
      updateCalc();
      showToast(`Using active mouse DPI (${picked})`, true);
    });
    updateCalc();
  }

  // Custom fire key & macro bind
  document.getElementById("btn-assign-fire").onclick = () => {
    const iv = Math.max(5, Math.min(255, parseInt(document.getElementById("fire-interval").value, 10) || 50));
    const lp = Math.max(0, Math.min(255, parseInt(document.getElementById("fire-loop").value, 10) || 0));
    assignButton(state.selectedBtn, "Mouse", `Fire (${iv}ms, loop ${lp})`, [0x30, iv, lp]);
  };
  document.getElementById("btn-assign-macro").onclick = () => {
    const slot = parseInt(document.getElementById("bind-macro-slot").value, 10);
    if (!slot) { showToast("Create a macro first in the Macros tab", false); return; }
    const rep = Math.max(1, Math.min(255, parseInt(document.getElementById("bind-macro-repeat").value, 10) || 1));
    const m = state.app.macros.find((x) => x.slot === slot);
    assignButton(state.selectedBtn, "Macro", `${m?.name || "Macro"} (${rep}×)`, [0x90, 0x20 | slot, rep]);
  };

  // Macro creation / upload
  document.getElementById("btn-new-macro").onclick = () => {
    if (state.app.macros.length >= 15) { showToast("All 15 macro slots are full", false); return; }
    let slot = 1;
    while (state.app.macros.some((m) => m.slot === slot)) slot++;
    state.app.macros.push({ slot, name: `Macro ${slot}`, events: [] });
    state.selectedMacroSlot = slot;
    send("save_state", { state: state.app }); renderMacrosPage();
  };
  document.getElementById("btn-upload-macro").onclick = () => {
    const m = state.app.macros.find((x) => x.slot === state.selectedMacroSlot);
    if (m) send("upload_macro", { macro: m });
  };

  // Windows mouse controls
  const ws = document.getElementById("win-speed");
  ws.oninput = () => { state.win.pointer_speed = parseInt(ws.value, 10); setRangeFill(ws); document.getElementById("win-speed-readout").textContent = `${state.win.pointer_speed} / 20`; };
  document.getElementById("win-accel").onclick = () => { state.win.enhance_precision = !state.win.enhance_precision; renderSystemPage(); };
  document.getElementById("win-swap").onclick = () => { state.win.swap_buttons = !state.win.swap_buttons; renderSystemPage(); };
  document.getElementById("win-page").onclick = () => { state.win.scroll_one_page = !state.win.scroll_one_page; renderSystemPage(); };
  const wl = document.getElementById("win-lines");
  wl.oninput = () => { state.win.scroll_lines = parseInt(wl.value, 10); setRangeFill(wl); document.getElementById("win-lines-readout").textContent = `${state.win.scroll_lines} lines`; };
  const wd = document.getElementById("win-dbl");
  wd.oninput = () => { state.win.double_click_ms = parseInt(wd.value, 10); setRangeFill(wd); document.getElementById("win-dbl-readout").textContent = `${state.win.double_click_ms} ms`; };
  document.getElementById("btn-reload-win").onclick = () => send("reload_win_mouse");
  document.getElementById("btn-apply-win").onclick = () => send("apply_win_mouse", { win_mouse: state.win });
  let dblResetTimer = null;
  document.getElementById("btn-dbl-test").onclick = (e) => {
    const btn = e.currentTarget;
    if (dblResetTimer) clearTimeout(dblResetTimer);
    const now = performance.now();
    if (state.dblLast > 0 && now - state.dblLast <= 1400) {
      const ms = Math.round(now - state.dblLast);
      const ok = ms <= state.win.double_click_ms;
      btn.textContent = ok ? `Detected · ${ms} ms` : `Too slow · ${ms} ms`;
      state.dblLast = 0;
      dblResetTimer = setTimeout(() => { btn.textContent = "Double-click test pad"; }, 2200);
    } else {
      state.dblLast = now;
      btn.textContent = "Click again…";
      dblResetTimer = setTimeout(() => { state.dblLast = 0; btn.textContent = "Double-click test pad"; }, 1600);
    }
  };

  window.addEventListener("resize", () => {
    if (state.page === "performance") drawPollingCanvas();
  });
  document.addEventListener("visibilitychange", () => {
    if (document.hidden && ledRaf) { cancelAnimationFrame(ledRaf); ledRaf = 0; }
    else if (!document.hidden && !prefersReducedMotion.matches && !ledRaf) ledRaf = requestAnimationFrame(animateLeds);
  });
  if (localStorage.getItem("omnimouse_sidebar_collapsed") === "1") {
    document.getElementById("shell").classList.add("is-collapsed");
  }
  const savedPage = localStorage.getItem("omnimouse_last_page");
  if (savedPage && ["overview","dpi","lighting","performance","buttons","macros","system"].includes(savedPage)) {
    setPage(savedPage);
  }
  applyTheme(state.uiTheme);
  initAsciiField();
  if (prefersReducedMotion.matches) renderLedFrame(performance.now());
  else ledRaf = requestAnimationFrame(animateLeds);
  send("ready");
});
