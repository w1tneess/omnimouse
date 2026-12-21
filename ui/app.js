/* Sentinel Control v0.3.0 — Modern OpenMouse-inspired UI over native Rust Win32 HID IPC */

const PMW3325_LADDER = [
  200,300,400,500,600,700,800,900,1000,1100,1200,1300,1400,1500,1600,1700,1800,1900,2000,2100,
  2200,2300,2400,2500,2600,2700,2800,2900,3000,3100,3200,3300,3400,3500,3600,3700,3800,3900,4000,
  4100,4200,4300,4400,4500,4600,4700,4800,4900,5000,5500,6000,6400,7000,7500,8000,8500,9000,9500,10000,
];

const BUTTON_LABELS = ["Left button", "Right button", "Middle button", "Forward", "Backward", "DPI loop"];

const LIGHTING_MODES = [
  { id: "ColorfulStreaming", label: "Streaming",       desc: "Flowing spectrum wave with direction control",           colors: 0, dir: true,  speed: true,  bright: true,  pip: "linear-gradient(90deg,#ff5b7f,#ffd84d,#5dde89,#5bc8ff,#a78bfa)" },
  { id: "Breathing",         label: "Breathing",       desc: "Smoothly cycles and pulses through 1–7 custom colors",   colors: 7, dir: false, speed: true,  bright: true,  pip: "linear-gradient(90deg,#1a1f25,var(--accent),#1a1f25)" },
  { id: "Steady",            label: "Steady",          desc: "Solid static illumination in a single RGB color",        colors: 1, dir: false, speed: false, bright: true,  pip: "var(--accent)" },
  { id: "Neon",              label: "Neon",            desc: "Continuous full-spectrum smooth hue cycle",              colors: 0, dir: false, speed: true,  bright: true,  pip: "linear-gradient(90deg,#f43f5e,#f59e0b,#10b981,#3b82f6)" },
  { id: "Tail",              label: "Tail",            desc: "Sweeping comet trail glow along the lightbar",           colors: 0, dir: false, speed: true,  bright: true,  pip: "linear-gradient(90deg,transparent,var(--accent))" },
  { id: "ColorfulSteady",    label: "Colorful steady", desc: "Displays 7 static palette colors across zones",          colors: 7, dir: false, speed: false, bright: true,  pip: "linear-gradient(90deg,#ff4d4d,#4dff88,#4da6ff,#ffd24d,#d24dff)" },
  { id: "Flicker",           label: "Flicker",         desc: "Alternating dual-color flash pulse",                     colors: 2, dir: false, speed: true,  bright: true,  pip: "linear-gradient(90deg,#00ff88 50%,#fa006a 50%)" },
  { id: "Tailing",           label: "Tailing",         desc: "Chasing RGB ribbon orbiting the rear shell",             colors: 0, dir: false, speed: true,  bright: true,  pip: "linear-gradient(90deg,#0ea5e9,#22c55e,#eab308)" },
  { id: "Wave",              label: "Wave",            desc: "Rippling multi-color sine wave",                         colors: 0, dir: false, speed: true,  bright: true,  pip: "linear-gradient(90deg,#6366f1,#06b6d4,#22c55e,#ec4899)" },
  { id: "Off",               label: "Off",             desc: "Turn off all LED zones for maximum battery life",        colors: 0, dir: false, speed: false, bright: false, pip: "#272b32" },
];

const THEMES = [
  { id: "emerald", rust: "PhosphorGreen", label: "Emerald", hex: "#5dde89" },
  { id: "ice",     rust: "IceCyan",       label: "Ice",     hex: "#67d8ff" },
  { id: "amber",   rust: "SignalAmber",   label: "Amber",   hex: "#f2b84b" },
  { id: "violet",  rust: "VioletDusk",    label: "Violet",  hex: "#a78bfa" },
  { id: "crimson", rust: "Crimson",       label: "Crimson", hex: "#ff6b6b" },
  { id: "mono",    rust: "PhosphorGreen", label: "Mono",    hex: "#e5e8ec" },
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
  uiTheme: localStorage.getItem("sentinel_theme") || "emerald",
  lastSavedSnapshot: null,
  tester: { samples: [], lastT: 0, peak: 0, events: 0, cur: 0, avg: 0 },
  dblLast: 0,
};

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
  el.innerHTML = `<span class="status-dot ${ok ? "is-ok" : "is-bad"}"></span><span></span>`;
  el.lastChild.textContent = message;
  stack.appendChild(el);
  setTimeout(() => { el.style.opacity = "0"; setTimeout(() => el.remove(), 220); }, 3400);
}

function applyTheme(id) {
  state.uiTheme = id;
  localStorage.setItem("sentinel_theme", id);
  document.documentElement.classList.add("theme-switching");
  document.documentElement.dataset.theme = id;
  document.documentElement.offsetHeight; // force style flush
  requestAnimationFrame(() => document.documentElement.classList.remove("theme-switching"));
  renderThemeSelectors();
}

