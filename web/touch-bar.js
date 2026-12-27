// SPDX-License-Identifier: GPL-2.0-only
// Page buttons for what fingers cannot do on the canvas: a browser opens its screen keyboard only
// from a tap on a page element, and a tablet has no Esc and no Tab.

import { button } from "./file-panel.js";

/** Example: `const bar = new TouchBar(pageBar, { press, setOrbit, showKeyboard });` */
export class TouchBar {
  constructor(parent, host) {
    this.host = host;
    // A button must not take the focus from the text field of the screen keyboard.
    parent.addEventListener("mousedown", (event) => event.preventDefault());
    parent.prepend(this.touchKeys(), this.moreButton());
  }

  touchKeys() {
    this.orbit = button("Turn view", "One finger turns the view", () => this.toggleOrbit());
    this.orbit.setAttribute("aria-pressed", "false");
    const keys = document.createElement("div");
    keys.id = "touch-keys";
    keys.append(
      this.orbit,
      button("Esc", "Cancel the command", () => this.host.press("Escape")),
      button("Tab", "Go to the next field", () => this.host.press("Tab")),
      button("Keyboard", "Show or hide the keyboard", () => this.host.showKeyboard()),
    );
    this.keys = keys;
    return keys;
  }

  moreButton() {
    const more = button("Hide", "Hide or show the touch buttons", () => {
      this.keys.hidden = !this.keys.hidden;
      more.textContent = this.keys.hidden ? "Touch" : "Hide";
    });
    more.id = "touch-more";
    return more;
  }

  toggleOrbit() {
    const on = this.orbit.getAttribute("aria-pressed") !== "true";
    this.orbit.setAttribute("aria-pressed", String(on));
    this.host.setOrbit(on);
  }
}
