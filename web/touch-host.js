// SPDX-License-Identifier: GPL-2.0-only
// Connects fingers, the pen and the screen keyboard to the UI worker.

import { ScreenKeyboard } from "./screen-keyboard.js";
import { TouchBar } from "./touch-bar.js";
import { TouchGestures } from "./touch-gestures.js";

const DOWN = 0;
const UP = 1;
const MOVE = 2;
const MIDDLE = 1;
const NO_KEYS = { shift: false, control: false, alt: false, meta: false };

function pressKey(post, code, key) {
  for (const pressed of [true, false]) post({ type: "key", code, key, pressed, ...NO_KEYS });
}

function modifiersOf(event) {
  const { shiftKey, ctrlKey, altKey, metaKey } = event;
  return { shift: shiftKey, control: ctrlKey, alt: altKey, meta: metaKey };
}

/** The screen keyboard covers the page, but only the visual viewport tells its height. */
function followScreenKeyboard() {
  const view = window.visualViewport;
  view?.addEventListener("resize", () => {
    if (view.scale > 1.01) return;
    const covered = Math.max(0, Math.round(window.innerHeight - view.height));
    document.documentElement.style.setProperty("--covered", `${covered}px`);
    window.scrollTo(0, 0);
  });
}

/** Fingers make gestures. A pen is as exact as a mouse, thus it acts as one. */
class CanvasTouch {
  constructor(canvas, post) {
    this.canvas = canvas;
    this.post = post;
    this.keys = NO_KEYS;
    this.isOverPanel = false;
    this.penButton = null;
    this.gestures = new TouchGestures({
      pointer: (kind, point, button, shift) => this.pointer(kind, point, button, shift),
      wheel: (point, deltaY) =>
        post({ type: "wheel", cssX: point.x, cssY: point.y, deltaY, deltaMode: 0 }),
      scrolls: () => this.isOverPanel,
    });
    canvas.addEventListener("pointercancel", (event) => this.cancel(event));
    window.addEventListener("blur", () => this.reset());
    document.addEventListener("visibilitychange", () => this.reset());
  }

  /** The page can lose a finger or the pen without a message, for example to another app. */
  reset() {
    this.gestures.reset();
    this.liftPen();
  }

  pointer(kind, point, button, shift) {
    const keys = { ...this.keys, shift: shift || this.keys.shift };
    this.post({ type: "pointer", kind, cssX: point.x, cssY: point.y, button, ...keys });
  }

  local(event) {
    const rect = this.canvas.getBoundingClientRect();
    return { x: event.clientX - rect.left, y: event.clientY - rect.top };
  }

  handle(kind, event) {
    if (event.pointerType === "mouse") return false;
    document.body.classList.add("has-touch");
    this.keys = modifiersOf(event);
    if (event.pointerType === "pen") this.pen(kind, event);
    else if (this.penButton === null) this.finger(kind, event);
    return true;
  }

  finger(kind, event) {
    // The first finger of a new gesture: an older one that never went up is gone.
    if (kind === DOWN && event.isPrimary) this.gestures.reset();
    const { gestures } = this;
    [gestures.down, gestures.up, gestures.move][kind].call(gestures, event.pointerId, this.local(event));
  }

  /** While the pen writes, the hand on the screen does nothing. */
  pen(kind, event) {
    const point = this.local(event);
    this.penPoint = point;
    const orbits = this.gestures.orbit;
    if (kind === MOVE) {
      this.pointer(MOVE, point, 0, orbits && this.penButton !== null);
      return;
    }
    if (kind === DOWN) {
      this.gestures.reset();
      this.penButton = orbits ? MIDDLE : event.button;
      // A pen without hover jumps, and the UI finds the item from the last position.
      this.pointer(MOVE, point, 0, false);
    }
    this.pointer(kind, point, this.penButton ?? event.button, orbits);
    if (kind !== DOWN) this.penButton = null;
  }

  cancel(event) {
    if (event.pointerType === "pen") this.liftPen();
    else this.gestures.cancel(event.pointerId);
  }

  /** Release at the last place of the pen, because a cancel can have none. */
  liftPen() {
    if (this.penButton === null) return;
    this.pointer(UP, this.penPoint, this.penButton, this.gestures.orbit);
    this.penButton = null;
  }
}

/**
 * Example: `const host = connectTouch(canvas, post);` `post` sends one message to the worker.
 * `host.handle(kind, event)` is true for a finger or a pen.
 */
export function connectTouch(canvas, post) {
  const touch = new CanvasTouch(canvas, post);
  const keyboard = new ScreenKeyboard(document.body, (code, key) => pressKey(post, code, key));
  new TouchBar(document.getElementById("page-bar"), {
    showKeyboard: () => keyboard.toggle(),
    press: (key) => pressKey(post, key, key),
    setOrbit: (on) => (touch.gestures.orbit = on),
  });
  followScreenKeyboard();
  // Safari zooms the page with two fingers on a trackpad, and the canvas cannot zoom it back.
  document.addEventListener("gesturestart", (event) => event.preventDefault());
  return {
    setOverPanel: (isOverPanel) => (touch.isOverPanel = isOverPanel),
    handle: (kind, event) => touch.handle(kind, event),
  };
}