/* Sculpted SVG Cosmic Byte Sentinel Mouse */
function createMouseSvg(prefix) {
  return `
  <svg class="sentinel-svg" viewBox="0 0 260 360" xmlns="http://www.w3.org/2000/svg" role="img" aria-label="Cosmic Byte Sentinel mouse">
    <defs>
      <linearGradient id="${prefix}-shell" x1="0%" y1="0%" x2="100%" y2="100%">
        <stop offset="0%" stop-color="#2a2f37"/>
        <stop offset="35%" stop-color="#191c22"/>
        <stop offset="78%" stop-color="#101216"/>
        <stop offset="100%" stop-color="#1b1f25"/>
      </linearGradient>
      <linearGradient id="${prefix}-btn" x1="0%" y1="0%" x2="0%" y2="100%">
        <stop offset="0%" stop-color="#313741"/>
        <stop offset="55%" stop-color="#1c2026"/>
        <stop offset="100%" stop-color="#14171c"/>
      </linearGradient>
      <linearGradient id="${prefix}-rim" x1="0%" y1="0%" x2="0%" y2="100%">
        <stop offset="0%" stop-color="rgba(255,255,255,0.22)"/>
        <stop offset="45%" stop-color="rgba(255,255,255,0.04)"/>
        <stop offset="100%" stop-color="rgba(255,255,255,0.12)"/>
      </linearGradient>
      <radialGradient id="${prefix}-core-glow" cx="50%" cy="62%" r="45%">
        <stop offset="0%" class="${prefix}-led-mid" stop-color="#5dde89" stop-opacity="0.72"/>
        <stop offset="65%" class="${prefix}-led-bot" stop-color="#5dde89" stop-opacity="0.18"/>
        <stop offset="100%" stop-color="#000" stop-opacity="0"/>
      </radialGradient>
      <linearGradient id="${prefix}-arc-grad" x1="0%" y1="0%" x2="100%" y2="0%">
        <stop offset="0%" class="${prefix}-led-0" stop-color="#ff5b7f"/>
        <stop offset="50%" class="${prefix}-led-1" stop-color="#5dde89"/>
        <stop offset="100%" class="${prefix}-led-2" stop-color="#67d8ff"/>
      </linearGradient>
      <filter id="${prefix}-bloom" filterUnits="userSpaceOnUse" x="0" y="0" width="260" height="360">
        <feGaussianBlur stdDeviation="5.5" result="b"/>
        <feMerge><feMergeNode in="b"/><feMergeNode in="SourceGraphic"/></feMerge>
      </filter>
    </defs>

    <!-- Contact shadow -->
    <ellipse cx="130" cy="316" rx="72" ry="18" fill="rgba(0,0,0,0.62)"/>

    <!-- Side buttons (Forward = 3, Backward = 4) -->
    <g class="svg-btn-zone" data-btn="3">
      <path class="zone-hit" d="M58 140 C51 140 49 145 49 152 L49 180 C49 186 52 190 58 190 Z" fill="#232830" stroke="rgba(255,255,255,0.14)" stroke-width="1"/>
    </g>
    <g class="svg-btn-zone" data-btn="4">
      <path class="zone-hit" d="M58 197 C51 197 49 201 49 208 L49 235 C49 241 52 245 58 245 Z" fill="#232830" stroke="rgba(255,255,255,0.14)" stroke-width="1"/>
    </g>

    <!-- Sculpted outer body silhouette -->
    <path d="M130 28 C178 28 202 68 203 128 C204 176 210 212 204 260 C197 308 168 330 130 330 C92 330 63 308 56 260 C50 212 56 176 57 128 C58 68 82 28 130 28 Z"
          fill="url(#${prefix}-shell)" stroke="url(#${prefix}-rim)" stroke-width="1.4"/>

    <!-- Subtle internal palm RGB diffuser glow -->
    <ellipse cx="130" cy="236" rx="54" ry="62" fill="url(#${prefix}-core-glow)"/>

    <!-- Left Click paddle (0) -->
    <g class="svg-btn-zone" data-btn="0">
      <path class="zone-hit" d="M126 32 C84 32 62 69 61 124 C60 138 61 146 66 150 C87 154 108 156 126 156 L126 124 L117 124 C114 124 113 122 113 118 L113 78 C113 73 115 70 120 70 L126 70 Z"
            fill="url(#${prefix}-btn)" stroke="rgba(255,255,255,0.08)" stroke-width="1"/>
    </g>

    <!-- Right Click paddle (1) -->
    <g class="svg-btn-zone" data-btn="1">
      <path class="zone-hit" d="M134 32 C176 32 198 69 199 124 C200 138 199 146 194 150 C173 154 152 156 134 156 L134 124 L143 124 C146 124 147 122 147 118 L147 78 C147 73 145 70 140 70 L134 70 Z"
            fill="url(#${prefix}-btn)" stroke="rgba(255,255,255,0.08)" stroke-width="1"/>
    </g>

    <!-- Recessed center well -->
    <rect x="115" y="66" width="30" height="88" rx="14" fill="#090a0c" stroke="rgba(255,255,255,0.05)" stroke-width="1"/>

    <!-- Scroll wheel / Middle Click (2) -->
    <g class="svg-btn-zone" data-btn="2">
      <rect class="zone-hit" x="120" y="72" width="20" height="52" rx="9" fill="#1e2228" stroke="rgba(255,255,255,0.16)" stroke-width="1"/>
      <rect class="${prefix}-dpi-ring" x="121.5" y="74" width="17" height="48" rx="8" fill="none" stroke="#5dde89" stroke-width="2" opacity="0.9" filter="url(#${prefix}-bloom)"/>
      <g stroke="#0c0e11" stroke-width="1.6" stroke-linecap="round">
        <line x1="125" y1="84" x2="135" y2="84"/>
        <line x1="125" y1="91" x2="135" y2="91"/>
        <line x1="125" y1="98" x2="135" y2="98"/>
        <line x1="125" y1="105" x2="135" y2="105"/>
        <line x1="125" y1="112" x2="135" y2="112"/>
      </g>
    </g>

    <!-- DPI Loop button (5) -->
    <g class="svg-btn-zone" data-btn="5">
      <rect class="zone-hit" x="122" y="131" width="16" height="19" rx="5" fill="#252a32" stroke="rgba(255,255,255,0.16)" stroke-width="1"/>
    </g>

    <!-- Subtle body seam -->
    <path d="M62 156 Q130 172 198 156" fill="none" stroke="rgba(0,0,0,0.55)" stroke-width="1.6"/>
    <path d="M62 157.5 Q130 173.5 198 157.5" fill="none" stroke="rgba(255,255,255,0.06)" stroke-width="0.9"/>

    <!-- Honeycomb palm perforations -->
    <g fill="#0b0d10" stroke="rgba(255,255,255,0.06)" stroke-width="0.7">
      <circle cx="110" cy="204" r="5"/><circle cx="130" cy="204" r="5"/><circle cx="150" cy="204" r="5"/>
      <circle cx="100" cy="221" r="5"/><circle cx="120" cy="221" r="5"/><circle cx="140" cy="221" r="5"/><circle cx="160" cy="221" r="5"/>
      <circle cx="110" cy="238" r="5"/><circle cx="130" cy="238" r="5"/><circle cx="150" cy="238" r="5"/>
      <circle cx="120" cy="255" r="5"/><circle cx="140" cy="255" r="5"/>
    </g>

    <!-- Glowing Sentinel emblem ring -->
    <circle class="${prefix}-crest" cx="130" cy="238" r="14" fill="none" stroke="#5dde89" stroke-width="2" filter="url(#${prefix}-bloom)"/>
    <text class="${prefix}-crest-txt" x="130" y="242.5" text-anchor="middle" fill="#5dde89" font-size="12" font-weight="700" font-family="DM Sans, sans-serif">S</text>

    <!-- Rear curved RGB lightbar diffuser -->
    <path class="${prefix}-lightbar" d="M74 282 C90 318 170 318 186 282" fill="none" stroke="url(#${prefix}-arc-grad)" stroke-width="4.2" stroke-linecap="round" filter="url(#${prefix}-bloom)"/>

    <!-- Clean numbered callout pins -->
    <g class="svg-callout">
      <circle cx="92" cy="96" r="9" fill="#181b20" stroke="rgba(255,255,255,0.22)" stroke-width="1"/>
      <text x="92" y="99.5" text-anchor="middle" fill="#eef0f2" font-size="9.5" font-weight="600">1</text>
      <circle cx="168" cy="96" r="9" fill="#181b20" stroke="rgba(255,255,255,0.22)" stroke-width="1"/>
      <text x="168" y="99.5" text-anchor="middle" fill="#eef0f2" font-size="9.5" font-weight="600">2</text>
      <circle cx="130" cy="52" r="9" fill="#181b20" stroke="rgba(255,255,255,0.22)" stroke-width="1"/>
      <text x="130" y="55.5" text-anchor="middle" fill="#eef0f2" font-size="9.5" font-weight="600">3</text>
      <circle cx="32" cy="165" r="9" fill="#181b20" stroke="rgba(255,255,255,0.22)" stroke-width="1"/>
      <text x="32" y="168.5" text-anchor="middle" fill="#eef0f2" font-size="9.5" font-weight="600">4</text>
      <circle cx="32" cy="221" r="9" fill="#181b20" stroke="rgba(255,255,255,0.22)" stroke-width="1"/>
      <text x="32" y="224.5" text-anchor="middle" fill="#eef0f2" font-size="9.5" font-weight="600">5</text>
      <circle cx="162" cy="141" r="9" fill="#181b20" stroke="rgba(255,255,255,0.22)" stroke-width="1"/>
      <text x="162" y="144.5" text-anchor="middle" fill="#eef0f2" font-size="9.5" font-weight="600">6</text>
    </g>
  </svg>`;
}

