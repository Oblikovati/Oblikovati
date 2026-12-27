// SPDX-License-Identifier: GPL-2.0-only
// Run: node --test "web/*.test.js"

import assert from "node:assert/strict";
import test from "node:test";
import { DocumentStore } from "./document-store.js";

/** A small storage with a limit; `close()` does what Safari does to a page in the background. */
function fakeStorage(limit = Infinity) {
  const rows = new Map();
  const order = [];
  let generation = 0;
  const used = (rows) => [...rows.values()].reduce((sum, bytes) => sum + bytes.length, 0);
  const database = (own) => ({
    createObjectStore() {},
    transaction() {
      if (own !== generation) throw new DOMException("closed", "InvalidStateError");
      const tx = { error: null };
      const next = new Map(rows);
      const names = [];
      tx.objectStore = () => ({
        put: ({ path, bytes }) => (next.set(path, bytes), names.push(`put ${path}`)),
        delete: (path) => (next.delete(path), names.push(`delete ${path}`)),
        openCursor() {
          const request = {};
          const list = [...rows].map(([path, bytes]) => ({ path, bytes }));
          const step = () => {
            const value = list.shift();
            request.result = value && { value, continue: () => queueMicrotask(step) };
            request.onsuccess();
          };
          queueMicrotask(step);
          return request;
        },
      });
      setTimeout(() => {
        if (used(next) > limit) {
          tx.error = new DOMException("no space", "QuotaExceededError");
          tx.onabort();
          return;
        }
        rows.clear();
        for (const [path, bytes] of next) rows.set(path, bytes);
        order.push(...names);
        tx.oncomplete();
      });
      return tx;
    },
  });
  const open = () => {
    const request = { result: database(generation) };
    queueMicrotask(() => request.onsuccess());
    return request;
  };
  return { rows, order, factory: { open }, close: () => (generation += 1) };
}

async function opened(storage, options = {}) {
  const states = [];
  const store = new DocumentStore((state, cause) => states.push([state, cause]), {
    factory: storage.factory,
    locks: null,
    ...options,
  });
  const restored = [];
  await store.restore((path, bytes) => restored.push([path, bytes.length]));
  return { store, states, restored, last: () => states.at(-1)[0] };
}

const file = (size) => new Uint8Array(size);

test("a saved file comes back", async () => {
  const storage = fakeStorage();
  const first = await opened(storage);
  first.store.save("/web/a.opd", file(3));
  await first.store.write();
  assert.equal(first.last(), "saved");
  const second = await opened(storage);
  assert.deepEqual(second.restored, [["/web/a.opd", 3]]);
});

test("a change during a write is written after it", async () => {
  const storage = fakeStorage();
  const { store, last } = await opened(storage);
  store.save("/web/a.opd", file(3));
  const writing = store.write();
  store.save("/web/a.opd", file(5));
  await Promise.all([writing, store.write()]);
  assert.equal(storage.rows.get("/web/a.opd").length, 5);
  assert.equal(last(), "saved");
});

test("a file without space does not stop the others, and a removal makes space", async () => {
  const storage = fakeStorage(10);
  const { store, last } = await opened(storage);
  store.save("/web/old.opd", file(6));
  await store.write();
  store.save("/web/big.opd", file(9));
  store.save("/web/small.opd", file(1));
  await store.write();
  assert.equal(last(), "failed");
  assert.deepEqual([...storage.rows.keys()], ["/web/old.opd", "/web/small.opd"]);
  assert.equal(store.hasNew, false, "expected no second try without a change");
  store.save("/web/old.opd", null);
  await store.write();
  assert.equal(last(), "saved");
  assert.deepEqual([...storage.rows.keys()], ["/web/small.opd", "/web/big.opd"]);
});

test("a move writes the new place before it removes the old one", async () => {
  const storage = fakeStorage();
  const { store } = await opened(storage);
  store.save("/web/a.opd", null);
  store.save("/web/b.opd", file(1));
  await store.write();
  assert.deepEqual(storage.order, ["put /web/b.opd", "delete /web/a.opd"]);
});

test("a storage that the browser closed opens again", async () => {
  const storage = fakeStorage();
  const { store, last } = await opened(storage);
  storage.close();
  store.save("/web/a.opd", file(3));
  await store.write();
  assert.equal(last(), "saved");
  assert.equal(storage.rows.size, 1);
});

test("without the lock each change reports that it is not kept", async () => {
  const locks = {
    request: (_name, { signal }) =>
      new Promise((_resolve, reject) =>
        signal.addEventListener("abort", () => reject(signal.reason)),
      ),
  };
  const storage = fakeStorage();
  const waiting = opened(storage, { locks, waitMs: 5 });
  await new Promise((resolve) => setTimeout(resolve, 40)); // The timer of a signal does not keep node alive.
  const { store, states } = await waiting;
  store.save("/web/a.opd", file(3));
  await store.write();
  assert.deepEqual(states.map(([state]) => state), ["off", "lost"]);
  assert.match(states[1][1], /another tab/);
  assert.equal(storage.rows.size, 0);
});
