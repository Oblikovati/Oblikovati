// SPDX-License-Identifier: GPL-2.0-only
// Orchestrator Worker: owns the Martensite WASM thread pool, WebGPU OffscreenCanvas,
// the full Oblikovati desktop UI (oblikovati-gui + oblikovati-head), and js-wasm add-ins.

import { WebAddInHost } from "./addin-host.js";
import { DocumentStore } from "./document-store.js";
import { loadCachedIconBanks, saveCachedIconBank } from "./icon-cache.js";

let runtime = null;
let documentStore = null;
let addInHost = null;
let timerId = null;
let rafScheduled = false;
let validationEnabled = false;
let pendingPointerMove = null;
let captureInFlight = false;
let deferredWakeMs = -1;
const deferredMessages = [];
let addInBusyCount = 0;
const slotWaiters = [];

function notifySlotWaiters() {
  while (slotWaiters.length > 0) {
    slotWaiters.shift()();
  }
}

function waitForCaptureSlot() {
  return new Promise((resolve) => slotWaiters.push(resolve));
}

async function withAddInBusy(task) {
  addInBusyCount += 1;
  try {
    return await task();
  } finally {
    addInBusyCount -= 1;
    if (addInBusyCount === 0) notifySlotWaiters();
  }
}

function noteDeferredWake(wakeAfterMs) {
  if (wakeAfterMs < 0) return;
  if (deferredWakeMs < 0 || wakeAfterMs < deferredWakeMs) {
    deferredWakeMs = wakeAfterMs;
  }
}

function flushPendingPointerMove() {
  if (!pendingPointerMove || !runtime) return;
  const msg = pendingPointerMove;
  pendingPointerMove = null;
  runtime.pointer_event(
    2,
    msg.cssX,
    msg.cssY,
    msg.button,
    msg.shift,
    msg.control,
    msg.alt,
    msg.meta,
  );
}

function readValidationErrors() {
  return validationEnabled ? JSON.parse(runtime.validation_errors_json()) : [];
}

function cancelScheduledTick() {
  if (timerId !== null) {
    clearTimeout(timerId);
    timerId = null;
  }
  rafScheduled = false;
  pendingPointerMove = null;
  deferredWakeMs = -1;
}

function runScheduledTick() {
  if (!runtime) return;
  if (captureInFlight) {
    noteDeferredWake(0);
    return;
  }
  try {
    flushPendingPointerMove();
    scheduleWake(runtime.tick());
    flushComposedIconBank();
  } catch (error) {
    self.postMessage({ type: "error", message: String(error) });
  } finally {
    // The drawing can fail after the document was saved.
    keepChangedFiles();
  }
}

function scheduleAnimationWake() {
  if (rafScheduled) return;
  rafScheduled = true;
  const onFrame = () => {
    rafScheduled = false;
    runScheduledTick();
  };
  if (typeof self.requestAnimationFrame === "function") {
    self.requestAnimationFrame(onFrame);
  } else {
    setTimeout(onFrame, 16);
  }
}

function scheduleTimerWake(wakeAfterMs) {
  if (timerId !== null) clearTimeout(timerId);
  timerId = setTimeout(() => {
    timerId = null;
    runScheduledTick();
  }, wakeAfterMs);
}

function scheduleWake(wakeAfterMs) {
  if (!runtime || wakeAfterMs < 0) return;
  if (captureInFlight) {
    noteDeferredWake(wakeAfterMs);
    return;
  }
  if (wakeAfterMs <= 16) {
    scheduleAnimationWake();
    return;
  }
  scheduleTimerWake(wakeAfterMs);
}

// A frame drawn right after the OffscreenCanvas changes size, outside an animation frame,
// can fail to reach the screen; the browser then stretches the last shown frame to the new
// size. Apply only the newest size once per animation frame and draw in that same callback.
let pendingResize = null;

function scheduleResizeCallback() {
  if (typeof self.requestAnimationFrame === "function") {
    self.requestAnimationFrame(applyCanvasResize);
  } else {
    setTimeout(applyCanvasResize, 16);
  }
}

function applyCanvasResize() {
  if (!pendingResize) return;
  if (captureInFlight) {
    scheduleResizeCallback();
    return;
  }
  const { msg, replies } = pendingResize;
  pendingResize = null;
  let outcome;
  try {
    if (!runtime) throw new Error("resize: expected a running Oblikovati runtime");
    const res = JSON.parse(runtime.resize(msg.cssWidth, msg.cssHeight, msg.dpr));
    scheduleWake(res.wakeAfterMs);
    outcome = { ok: true, extent: [res.width, res.height] };
  } catch (error) {
    outcome = { ok: false, error: String(error) };
  }
  // Superseded requests are answered with the size that was actually applied.
  replies.forEach((reply) => reply(outcome));
  if (!outcome.ok && replies.length === 0) {
    self.postMessage({ type: "error", message: outcome.error });
  }
}