function sampleLed(cfg, timeSec, zone) {
  if (!cfg) return [93, 222, 137];
  const bright = [0.3, 0.55, 0.78, 1.0][cfg.brightness] ?? 1.0;
  const speed = [0.38, 0.78, 1.4][cfg.speed] ?? 0.78;
  const t = timeSec * speed;
  const dir = cfg.direction === 1 ? -1 : 1;
  const scale = (rgb, f) => rgb.map((v) => Math.round(v * Math.max(0, Math.min(1, f))));

  switch (cfg.mode) {
    case "Off": return [44, 48, 56];
    case "ColorfulStreaming": return scale(hsvRgb(t * 0.24 * dir + zone * 0.65, 0.88, 1), bright);
    case "Breathing": {
      const list = cfg.breathing_colors?.length ? cfg.breathing_colors : [[93,222,137]];
      const idx = Math.floor(t * 0.35) % list.length;
      const pulse = Math.max(0.1, 0.5 - 0.5 * Math.cos(t * Math.PI * 2 * 0.35));
      return scale(list[idx], bright * pulse);
    }
    case "Steady": return scale(cfg.steady_color || [93,222,137], bright);
    case "Neon": return scale(hsvRgb(t * 0.2, 0.92, 1), bright);
    case "Tail": {
      const head = ((t * 0.65) % 1 + 1) % 1;
      const d = ((zone - head) % 1 + 1) % 1;
      return scale(hsvRgb(t * 0.14 + zone * 0.22, 0.86, 1), bright * Math.max(0.1, 1 - d * 1.4));
    }
    case "ColorfulSteady": {
      const cols = cfg.multi_colors || [[255,0,0],[0,255,0],[0,0,255],[255,255,0],[0,255,255],[255,0,255],[255,255,255]];
      const i = Math.min(cols.length - 1, Math.floor(zone * cols.length));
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
      return scale(hsvRgb(head + zone * 0.4, 0.9, 1), bright * Math.max(0.12, 1 - d * 3));
    }
    case "Wave": {
      const w = 0.5 + 0.5 * Math.sin(t * 2.4 + zone * 5);
      return scale(hsvRgb(t * 0.16 + zone * 0.5, 0.9, 0.4 + 0.6 * w), bright);
    }
    default: return [93, 222, 137];
  }
}

