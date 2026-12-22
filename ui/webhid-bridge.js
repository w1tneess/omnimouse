/* OmniMouse Native Win32 WebHID Bridge
 * Adapts Rust's Win32 HID IPC into standard W3C `HIDDevice` objects so
 * @openmouse/protocol's 65+ mouse brand drivers run 100% offline with zero
 * Chromium permission prompts and zero Node.js at runtime.
 */

(() => {
  const pending = new Map();
  let nextReqId = 1;
  const openDevices = new Map(); // path -> NativeHidDevice

  function callNative(op, payload = {}) {
    return new Promise((resolve, reject) => {
      const id = nextReqId++;
      pending.set(id, { resolve, reject });
      if (window.ipc && window.ipc.postMessage) {
        window.ipc.postMessage(JSON.stringify({ type: "ghid_call", id, op, ...payload }));
      } else {
        pending.delete(id);
        reject(new Error("Native HID IPC unavailable"));
      }
    });
  }

  window.__nativeHidResolve = (id, ok, result) => {
    const entry = pending.get(id);
    if (!entry) return;
    pending.delete(id);
    if (ok) entry.resolve(result);
    else entry.reject(new Error(typeof result === "string" ? result : "HID operation failed"));
  };

  window.__nativeHidInput = (events) => {
    if (!Array.isArray(events)) return;
    for (const ev of events) {
      const dev = openDevices.get(ev.path);
      if (dev) dev._emitInput(ev.reportId, ev.data);
    }
  };

  function toByteArray(source) {
    if (!source) return [];
    if (source instanceof Uint8Array) return Array.from(source);
    if (ArrayBuffer.isView(source)) {
      return Array.from(new Uint8Array(source.buffer, source.byteOffset, source.byteLength));
    }
    if (source instanceof ArrayBuffer) return Array.from(new Uint8Array(source));
    if (Array.isArray(source)) return source;
    return [];
  }

  function makeReports(list) {
    return (list || []).map((r) => ({
      reportId: r.reportId,
      items: [{ reportSize: 8, reportCount: r.byteLen || 0 }],
    }));
  }

  class NativeHidDevice {
    constructor(info) {
      this._path = info.path;
      this._info = info;
      this.vendorId = info.vendorId;
      this.productId = info.productId;
      this.productName = info.productName || info.manufacturer || `HID ${info.vendorId.toString(16).toUpperCase().padStart(4, "0")}:${info.productId.toString(16).toUpperCase().padStart(4, "0")}`;
      this.opened = false;
      this._listeners = new Map();
      this.collections = [{
        usagePage: info.usagePage,
        usage: info.usage,
        inputReports: makeReports(info.inputReports),
        outputReports: makeReports(info.outputReports),
        featureReports: makeReports(info.featureReports),
        children: [],
      }];
    }

    async open() {
      if (this.opened) return;
      if (this._openPromise) return this._openPromise;
      this._openPromise = (async () => {
        try {
          await callNative("open", { path: this._path });
          this.opened = true;
          openDevices.set(this._path, this);
        } finally {
          this._openPromise = null;
        }
      })();
      return this._openPromise;
    }

    async close() {
      if (this._openPromise) {
        try { await this._openPromise; } catch {}
      }
      if (!this.opened) return;
      this.opened = false;
      openDevices.delete(this._path);
      try { await callNative("close", { path: this._path }); } catch {}
    }

    async sendFeatureReport(reportId, data) {
      if (!this.opened) await this.open();
      await callNative("send_feature", { path: this._path, reportId, data: toByteArray(data) });
    }

    async receiveFeatureReport(reportId) {
      if (!this.opened) await this.open();
      const bytes = await callNative("receive_feature", { path: this._path, reportId });
      const u8 = new Uint8Array(bytes || []);
      return new DataView(u8.buffer, u8.byteOffset, u8.byteLength);
    }

    async sendReport(reportId, data) {
      if (!this.opened) await this.open();
      await callNative("send_report", { path: this._path, reportId, data: toByteArray(data) });
    }

    addEventListener(type, listener) {
      if (!this._listeners.has(type)) this._listeners.set(type, new Set());
      this._listeners.get(type).add(listener);
    }

    removeEventListener(type, listener) {
      this._listeners.get(type)?.delete(listener);
    }

    _emitInput(reportId, bytes) {
      const set = this._listeners.get("inputreport");
      if (!set || !set.size) return;
      const u8 = new Uint8Array(bytes || []);
      const dv = new DataView(u8.buffer, u8.byteOffset, u8.byteLength);
      const evt = { type: "inputreport", device: this, reportId, data: dv };
      for (const fn of set) {
        try { fn(evt); } catch (e) { console.warn("inputreport listener error:", e); }
      }
    }
  }

  function physicalInterfaceKey(dev) {
    const raw = (dev._path || "").toLowerCase();
    const parts = raw.split("#");
    if (parts.length >= 3) {
      const idSeg = parts[1].replace(/&col[0-9a-f]+$/i, "");
      const instSeg = parts[2].replace(/&[0-9a-f]{4}$/i, "");
      return `${idSeg}#${instSeg}`;
    }
    return raw || `${dev.vendorId.toString(16)}:${dev.productId.toString(16)}`;
  }

  const NON_MOUSE_NAME_RE = /\b(keyboard|keypad|numpad|tablet|stylus|headset|microphone|audio|gamepad|controller|joystick|touchpad|trackpad)\b/i;

  function isKeyboardPrimaryDevice(vp, allDevices) {
    const group = allDevices.filter((d) => `${d.vendorId.toString(16)}:${d.productId.toString(16)}` === vp);
    let hasMi00Keyboard = false;
    let hasMi00Mouse = false;
    let hasAnyKeyboard = false;
    for (const d of group) {
      const p = (d._path || "").toLowerCase();
      const up = d._info?.usagePage;
      const u = d._info?.usage;
      const isKbd = up === 0x0001 && u === 0x0006;
      const isMouse = up === 0x0001 && u === 0x0002;
      const isMi00 = p.includes("&mi_00&") || p.includes("&mi_00#");
      if (isKbd) {
        hasAnyKeyboard = true;
        if (isMi00) hasMi00Keyboard = true;
      }
      if (isMouse && isMi00) {
        hasMi00Mouse = true;
      }
    }
    return hasMi00Keyboard || (hasAnyKeyboard && !hasMi00Mouse);
  }

  /**
   * Discovers every connected mouse / OpenMouse-compatible HID interface and
   * returns a deduplicated catalog sorted with Sentinel M019 first, then
   * matched OpenMouse drivers, then generic fallback mice.
   * Excludes keyboards and other composite devices whose primary interface is
   * a keyboard even when they expose a secondary mouse collection for macros.
   */
  async function discoverMice() {
    const rawList = await callNative("list");
    const om = window.OpenMouseProtocol;
    const devices = (rawList || []).map((info) => new NativeHidDevice(info));

    const catalog = [];
    const seenGroups = new Map(); // physicalInterfaceKey -> best entry

    // 1. Keep verified Cosmic Byte Sentinel (248A:5B2E/5B2F) bound to native Rust backend
    const hasSentinel = devices.some((d) => d.vendorId === 0x248a && (d.productId === 0x5b2e || d.productId === 0x5b2f));
    if (hasSentinel) {
      const wired = devices.some((d) => d.vendorId === 0x248a && d.productId === 0x5b2e);
      catalog.push({
        id: "native:sentinel-m019",
        kind: "sentinel",
        brand: "Cosmic Byte",
        name: "Cosmic Byte Sentinel",
        vendorId: 0x248a,
        productId: wired ? 0x5b2e : 0x5b2f,
        badge: "Verified",
        subtitle: wired ? "Wired USB · M019" : "2.4 GHz · M019",
        device: null,
        score: 999,
      });
    }

    // 2. Match all other HID interfaces against @openmouse/protocol (65+ brands)
    //    Group by physical device interface (not VID/PID alone) so two identical
    //    connected mice remain separately selectable.
    for (const dev of devices) {
      if (dev.vendorId === 0x248a && (dev.productId === 0x5b2e || dev.productId === 0x5b2f)) continue;
      if (!om || typeof om.createSupportedClient !== "function") continue;
      let score = 0;
      try {
        score = om.clientSupportScore(dev) || 0;
      } catch {
        score = 0;
      }
      if (score <= 0) continue;

      const key = physicalInterfaceKey(dev);
      const vidPid = `${dev.vendorId.toString(16).toUpperCase().padStart(4, "0")}:${dev.productId.toString(16).toUpperCase().padStart(4, "0")}`;
      const prev = seenGroups.get(key);
      if (!prev || score > prev.score) {
        let brand = "OpenMouse";
        try {
          const probe = om.createSupportedClient(dev);
          if (probe) brand = om.deviceBrand(probe) || brand;
        } catch {}
        seenGroups.set(key, {
          id: `om:${key}`,
          kind: "openmouse",
          brand,
          name: dev.productName,
          vendorId: dev.vendorId,
          productId: dev.productId,
          badge: brand,
          subtitle: `${vidPid} · OpenMouse`,
          device: dev,
          score,
        });
      }
    }

    const matched = Array.from(seenGroups.values()).sort((a, b) => b.score - a.score || a.id.localeCompare(b.id));
    const matchedCountByVidPid = new Map();
    const matchedSeqByVidPid = new Map();
    for (const m of matched) {
      const vp = `${m.vendorId.toString(16)}:${m.productId.toString(16)}`;
      matchedCountByVidPid.set(vp, (matchedCountByVidPid.get(vp) || 0) + 1);
    }
    for (const m of matched) {
      const vp = `${m.vendorId.toString(16)}:${m.productId.toString(16)}`;
      if ((matchedCountByVidPid.get(vp) || 0) > 1) {
        const idx = (matchedSeqByVidPid.get(vp) || 0) + 1;
        matchedSeqByVidPid.set(vp, idx);
        m.name = `${m.name} (#${idx})`;
      }
    }

    // 3. Add any genuine generic mouse (UsagePage 0x01 / Usage 0x02) not yet
    //    covered by a matched OpenMouse entry — strictly skipping keyboards
    //    and non-mouse composite peripherals that expose auxiliary mouse collections.
    const genericSeen = new Set();
    const genericSeqByVidPid = new Map();
    for (const dev of devices) {
      if (dev.vendorId === 0x248a && (dev.productId === 0x5b2e || dev.productId === 0x5b2f)) continue;
      const info = dev._info;
      if (info.usagePage !== 0x0001 || info.usage !== 0x0002) continue;
      const vp = `${dev.vendorId.toString(16)}:${dev.productId.toString(16)}`;
      if (isKeyboardPrimaryDevice(vp, devices)) continue;
      if (NON_MOUSE_NAME_RE.test(dev.productName || "")) continue;
      const gKey = physicalInterfaceKey(dev);
      if (genericSeen.has(gKey)) continue;
      genericSeen.add(gKey);
      const seenGenericIdx = (genericSeqByVidPid.get(vp) || 0) + 1;
      genericSeqByVidPid.set(vp, seenGenericIdx);
      if (seenGenericIdx <= (matchedCountByVidPid.get(vp) || 0)) continue;

      const vidPid = `${dev.vendorId.toString(16).toUpperCase().padStart(4, "0")}:${dev.productId.toString(16).toUpperCase().padStart(4, "0")}`;
      catalog.push({
        id: `generic:${gKey}`,
        kind: "generic",
        brand: info.manufacturer || "Generic HID",
        name: seenGenericIdx > 1 ? `${dev.productName} (#${seenGenericIdx})` : dev.productName,
        vendorId: dev.vendorId,
        productId: dev.productId,
        badge: "Universal",
        subtitle: `${vidPid} · OS`,
        device: dev,
        score: 0,
        interfaces: devices.filter((d) => physicalInterfaceKey(d) === gKey).map((d) => d._info),
      });
    }

    const sentinel = catalog.filter((c) => c.kind === "sentinel");
    const generic = catalog.filter((c) => c.kind === "generic");
    return [...sentinel, ...matched, ...generic];
  }

  window.__omniHid = {
    listRaw: () => callNative("list"),
    discoverMice,
    closeAll: () => callNative("close_all"),
    createClient(entry) {
      if (!entry?.device || !window.OpenMouseProtocol) return null;
      return window.OpenMouseProtocol.createSupportedClient(entry.device);
    },
  };
})();
