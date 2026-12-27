// SPDX-License-Identifier: GPL-2.0-only
// A canvas gets no screen keyboard, thus a hidden text field has the focus and its edits go to the
// desktop UI as key presses.

/** The field always has this text, because an empty field reports no Backspace. */
const FILLER = "  ";
/** Safari reports no edit for Enter here, and no browser for a deletion with nothing to delete. */
const DIRECT_KEYS = ["Enter", "Backspace", "Delete"];

/** The key presses of one edit as `{ code, key }`. Example: `keysOf("insertText", "5")`. */
export function keysOf(inputType, data) {
  if (inputType.startsWith("delete")) {
    const name = inputType.endsWith("Forward") ? "Delete" : "Backspace";
    return [{ code: name, key: name }];
  }
  if (["insertLineBreak", "insertParagraph"].includes(inputType)) {
    return [{ code: "Enter", key: "Enter" }];
  }
  return [...(data ?? "")].map((key) => ({ code: "", key }));
}

/** Example: `const keyboard = new ScreenKeyboard(document.body, (code, key) => press(code, key));` */
export class ScreenKeyboard {
  constructor(parent, press) {
    this.press = press;
    this.field = document.createElement("input");
    this.field.id = "screen-keyboard";
    this.field.setAttribute("aria-label", "Text for the active field");
    for (const name of ["autocapitalize", "autocomplete", "autocorrect"]) {
      this.field.setAttribute(name, "off");
    }
    this.field.spellcheck = false;
    this.field.addEventListener("beforeinput", (event) => this.edit(event));
    // A composed text changes until its end; only the final text is sent.
    this.field.addEventListener("compositionend", (event) => {
      this.send("insertText", event.data);
      this.fill();
    });
    this.field.addEventListener("keydown", (event) => this.key(event));
    this.field.addEventListener("keyup", (event) => this.key(event));
    parent.append(this.field);
  }

  edit(event) {
    if (event.isComposing || event.inputType.includes("Composition")) return;
    event.preventDefault();
    this.send(event.inputType, event.data ?? event.dataTransfer?.getData("text/plain"));
  }

  /** The page also sends the keys of a real keyboard; the ones that edit come from `edit`. */
  key(event) {
    const isComposing = event.isComposing || event.keyCode === 229;
    if (event.ctrlKey || event.metaKey) return;
    if (DIRECT_KEYS.includes(event.key) && !isComposing) {
      event.preventDefault();
      event.stopPropagation();
      if (event.type === "keydown") this.press(event.key, event.key);
      return;
    }
    if (isComposing || event.key.length === 1 || event.key === "Unidentified") event.stopPropagation();
  }

  send(inputType, text) {
    for (const { code, key } of keysOf(inputType, text)) this.press(code, key);
  }

  fill() {
    this.field.value = FILLER;
    this.field.setSelectionRange(FILLER.length, FILLER.length);
  }

  get isOpen() {
    return document.activeElement === this.field;
  }

  toggle() {
    if (this.isOpen) {
      this.field.blur();
      return;
    }
    this.field.focus({ preventScroll: true });
    this.fill();
  }
}