/* Init ambient ASCII field (OpenMouse signature motif) */
function initAsciiField() {
  const canvas = document.getElementById("ascii-field");
  if (!canvas) return;
  const ctx = canvas.getContext("2d");
  const chars = [".", "·", ":", "+", "◦"];
  const reduced = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
  let w = 0, h = 0, raf = 0;

  function resize() {
    const dpr = Math.min(window.devicePixelRatio || 1, 2);
    w = canvas.clientWidth;
    h = canvas.clientHeight;
    canvas.width = w * dpr;
    canvas.height = h * dpr;
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
  }
  resize();
  window.addEventListener("resize", resize);

  function draw(now) {
    const t = now * 0.0006;
    ctx.clearRect(0, 0, w, h);
    const accent = getComputedStyle(document.documentElement).getPropertyValue("--accent-rgb").trim() || "93 222 137";
    const [r, g, b] = accent.split(/\s+/).map(Number);
    ctx.font = "500 11px Cascadia Mono, Consolas, monospace";
    const gx = 20, gy = 18;
    for (let y = gy; y < h; y += gy) {
      for (let x = gx; x < w; x += gx) {
        const nx = x / w, ny = y / h;
        const v = Math.sin(nx * 5.2 + t) * Math.cos(ny * 4.4 - t * 0.7) * 0.5 + 0.5;
        const alpha = v * 0.28 * Math.min(1, nx * 1.4) * Math.min(1, (1 - ny) * 1.4);
        if (alpha < 0.04) continue;
        const ch = chars[Math.min(chars.length - 1, Math.floor(v * chars.length))];
        ctx.fillStyle = `rgba(${r},${g},${b},${alpha.toFixed(3)})`;
        ctx.fillText(ch, x, y);
      }
    }
    if (!reduced) raf = requestAnimationFrame(draw);
  }
  draw(0);
}