function queueCanvasResize(msg, reply) {
  const first = pendingResize === null;
  const replies = first ? [] : pendingResize.replies;
  if (msg.id !== undefined) replies.push(reply);
  pendingResize = { msg, replies };
  if (first) scheduleResizeCallback();
}

async function runExclusiveCapture(reply) {
  while (captureInFlight || addInBusyCount > 0) {
    await waitForCaptureSlot();
  }
  captureInFlight = true;
  if (timerId !== null) {
    clearTimeout(timerId);
    timerId = null;
  }
  try {
    flushPendingPointerMove();
    const rgba = await runtime.capture_rgba_async();
    const status = JSON.parse(runtime.status_json());
    const validationErrors = readValidationErrors();
    const copy = rgba.slice().buffer;
    reply({ ok: true, rgba: copy, status, validationErrors }, [copy]);
  } finally {
    finishExclusiveCapture();
  }
}

function finishExclusiveCapture() {
  captureInFlight = false;
  notifySlotWaiters();
  const wake = deferredWakeMs;
  deferredWakeMs = -1;
  while (!captureInFlight && deferredMessages.length > 0) {
    const next = deferredMessages.shift();
    void handleWorkerMessage(next);
  }
  if (!captureInFlight && wake >= 0) {
    scheduleWake(wake);
  }
}

function flushComposedIconBank() {
  if (!runtime || typeof runtime.take_composed_icon_bank !== "function") return;
  const composed = runtime.take_composed_icon_bank();
  if (composed && composed.key && composed.bytes) {
    void saveCachedIconBank(composed.key, composed.bytes);
  }
}

/** The UI writes files to memory; put each change in permanent storage. */
function keepChangedFiles() {
  if (!runtime || !documentStore) return;
  try {
    runtime.keep_changes((path, bytes) => documentStore.save(path, bytes));
    tellPage("hasUnsaved", runtime.has_unsaved_documents());
    tellPage("isOverPanel", runtime.is_over_panel());
  } catch (error) {
    self.postMessage({ type: "fileState", state: "failed", cause: String(error) });
  }
  if (documentStore.hasNew) void documentStore.write();
}

const MAX_FLUSH_TICKS = 16;

/** The page goes away and gets no more frames: a queued Save must still reach the storage. */
function finishInput() {
  try {
    flushPendingPointerMove();
    for (let tick = 0; tick < MAX_FLUSH_TICKS && runtime.tick() >= 0; tick += 1);
  } finally {
    keepChangedFiles();
    scheduleWake(0);
  }
}

const told = { hasUnsaved: false, isOverPanel: false };

/** The page needs these answers at once, when it closes or when a finger moves. */
function tellPage(name, value) {
  if (told[name] === value) return;
  told[name] = value;
  self.postMessage({ type: name, value });
}

async function restoreDocuments() {
  const store = new DocumentStore((state, cause) =>
    self.postMessage({ type: "fileState", state, cause }),
  );
  await store.restore((path, bytes) => runtime.restore_file(path, bytes));
  documentStore = store;
}

async function initializeRuntime(msg, reply) {
  validationEnabled = Boolean(msg.validation);
  const glueUrl = new URL("./pkg/oblikovati_web.js", self.location.href).href;
  const [wasmMod, cachedBanks] = await Promise.all([import(glueUrl), loadCachedIconBanks()]);
  await wasmMod.default();
  if (typeof wasmMod.install_cached_icon_bank === "function") {
    for (const bankBytes of cachedBanks) {
      wasmMod.install_cached_icon_bank(bankBytes);
    }
  }
  runtime = await wasmMod.WebCadRuntime.create(
    msg.canvas,
    msg.dpr || 1,
    msg.maxWorkers || 0,
    glueUrl,
    validationEnabled,
  );
  flushComposedIconBank();
  await restoreDocuments();
  addInHost = new WebAddInHost({
    callApi: (method, reqBytes) => {
      const out = runtime.call_api(method, reqBytes);
      scheduleWake(0);
      return out;
    },
    checkCompatibility: (major, minor) => runtime.check_addin_compatibility(major, minor),
    onChannel: (addInId, channel, payload) => {
      self.postMessage({ type: "addinChannel", addInId, channel, payload });
    },
    onLog: (addInId, message) => {
      self.postMessage({ type: "addinLog", addInId, message });
    },
  });
  scheduleWake(runtime.tick());
  flushComposedIconBank();
  const status = JSON.parse(runtime.status_json());
  const apiVersion = JSON.parse(runtime.api_version_json());
  reply({ ok: true, status, apiVersion });
}

