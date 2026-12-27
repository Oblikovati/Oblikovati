// SPDX-License-Identifier: GPL-2.0-only
// Connects the file list of the page to the UI worker, and guards the documents when the page closes.

import { FilePanel } from "./file-panel.js";

/**
 * The app has 1 GB of memory for all files, open documents and pictures. Too many files would stop
 * each later start, before the user can remove one.
 */
const MOST_BYTES = 256e6;

/** iPadOS can give a name as letters with separate accents, but the links of an assembly do not. */
function relativePath(file) {
  return (file.webkitRelativePath || file.name).normalize("NFC");
}

function isDocument(file) {
  return !file.name.startsWith(".") && file.name !== "Thumbs.db";
}

function requireSpace(known, files) {
  const sum = (list) => list.reduce((total, file) => total + file.size, 0);
  if (sum(known) + sum(files) <= MOST_BYTES) return;
  throw new Error("Too large: a browser can hold 256 MB of files. Delete some, or add fewer");
}

/**
 * Add the files; `mayReplace(count)` asks the user about the files that exist. A file with a fault
 * does not stop the others. Example: `const { added, faults } = await addFiles(rpc, files, ask);`.
 */
async function addFiles(rpc, picked, mayReplace) {
  const files = picked.filter(isDocument);
  const known = (await rpc({ type: "listFiles" })).files;
  requireSpace(known, files);
  const names = new Set(known.map((file) => file.path));
  const exists = (file) => names.has(`/web/${relativePath(file)}`);
  const count = files.filter(exists).length;
  const replace = count > 0 && mayReplace(count);
  const result = { added: [], faults: [] };
  for (const file of files.filter((file) => replace || !exists(file))) {
    try {
      const bytes = await file.arrayBuffer();
      const message = { type: "addFile", path: relativePath(file), bytes, replace };
      result.added.push((await rpc(message, [bytes])).path);
    } catch (error) {
      result.faults.push(`${file.name}: ${error?.message ?? error}`);
    }
  }
  return result;
}

function fileHost(rpc) {
  return {
    addFiles: (files, mayReplace) => addFiles(rpc, files, mayReplace),
    files: async () => (await rpc({ type: "listFiles" })).files,
    retry: () => rpc({ type: "retryFiles" }),
    read: async (path) => (await rpc({ type: "readFile", path })).bytes,
    open: (path) => rpc({ type: "openFile", path }),
    pathOf: (file) => `/web/${relativePath(file)}`,
    remove: (path) => rpc({ type: "removeFile", path }),
  };
}

/** Ask before the page closes while a document has changes or is not in the storage. */
function guardClose(state, post) {
  window.addEventListener("beforeunload", (event) => {
    if (state.hasUnsaved || ["saving", "failed", "lost"].includes(state.files)) event.preventDefault();
  });
  document.addEventListener("visibilitychange", () => {
    if (document.hidden) post({ type: "flush" });
  });
}

/**
 * Example: `const files = connectFiles(post, rpc);` `post` sends one message to the worker and `rpc`
 * also waits for the answer.
 */
export function connectFiles(post, rpc) {
  const state = { files: "saved", hasUnsaved: false };
  const panel = new FilePanel(document.body, fileHost(rpc));
  guardClose(state, post);
  return {
    setState(name, cause) {
      state.files = name;
      panel.setState(name, cause);
    },
    setUnsaved: (hasUnsaved) => (state.hasUnsaved = hasUnsaved),
    addDropped: (files) => panel.addDropped(files),
    ownsKey: (event) => panel.contains(event.target),
  };
}