/* Animate all mounted mouse SVGs + lightbar */
function animateLeds(now) {
  const prof = activeProfile();
  if (prof) {
    const t = now * 0.001;
    const c0 = sampleLed(prof.lighting, t, 0.05);
    const c1 = sampleLed(prof.lighting, t, 0.5);
    const c2 = sampleLed(prof.lighting, t, 0.95);
    const dpiRgb = prof.dpi.stages[prof.dpi.active_stage]?.color || [93, 222, 137];
    const isOff = prof.lighting.mode === "Off";

    ["ov", "lt", "bt"].forEach((p) => {
      document.querySelectorAll(`.${p}-led-0`).forEach((el) => el.setAttribute("stop-color", rgbCss(c0)));
      document.querySelectorAll(`.${p}-led-1`).forEach((el) => el.setAttribute("stop-color", rgbCss(c1)));
      document.querySelectorAll(`.${p}-led-2`).forEach((el) => el.setAttribute("stop-color", rgbCss(c2)));
      document.querySelectorAll(`.${p}-led-mid`).forEach((el) => el.setAttribute("stop-color", rgbCss(c1)));
      document.querySelectorAll(`.${p}-led-bot`).forEach((el) => el.setAttribute("stop-color", rgbCss(c2)));
      document.querySelectorAll(`.${p}-dpi-ring`).forEach((el) => el.setAttribute("stroke", rgbCss(dpiRgb)));
      document.querySelectorAll(`.${p}-crest`).forEach((el) => {
        el.setAttribute("stroke", isOff ? "#363b44" : rgbCss(c1));
      });
      document.querySelectorAll(`.${p}-crest-txt`).forEach((el) => {
        el.setAttribute("fill", isOff ? "#545962" : rgbCss(c1));
      });
      document.querySelectorAll(`.${p}-lightbar`).forEach((el) => {
        el.setAttribute("opacity", isOff ? "0.22" : "1");
      });
    });

    const glowCss = isOff ? "transparent" : rgbCss(c1);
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
        const stops = [];
        for (let i = 0; i <= 6; i++) stops.push(`${rgbCss(sampleLed(prof.lighting, t, i / 6))} ${Math.round(i / 6 * 100)}%`);
        bar.style.background = `linear-gradient(90deg, ${stops.join(",")})`;
        bar.style.boxShadow = `inset 0 0 0 1px rgba(255,255,255,0.08), 0 0 24px -6px ${rgbCss(c1, 0.75)}`;
      }
    }
  }
  requestAnimationFrame(animateLeds);
}

/* Rendering Helpers */
function markDirty(autoCmd = null) {
  state.dirty += 1;
  send("save_state", { state: state.app });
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
    b.className = `theme-dot ${state.uiTheme === t.id ? "is-active" : ""}`;
    b.style.background = t.hex;
    b.title = t.label;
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
      b.className = `theme-tile ${state.uiTheme === t.id ? "is-active" : ""}`;
      b.innerHTML = `<span class="theme-swatch" style="background:${t.hex}"></span><span>${t.label}</span>`;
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
  } else {
    fill.setAttribute("width", "0");
    battWrap.style.color = "var(--text-4)";
  }

  document.getElementById("sb-meta").textContent = st ? `${st.model_tag} · ${sensorName(st.sensor_code)}` : "248A:5B2F · Waiting";
  document.getElementById("badge-model").textContent = st ? `${st.model_tag} · ${sensorName(st.sensor_code)}` : "M019 · PMW3325";
  document.getElementById("badge-sleep").classList.toggle("hidden", !(connected && st && !st.linked));
  document.getElementById("badge-offline").classList.toggle("hidden", connected);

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
      <button type="button" class="switch" role="switch" aria-checked="${st.enabled}" title="Enable stage ${i+1}"></button>
      <button type="button" class="dpi-stage-btn">Stage ${i + 1}</button>
      <input type="range" class="om-range" min="0" max="${PMW3325_LADDER.length - 1}" step="1" value="${idx}" ${!st.enabled ? "disabled" : ""}/>
      <span class="dpi-num mono">${st.dpi} DPI</span>
      <span class="dpi-code mono">0x${(idx + 1).toString(16).toUpperCase().padStart(2, "0")}</span>
      <input type="color" class="color-input" value="${rgbToHex(st.color)}" title="Stage ${i+1} LED color"/>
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
    pal.innerHTML = `<span class="setting-title">Static color</span><div class="palette-row"><div class="palette-chip"><input type="color" class="color-input" id="steady-col" value="${rgbToHex(l.steady_color)}"/><span class="mono">${rgbToHex(l.steady_color).toUpperCase()}</span></div></div>`;
    document.getElementById("steady-col").onchange = (e) => {
      l.steady_color = hexToRgb(e.target.value); markDirty({ type: "apply_lighting", profile: prof }); renderAll();
    };
  } else if (l.mode === "Breathing") {
    pal.innerHTML = `<span class="setting-title">Breathing palette (1–7 colors)</span><div class="palette-row" id="br-row"></div>`;
    const row = document.getElementById("br-row");
    l.breathing_colors.forEach((rgb, i) => {
      const chip = document.createElement("div");
      chip.className = "palette-chip";
      chip.innerHTML = `<input type="color" class="color-input" value="${rgbToHex(rgb)}"/>${l.breathing_colors.length > 1 ? `<button class="icon-btn" title="Remove">×</button>` : ""}`;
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
        const curAcc = THEMES.find((t) => t.id === state.uiTheme)?.hex || "#5dde89";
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
      inp.onchange = () => { l.multi_colors[i] = hexToRgb(inp.value); markDirty({ type: "apply_lighting", profile: prof }); renderAll(); };
      row.appendChild(inp);
    });
  } else if (l.mode === "Flicker") {
    pal.innerHTML = `<span class="setting-title">Dual flicker colors</span><div class="palette-row" id="fl-row"></div>`;
    const row = document.getElementById("fl-row");
    l.flicker_colors.forEach((rgb, i) => {
      const inp = document.createElement("input");
      inp.type = "color"; inp.className = "color-input"; inp.value = rgbToHex(rgb);
      inp.onchange = () => { l.flicker_colors[i] = hexToRgb(inp.value); markDirty({ type: "apply_lighting", profile: prof }); renderAll(); };
      row.appendChild(inp);
    });
  }
}