async function handleWorkerMessage(event) {
  if (captureInFlight) {
    deferredMessages.push(event);
    return;
  }
  const msg = event.data;
  const reply = (payload, transfer = []) => {
    self.postMessage({ id: msg.id, ...payload }, transfer);
  };

  try {
    if (msg.type === "init") {
      await initializeRuntime(msg, reply);
      return;
    }

    if (!runtime) {
      if (msg.id !== undefined) {
        reply({ ok: false, error: "WebCadRuntime is not initialized" });
      }
      return;
    }

    switch (msg.type) {
      case "pointer":
        if (msg.kind === 2) {
          pendingPointerMove = msg;
          scheduleWake(0);
        } else {
          flushPendingPointerMove();
          scheduleWake(
            runtime.pointer_event(
              msg.kind,
              msg.cssX,
              msg.cssY,
              msg.button,
              msg.shift,
              msg.control,
              msg.alt,
              msg.meta,
            ),
          );
        }
        break;
      case "wheel":
        flushPendingPointerMove();
        scheduleWake(runtime.wheel_event(msg.cssX, msg.cssY, msg.deltaY, msg.deltaMode));
        break;
      case "key":
        flushPendingPointerMove();
        scheduleWake(
          runtime.key_event(
            msg.code,
            msg.key,
            msg.pressed,
            msg.shift,
            msg.control,
            msg.alt,
            msg.meta,
          ),
        );
        break;
      case "focus":
        flushPendingPointerMove();
        scheduleWake(runtime.focus_event(Boolean(msg.focused)));
        break;
      case "resize":
        flushPendingPointerMove();
        queueCanvasResize(msg, reply);
        break;
      case "openDocument": {
        flushPendingPointerMove();
        const bytes = new Uint8Array(msg.bytes);
        try {
          scheduleWake(runtime.open_document_bytes(msg.name, bytes));
        } finally {
          keepChangedFiles();
        }
        const status = JSON.parse(runtime.status_json());
        reply({ ok: true, status });
        break;
      }
      case "addFile": {
        const path = runtime.add_file(msg.path, new Uint8Array(msg.bytes), Boolean(msg.replace));
        keepChangedFiles();
        await documentStore.write(); // The copies for the storage must not pile up.
        reply({ ok: true, path });
        break;
      }
      case "listFiles":
        reply({ ok: true, files: runtime.files() });
        break;
      case "retryFiles":
        await documentStore.write();
        reply({ ok: true });
        break;
      case "flush":
        finishInput();
        break;
      case "readFile": {
        const bytes = runtime.file(msg.path);
        if (!bytes) throw new Error(`file ${msg.path}: expected a stored file`);
        reply({ ok: true, bytes }, [bytes.buffer]);
        break;
      }
      case "openFile":
        flushPendingPointerMove();
        scheduleWake(runtime.open_file(msg.path));
        keepChangedFiles();
        reply({ ok: true });
        break;
      case "removeFile":
        runtime.remove_file(msg.path);
        keepChangedFiles();
        reply({ ok: true });
        break;
      case "capture":
        await runExclusiveCapture(reply);
        break;
      case "status": {
        const status = JSON.parse(runtime.status_json());
        const validationErrors = readValidationErrors();
        reply({ ok: true, status, validationErrors });
        break;
      }
      case "loadAddIn": {
        const probe = await withAddInBusy(() =>
          addInHost.load({
            url: msg.url,
            bundleUrl: msg.bundleUrl,
            wasmBytes: msg.wasmBytes,
          }),
        );
        reply({ ok: true, probe });
        break;
      }
      case "unloadAddIn": {
        const removed = await withAddInBusy(() => addInHost.unload(msg.addInId));
        reply({ ok: true, removed });
        break;
      }
      case "listAddIns":
        reply({ ok: true, addins: addInHost.list() });
        break;
      case "addinAutomation": {
        const req = msg.reqBytes ? new Uint8Array(msg.reqBytes) : new Uint8Array(0);
        const res = await withAddInBusy(() =>
          addInHost.callAutomation(msg.addInId, msg.method, req),
        );
        reply({ ok: true, data: res.data }, [res.data]);
        break;
      }
      case "addinChannel":
        await withAddInBusy(() => addInHost.sendChannel(msg.addInId, msg.channel, msg.payload));
        reply({ ok: true });
        break;
      case "close":
        cancelScheduledTick();
        if (addInHost) {
          await withAddInBusy(() => addInHost.closeAll());
          addInHost = null;
        }
        runtime.close();
        runtime = null;
        reply({ ok: true });
        break;
      default:
        if (msg.id !== undefined) {
          reply({ ok: false, error: `Unknown worker message type: ${msg.type}` });
        }
    }
  } catch (error) {
    if (msg.id !== undefined) {
      reply({ ok: false, error: String(error) });
    } else {
      self.postMessage({ type: "error", message: String(error) });
    }
  }
}

self.onmessage = (event) => {
  void handleWorkerMessage(event);
};
