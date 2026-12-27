// SPDX-License-Identifier: GPL-2.0-only
// The list of the files that the browser keeps. It is a page element, because a browser opens its
// file picker and its share sheet only from a click on one.

const STATES = {
  saved: "Kept in this browser",
  saving: "Keeping…",
  failed: "NOT kept in this browser",
  off: "Files are NOT kept in this browser",
  lost: "NOT kept. Copy out your files before you load this page again",
};
const MAY_BE_DELETED =
  "The browser can delete files that you do not use for some days. Copy out what you need.";

/** Example: `button("Close", "Close the list", () => close());` */
export function button(label, title, action) {
  const element = document.createElement("button");
  element.type = "button";
  element.textContent = label;
  element.title = title;
  element.addEventListener("click", action);
  return element;
}

function picker(isFolder, use) {
  const input = document.createElement("input");
  input.type = "file";
  input.multiple = true;
  input.webkitdirectory = isFolder;
  input.hidden = true;
  input.addEventListener("cancel", () => input.remove());
  input.addEventListener("change", () => {
    input.remove();
    use([...input.files]);
  });
  document.body.append(input); // Safari can forget a picker that is not in the page.
  input.click();
}

function sizeText(bytes) {
  return bytes < 1e6 ? `${Math.ceil(bytes / 1e3)} kB` : `${(bytes / 1e6).toFixed(1)} MB`;
}

function shareOrDownload(name, bytes) {
  const file = new File([bytes], name, { type: "application/octet-stream" });
  if (navigator.maxTouchPoints > 0 && navigator.canShare?.({ files: [file] })) {
    return navigator.share({ files: [file] }).catch((error) => {
      if (error.name !== "AbortError") throw error;
    });
  }
  const link = document.createElement("a");
  link.href = URL.createObjectURL(file);
  link.download = name;
  link.click();
  setTimeout(() => URL.revokeObjectURL(link.href), 60_000);
  return Promise.resolve();
}

function plural(count) {
  return `${count} file${count === 1 ? "" : "s"}`;
}

/** Example: `const panel = new FilePanel(document.body, { addFiles, files, read, open, ... });` */
export class FilePanel {
  constructor(parent, host) {
    this.host = host;
    this.bar = document.createElement("div");
    this.bar.id = "page-bar";
    this.files = button("Files", "Open and copy files", () => this.toggleFiles());
    this.bar.append(this.files);
    this.buildPanel();
    parent.append(this.bar, this.panel);
  }

  buildPanel() {
    this.panel = document.createElement("div");
    this.panel.id = "file-panel";
    this.panel.hidden = true;
    this.panel.tabIndex = -1;
    this.panel.setAttribute("role", "dialog");
    this.panel.setAttribute("aria-label", "Files");
    this.panel.addEventListener("keydown", (event) => {
      if (event.key === "Escape") this.close();
    });
    const add = (isFolder) => () => picker(isFolder, (files) => this.add(files));
    const head = document.createElement("div");
    this.retry = button("Try again", "Keep the files again", () => this.run(() => this.host.retry()));
    this.retry.hidden = true;
    head.append(
      button("Add files…", "Copy files into Oblikovati", add(false)),
      button("Add folder…", "Copy an assembly with its folders", add(true)),
      this.retry,
      button("Close", "Close the list", () => this.close()),
    );
    [this.state, this.message, this.advice] = ["p", "p", "p"].map((tag) => document.createElement(tag));
    for (const text of [this.state, this.message]) text.setAttribute("role", "status");
    this.list = document.createElement("ul");
    this.panel.append(head, this.state, this.message, this.advice, this.list);
  }

  contains(element) {
    return this.bar.contains(element) || this.panel.contains(element);
  }

  close() {
    this.panel.hidden = true;
    document.getElementById("viewport")?.focus({ preventScroll: true });
  }

  /** The button shows a fault all the time; the panel opens once for each new fault. */
  setState(state, cause) {
    const text = cause ? `${STATES[state]}: ${cause}` : STATES[state];
    const isBad = ["failed", "off", "lost"].includes(state);
    // Ask when the first file is safe, because a Save of the application adds files too.
    if (state === "saved" && this.lastState === "saving") void this.run(() => this.askToKeep());
    this.lastState = state;
    const isNew = isBad && text !== this.lastFault;
    if (state !== "saving") this.lastFault = isBad ? text : null;
    this.state.textContent = text;
    this.state.className = this.files.className = isBad ? "bad" : "";
    this.files.textContent = isBad ? "Files: NOT kept" : "Files";
    this.retry.hidden = state !== "failed";
    if (isNew) void this.showFiles();
  }

  toggleFiles() {
    if (this.panel.hidden) void this.showFiles();
    else this.close();
  }

  showFiles() {
    this.message.textContent = "";
    this.panel.hidden = false;
    this.panel.focus({ preventScroll: true });
    return this.run(() => this.refresh());
  }

  async refresh() {
    this.list.replaceChildren(...(await this.host.files()).map((file) => this.fileRow(file)));
  }

  fileRow({ path, size }) {
    const row = document.createElement("li");
    const name = path.split("/").at(-1);
    const label = document.createElement("span");
    label.textContent = `${path.replace(/^\/web\//, "")} (${sizeText(size)})`;
    const act = (text, title, task) => {
      const element = button(text, title, () => this.run(task));
      element.setAttribute("aria-label", title);
      return element;
    };
    row.append(
      label,
      act("Open", `Open ${name}`, () => this.open(path)),
      act("Copy out", `Copy out ${name}`, () => this.copyOut(path, name)),
      act("Delete", `Delete ${name}`, () => this.remove(path, name)),
    );
    return row;
  }

  async open(path) {
    this.message.textContent = "Opening…";
    await this.host.open(path);
    this.close();
  }

  async copyOut(path, name) {
    await shareOrDownload(name, await this.host.read(path));
  }

  async remove(path, name) {
    if (!window.confirm(`Delete ${name} from this browser?`)) return;
    await this.host.remove(path);
    await this.refresh();
    this.panel.focus({ preventScroll: true }); // The button with the focus is gone.
  }

  add(files) {
    return this.run(async () => {
      this.message.textContent = "Adding…";
      const mayReplace = (count) =>
        window.confirm(
          `${plural(count)} with the same name exist here. Replace them, with all changes that ` +
            "you made here? Cancel adds only the other files.",
        );
      const { added, faults } = await this.host.addFiles(files, mayReplace);
      await this.refresh();
      const text = `${plural(added.length)} added`;
      this.message.textContent = [text, ...faults].join(". NOT added: ");
      return faults.length === 0;
    });
  }

  async addDropped(files) {
    await this.showFiles();
    const isAdded = await this.add(files);
    if (isAdded && files.length === 1) await this.run(() => this.open(this.host.pathOf(files[0])));
  }

  /** Without this permission a browser can delete the files of a page that is not in use. */
  async askToKeep() {
    const storage = navigator.storage;
    const isKept = (await storage?.persisted?.()) || (await storage?.persist?.());
    this.advice.textContent = isKept ? "" : MAY_BE_DELETED;
  }

  async run(task) {
    try {
      return await task();
    } catch (error) {
      this.message.textContent = String(error?.message ?? error);
      return undefined;
    }
  }
}