function renderPerformancePage() {
  const prof = activeProfile();
  renderSegmented("seg-polling", [[125,"125 Hz"],[250,"250 Hz"],[500,"500 Hz"],[1000,"1000 Hz"]], prof.polling_hz, (v) => {
    prof.polling_hz = v; markDirty({ type: "apply_polling", hz: v }); renderAll();
  });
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

  document.querySelectorAll("#btn-mouse-mount .svg-btn-zone").forEach((g) => {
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
      card.innerHTML = `<div><strong>Slot ${m.slot} · ${m.name}</strong><div class="setting-desc">${m.events.length} / 125 events</div></div><button class="om-btn is-sm is-ghost">Delete</button>`;
      card.onclick = () => { state.selectedMacroSlot = m.slot; renderMacrosPage(); };
      card.querySelector("button").onclick = (e) => {
        e.stopPropagation();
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
  document.getElementById("macro-editor-meta").textContent = `${m.events.length} / 125 hardware events`;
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
      <button class="om-btn is-sm is-primary" id="ev-add-pair">Add press + release</button>
      <button class="om-btn is-sm" id="ev-add-down">Add down</button>
      <button class="om-btn is-sm" id="ev-add-up">Add up</button>
    </div>
    <div class="macro-events" id="ev-list"></div>
  `;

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
    return `${n} ${ev.release ? "UP" : "DN"} · ${ev.delay_ms} ms`;
  };
  m.events.forEach((ev, idx) => {
    const row = document.createElement("div");
    row.className = "macro-ev-row mono";
    row.innerHTML = `<span style="color:${ev.release ? "var(--warn)" : "var(--ok)"}">${String(idx+1).padStart(2,"0")}. ${labelFor(ev)}</span><button class="icon-btn" title="Remove">×</button>`;
    row.querySelector("button").onclick = () => {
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
        <div class="hid-item-meta mono">${c.product ? c.product + " · " : ""}FW 0x${c.version.toString(16).toUpperCase().padStart(4,"0")} · UP 0x${c.usage_page.toString(16).toUpperCase().padStart(4,"0")} · In ${c.input_len} · Out ${c.output_len} · Feat ${c.feature_len}</div>
      `;
      hid.appendChild(item);
    });
  }

  // Packet log
  const log = document.getElementById("packet-log");
  if (!state.logs.length) {
    log.innerHTML = `<span class="setting-desc">No packets logged yet.</span>`;
  } else {
    log.innerHTML = state.logs.slice(-80).map((e) => `
      <div class="log-row">
        <span style="color:var(--text-4)">${e.timestamp}</span>
        <span class="log-dir ${e.direction}">${e.direction}</span>
        <span style="color:var(--text-1)">${e.summary}</span>
        ${e.hex ? `<div class="log-hex">${e.hex}</div>` : ""}
      </div>
    `).join("");
    log.scrollTop = log.scrollHeight;
  }
}

