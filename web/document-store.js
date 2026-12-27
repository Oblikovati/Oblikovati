// SPDX-License-Identifier: GPL-2.0-only
// Keeps the documents of the page in IndexedDB. The UI writes its files to memory, thus a file is
// safe only after the transaction with it completes; `onState` tells the page which case it is.

const DB_NAME = "oblikovati-documents-v1";
const STORE_NAME = "files";
const LOCK_NAME = "oblikovati-documents";

function openDb(factory) {
  return new Promise((resolve, reject) => {
    const request = factory.open(DB_NAME, 1);
    request.onupgradeneeded = () => request.result.createObjectStore(STORE_NAME, { keyPath: "path" });
    request.onsuccess = () => resolve(request.result);
    request.onerror = () => reject(request.error);
    request.onblocked = () => reject(new Error("another page blocks the document storage"));
  });
}

/**
 * Only one page may write: two pages with their own copies would replace each other's work. A page
 * that loads again waits a moment, because its old worker can still hold the lock.
 */
function takeLock(locks, waitMs) {
  if (!locks) return Promise.resolve(true);
  return new Promise((resolve, reject) => {
    const keep = () => {
      resolve(true);
      return new Promise(() => {});
    };
    locks
      .request(LOCK_NAME, { signal: AbortSignal.timeout(waitMs) }, keep)
      .catch((error) => (error.name === "TimeoutError" ? resolve(false) : reject(error)));
  });
}

/** Give each stored file to `use`, one at a time, because all of them may not fit twice. */
function readAll(db, use) {
  return new Promise((resolve, reject) => {
    const tx = db.transaction(STORE_NAME, "readonly");
    const request = tx.objectStore(STORE_NAME).openCursor();
    request.onsuccess = () => {
      const cursor = request.result;
      if (!cursor) return;
      use(cursor.value.path, new Uint8Array(cursor.value.bytes));
      cursor.continue();
    };
    tx.oncomplete = () => resolve();
    tx.onabort = () => reject(tx.error ?? new Error("the read stopped"));
  });
}

/** One file in its own transaction, thus a file without space does not stop the others. */
function writeOne(db, path, bytes) {
  return new Promise((resolve, reject) => {
    const tx = db.transaction(STORE_NAME, "readwrite", { durability: "strict" });
    const store = tx.objectStore(STORE_NAME);
    if (bytes) store.put({ path, bytes });
    else store.delete(path);
    tx.oncomplete = () => resolve();
    tx.onabort = () => reject(tx.error ?? new Error("the write stopped"));
  });
}

/** Example: `const store = new DocumentStore((state, cause) => show(state, cause));` */
export class DocumentStore {
  constructor(
    onState,
    { factory = globalThis.indexedDB, locks = globalThis.navigator?.locks, waitMs = 5000 } = {},
  ) {
    this.onState = onState;
    this.factory = factory;
    this.locks = locks;
    this.waitMs = waitMs;
    this.db = null;
    this.offCause = "the stored files are not read yet";
    this.waiting = new Map();
    this.hasNew = false; // A failed write waits for a new change or for the user.
    this.writing = null;
  }

  /** Read the stored files. After a failure nothing is written, thus nothing old gets lost. */
  async restore(use) {
    try {
      if (!this.factory) throw new Error("this browser has no document storage");
      if (!(await takeLock(this.locks, this.waitMs))) {
        throw new Error("Oblikovati is open in another tab. Close that tab, then load this page again");
      }
      const db = await openDb(this.factory);
      await readAll(db, use);
      this.db = db;
      this.onState("saved");
    } catch (error) {
      this.offCause = String(error?.message ?? error);
      this.onState("off", this.offCause);
    }
  }

  /** Queue the contents of a file, or `null` for a removed one; the newest contents win. */
  save(path, bytes) {
    this.waiting.set(path, bytes);
    this.hasNew = true;
  }

  /** Write what waits, also after a failure, for example when the user made space. */
  write() {
    this.hasNew = false;
    if (this.waiting.size === 0) return this.writing ?? Promise.resolve();
    if (!this.db) {
      this.waiting.clear();
      this.onState("lost", this.offCause);
      return Promise.resolve();
    }
    this.writing ??= this.writeWaiting().finally(() => (this.writing = null));
    return this.writing;
  }

  async writeWaiting() {
    this.onState("saving");
    let failed = new Map();
    let cause = null;
    while (this.waiting.size > 0) {
      const batch = [...this.waiting].sort(([, a], [, b]) => (a === null) - (b === null));
      this.waiting = new Map();
      let removed = false;
      for (const [path, bytes] of batch) {
        try {
          await this.writeAgainIfClosed(path, bytes);
          failed.delete(path);
          removed ||= bytes === null;
        } catch (error) {
          cause = error;
          failed.set(path, bytes);
        }
      }
      // A removal makes space, thus what failed before gets another try.
      if (removed && failed.size > 0) {
        this.waiting = new Map([...failed, ...this.waiting]);
        failed = new Map();
      }
    }
    this.waiting = failed;
    if (failed.size === 0) this.onState("saved");
    else this.onState("failed", String(cause?.message ?? cause));
  }

  /** Safari can close the storage of a page in the background; the next write opens it again. */
  async writeAgainIfClosed(path, bytes) {
    try {
      await writeOne(this.db, path, bytes);
    } catch (error) {
      if (error?.name === "QuotaExceededError") throw error;
      this.db = await openDb(this.factory);
      await writeOne(this.db, path, bytes);
    }
  }
}
