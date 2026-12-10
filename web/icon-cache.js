// SPDX-License-Identifier: GPL-2.0-only
// Persistent IndexedDB store for composed Oblikovati icon banks (`OBKWBK01`),
// keyed by deterministic catalog + theme + scale hashes verified in Rust.

const DB_NAME = "oblikovati-cache-v1";
const STORE_NAME = "icon-banks";
const MAX_ENTRIES = 4;

function upgradeCacheDb(req) {
  const db = req.result;
  if (!db.objectStoreNames.contains(STORE_NAME)) {
    db.createObjectStore(STORE_NAME, { keyPath: "key" });
  }
}

function openCacheDb() {
  if (typeof indexedDB === "undefined") return Promise.resolve(null);
  return new Promise((resolve) => {
    try {
      const req = indexedDB.open(DB_NAME, 1);
      req.onupgradeneeded = () => upgradeCacheDb(req);
      req.onsuccess = () => resolve(req.result);
      req.onerror = () => resolve(null);
    } catch {
      resolve(null);
    }
  });
}

function parseBankRows(result) {
  const rows = Array.isArray(result) ? result : [];
  rows.sort((a, b) => (b.updatedAt || 0) - (a.updatedAt || 0));
  return rows.map((row) => new Uint8Array(row.bytes)).filter((b) => b.byteLength > 0);
}

function readAllIconBanks(db) {
  return new Promise((resolve) => {
    try {
      const tx = db.transaction(STORE_NAME, "readonly");
      const req = tx.objectStore(STORE_NAME).getAll();
      req.onsuccess = () => resolve(parseBankRows(req.result));
      req.onerror = () => resolve([]);
    } catch {
      resolve([]);
    }
  });
}

export async function loadCachedIconBanks() {
  const db = await openCacheDb();
  if (!db) return [];
  try {
    return await readAllIconBanks(db);
  } finally {
    db.close();
  }
}

function trimStaleEntries(store, result) {
  const rows = Array.isArray(result) ? result : [];
  rows.sort((a, b) => (b.updatedAt || 0) - (a.updatedAt || 0));
  for (const stale of rows.slice(MAX_ENTRIES)) {
    store.delete(stale.key);
  }
}

function putAndTrimIconBank(db, key, buffer) {
  return new Promise((resolve) => {
    const tx = db.transaction(STORE_NAME, "readwrite");
    const store = tx.objectStore(STORE_NAME);
    store.put({ key, updatedAt: Date.now(), bytes: buffer });
    const allReq = store.getAll();
    allReq.onsuccess = () => trimStaleEntries(store, allReq.result);
    tx.oncomplete = () => resolve();
    tx.onerror = () => resolve();
  });
}

export async function saveCachedIconBank(key, bytes) {
  if (!key || !bytes || bytes.byteLength === 0) return;
  const db = await openCacheDb();
  if (!db) return;
  try {
    await putAndTrimIconBank(db, key, bytes.slice().buffer);
  } finally {
    db.close();
  }
}