/* Polling Rate Oscilloscope Canvas */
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

  const acc = getComputedStyle(document.documentElement).getPropertyValue("--accent-rgb").trim() || "93 222 137";
  const [ar, ag, ab] = acc.split(/\s+/).map(Number);

  [250, 500, 1000].forEach((ref) => {
    const y = h - (ref / 1200) * (h - 20) - 10;
    ctx.strokeStyle = "rgba(214,228,240,0.08)";
    ctx.setLineDash([4, 4]);
    ctx.beginPath(); ctx.moveTo(46, y); ctx.lineTo(w - 10, y); ctx.stroke();
    ctx.setLineDash([]);
    ctx.fillStyle = "rgba(127,133,142,0.75)";
    ctx.font = "10px Cascadia Mono, monospace";
    ctx.fillText(`${ref}`, 10, y + 3);
  });

  const s = state.tester.samples;
  if (s.length >= 2) {
    document.getElementById("tester-overlay").style.opacity = "0";
    ctx.beginPath();
    s.forEach((hz, i) => {
      const x = 46 + (i / 119) * (w - 58);
      const y = h - Math.min(1, hz / 1200) * (h - 20) - 10;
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
  document.querySelectorAll(".nav-item").forEach((n) => n.classList.toggle("is-active", n.dataset.page === page));
  document.querySelectorAll(".page").forEach((p) => p.classList.toggle("is-active", p.dataset.page === page));
  const titles = { overview:"Overview", dpi:"DPI stages", lighting:"LED lighting", performance:"Performance", buttons:"Buttons", macros:"Macros", system:"Windows & HID" };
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
    if (state.page === "system") renderSystemPage();
  } else if (msg.type === "toast") {
    showToast(msg.message, msg.ok);
  } else if (msg.type === "live_input") {
    const prof = activeProfile();
    if (prof) {
      prof.dpi.active_stage = msg.active_stage;
      if (msg.polling_hz) prof.polling_hz = msg.polling_hz;
      renderAll();
    }
  } else if (msg.type === "win_mouse") {
    state.win = msg.win_mouse;
    renderSystemPage();
  } else if (msg.type === "imported_profiles") {
    state.app = msg.state;
    state.dirty += 1;
    renderAll();
  }
};

document.addEventListener("DOMContentLoaded", () => {
  // Mount sculpted mouse SVGs
  document.getElementById("overview-mouse-mount").innerHTML = createMouseSvg("ov");
  document.getElementById("light-mouse-mount").innerHTML = createMouseSvg("lt");
  document.getElementById("btn-mouse-mount").innerHTML = createMouseSvg("bt");

  document.querySelectorAll("#overview-mouse-mount .svg-btn-zone").forEach((g) => {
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
  document.querySelectorAll("#btn-mouse-mount .svg-btn-zone").forEach((g) => {
    g.onclick = () => { state.selectedBtn = parseInt(g.dataset.btn, 10); renderButtonsPage(); };
  });

  // Inline DPI stepper on hero stage
  const stepDpi = (dir) => {
    const p = activeProfile();
    if (!p) return;
    const st = p.dpi.stages[p.dpi.active_stage];
    const curIdx = Math.max(0, PMW3325_LADDER.indexOf(st.dpi));
    const nextIdx = Math.max(0, Math.min(PMW3325_LADDER.length - 1, curIdx + dir));
    if (nextIdx === curIdx) return;
    st.dpi = PMW3325_LADDER[nextIdx];
    markDirty({ type: "apply_dpi", profile: p });
    renderAll();
  };
  document.getElementById("ov-dpi-minus").onclick = () => stepDpi(-1);
  document.getElementById("ov-dpi-plus").onclick = () => stepDpi(1);

  // Command Palette (Ctrl+K) & Keyboard shortcuts
  const cmdBackdrop = document.getElementById("cmd-backdrop");
  const cmdInput = document.getElementById("cmd-input");
  const cmdList = document.getElementById("cmd-list");
  let cmdSel = 0;
  let cmdMatches = [];

  const buildCommands = () => {
    const p = activeProfile();
    const list = [
      { label: "Apply all changes to mouse", group: "Action", run: applyAll },
      { label: "Refresh mouse status (0x20)", group: "Action", run: () => send("query_status") },
      { label: "Wake / ping mouse (0x0F)", group: "Action", run: () => send("ping") },
      { label: "Rescan HID devices", group: "Action", run: () => send("rescan") },
      { label: "Import official Sentinel .psf profiles", group: "Action", run: () => send("import_official_profiles") },
      { label: "Toggle compact sidebar", group: "View", run: () => document.getElementById("shell").classList.toggle("is-collapsed") },
      ...[["overview","Overview"],["dpi","DPI stages"],["lighting","LED lighting"],["performance","Performance"],["buttons","Buttons"],["macros","Macros"],["system","Windows & HID"]].map(([id, name]) => ({
        label: `Go to ${name}`, group: "Page", run: () => setPage(id),
      })),
    ];
    if (p) {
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
        run: () => { state.app.active_profile = i; markDirty(); renderAll(); },
      }));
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
      ? cmdMatches.slice(0, 14).map((c, i) => `<button class="cmd-item ${i === cmdSel ? "is-selected" : ""}" data-ci="${i}"><span>${c.label}</span><small>${c.group}</small></button>`).join("")
      : `<div class="setting-desc" style="padding:14px">No matching commands</div>`;
    cmdList.querySelectorAll(".cmd-item").forEach((el) => {
      el.onclick = () => { const c = cmdMatches[parseInt(el.dataset.ci, 10)]; closeCmd(); c?.run(); };
    });
  };
  const openCmd = () => { cmdBackdrop.classList.remove("hidden"); cmdInput.value = ""; cmdSel = 0; renderCmdList(); cmdInput.focus(); };
  const closeCmd = () => cmdBackdrop.classList.add("hidden");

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
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "k") { e.preventDefault(); openCmd(); return; }
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "s") { e.preventDefault(); applyAll(); return; }
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "b") { e.preventDefault(); document.getElementById("shell").classList.toggle("is-collapsed"); return; }
    if (e.key === "Escape" && !cmdBackdrop.classList.contains("hidden")) { closeCmd(); return; }
    const tag = (e.target.tagName || "").toLowerCase();
    if (!e.ctrlKey && !e.metaKey && !e.altKey && tag !== "input" && tag !== "select" && cmdBackdrop.classList.contains("hidden")) {
      const pages = ["overview","dpi","lighting","performance","buttons","macros","system"];
      const num = parseInt(e.key, 10);
      if (num >= 1 && num <= 7) setPage(pages[num - 1]);
    }
  });

  // Nav
  document.querySelectorAll(".nav-item").forEach((n) => n.onclick = () => setPage(n.dataset.page));
  document.querySelectorAll("[data-goto]").forEach((b) => b.onclick = () => setPage(b.dataset.goto));
  document.getElementById("sidebar-toggle").onclick = () => document.getElementById("shell").classList.toggle("is-collapsed");

  // Topbar & pending bar
  document.getElementById("profile-select").onchange = (e) => {
    state.app.active_profile = parseInt(e.target.value, 10);
    markDirty(); renderAll();
  };
  document.getElementById("auto-apply-toggle").onclick = () => {
    state.app.auto_apply = !state.app.auto_apply;
    send("save_state", { state: state.app });
    renderAll();
  };
  const applyAll = () => { send("apply_profile", { profile: activeProfile() }); state.dirty = 0; state.lastSavedSnapshot = JSON.stringify(state.app); updatePendingBar(); };
  document.getElementById("btn-apply-all").onclick = applyAll;
  document.getElementById("btn-pending-apply").onclick = applyAll;
  document.getElementById("btn-pending-discard").onclick = () => {
    if (state.lastSavedSnapshot) state.app = JSON.parse(state.lastSavedSnapshot);
    state.dirty = 0; renderAll();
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
  document.getElementById("btn-apply-lighting").onclick = () => { send("apply_lighting", { profile: activeProfile() }); state.dirty = 0; updatePendingBar(); };

  // Quick presets
  document.querySelectorAll("[data-preset]").forEach((b) => {
    b.onclick = () => {
      const p = activeProfile();
      const k = b.dataset.preset;
      if (k === "power") { p.polling_hz=125; p.debounce_ms=12; p.sleep_minutes=3; p.lights_off_on_move=true; p.lighting.mode="Off"; }
      if (k === "office") { p.polling_hz=250; p.debounce_ms=8; p.sleep_minutes=5; p.lights_off_on_move=true; p.lighting.mode="Steady"; p.lighting.brightness=1; }
      if (k === "gaming") { p.polling_hz=1000; p.lift_off_mm=1; p.debounce_ms=2; p.sleep_minutes=8; p.lights_off_on_move=false; p.lighting.mode="ColorfulStreaming"; p.lighting.brightness=2; }
      if (k === "esports") { p.polling_hz=1000; p.lift_off_mm=1; p.debounce_ms=0; p.sleep_minutes=10; p.lights_off_on_move=true; p.motion_wakeup=true; p.lighting.mode="Off"; }
      markDirty(); renderAll(); showToast(`Loaded "${b.querySelector(".preset-name").textContent}" preset`);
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
  document.getElementById("btn-rename-profile").onclick = () => {
    const v = document.getElementById("profile-rename-input").value.trim();
    if (!v) return;
    activeProfile().name = v; send("save_state", { state: state.app }); renderAll(); showToast(`Renamed profile to "${v}"`);
  };
  document.getElementById("btn-import-psf").onclick = () => send("import_official_profiles");
  document.getElementById("btn-reset-profile").onclick = () => {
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

  // Polling analyzer
  const pad = document.getElementById("tester-pad");
  pad.addEventListener("pointermove", () => {
    const now = performance.now();
    const t = state.tester;
    t.events += 1;
    if (t.lastT > 0) {
      const dt = (now - t.lastT) / 1000;
      if (dt > 0.00025 && dt < 0.25) {
        const hz = Math.min(2000, 1 / dt);
        t.cur = hz;
        if (hz > t.peak) t.peak = hz;
        t.samples.push(hz);
        if (t.samples.length > 120) t.samples.shift();
        t.avg = t.samples.reduce((a, b) => a + b, 0) / t.samples.length;
        document.getElementById("test-cur").textContent = `${Math.round(t.cur)} Hz`;
        document.getElementById("test-avg").textContent = `${Math.round(t.avg)} Hz`;
        document.getElementById("test-peak").textContent = `${Math.round(t.peak)} Hz`;
        document.getElementById("test-events").textContent = String(t.events);
        drawPollingCanvas();
      }
    }
    t.lastT = now;
  });
  document.getElementById("btn-reset-tester").onclick = () => {
    state.tester = { samples: [], lastT: 0, peak: 0, events: 0, cur: 0, avg: 0 };
    ["test-cur","test-avg","test-peak"].forEach((id) => document.getElementById(id).textContent = "0 Hz");
    document.getElementById("test-events").textContent = "0";
    drawPollingCanvas();
  };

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
  document.getElementById("btn-dbl-test").onclick = (e) => {
    const now = performance.now();
    if (state.dblLast > 0 && now - state.dblLast <= 1400) {
      const ms = Math.round(now - state.dblLast);
      const ok = ms <= state.win.double_click_ms;
      e.target.textContent = ok ? `Detected · ${ms} ms` : `Too slow · ${ms} ms`;
      state.dblLast = 0;
    } else {
      state.dblLast = now;
      e.target.textContent = "Click again…";
    }
  };

  applyTheme(state.uiTheme);
  initAsciiField();
  requestAnimationFrame(animateLeds);
  send("ready");
});
