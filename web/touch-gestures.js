// SPDX-License-Identifier: GPL-2.0-only
// Turns fingers into the pointer and wheel messages that a mouse gives, because the desktop UI
// reads one pointer with buttons. One finger acts as the left button, or turns the view while
// `orbit` is on. Two fingers move the view and zoom, and scroll where `scrolls()` is true. A long
// press is a right click.

const LEFT = 0;
const MIDDLE = 1;
const RIGHT = 2;
const DOWN = 0;
const UP = 1;
const MOVE = 2;

/** A finger that moves less than this many CSS pixels taps. */
const TAP_SLOP = 8;
const LONG_PRESS_MS = 550;
/** A sketch takes a point when the button goes down, thus wait for a possible second finger. */
const SECOND_FINGER_MS = 80;
/** The UI wants both clicks of a double click at one place, but fingers miss it. */
const DOUBLE_TAP_MS = 300;
const DOUBLE_TAP_SLOP = 24;
/** Two fingers scroll one notch of the wheel for this many CSS pixels. */
const SCROLL_STEP = 40;
/** The wheel zooms by this factor for each notch, see WHEEL_ZOOM_FACTOR in gestures.rs. */
const NOTCH = Math.log(1 / 0.9);
const WHEEL_DELTA_PER_NOTCH = 100;

function middleOf(a, b) {
  return { x: (a.x + b.x) / 2, y: (a.y + b.y) / 2 };
}

function distance(a, b) {
  return Math.hypot(a.x - b.x, a.y - b.y);
}

/**
 * Example: `const touch = new TouchGestures({ pointer: send, wheel: sendWheel });`
 * `pointer(kind, point, button, shift)` and `wheel(point, deltaY)` receive CSS pixels.
 */
export class TouchGestures {
  constructor({
    pointer,
    wheel,
    scrolls = () => false,
    now = () => performance.now(),
    setTimer = setTimeout,
    clearTimer = clearTimeout,
  }) {
    this.sink = { pointer, wheel };
    this.scrolls = scrolls;
    this.now = now;
    this.lastTap = null;
    this.setTimer = (task, wait) => setTimer(task, wait);
    this.clearTimer = (timer) => clearTimer(timer);
    this.fingers = new Map();
    this.orbit = false;
    this.state = "idle";
    this.held = null;
    this.timer = null;
  }

  down(id, point) {
    this.fingers.set(id, point);
    if (this.fingers.size === 1) this.startOne(point);
    else if (this.fingers.size === 2) this.startTwo();
    else this.finish(point);
  }

  move(id, point) {
    if (!this.fingers.has(id)) return;
    this.fingers.set(id, point);
    if (this.state === "waiting") this.moveWaiting(point);
    else if (this.state === "dragging") this.drag(point);
    else if (this.state === "two") this.moveTwo();
  }

  up(id, point) {
    if (!this.fingers.delete(id)) return;
    if (this.state === "waiting") this.endWaiting(point);
    else this.finish(point);
    if (this.fingers.size === 0) this.state = "idle";
  }

  endWaiting(point) {
    if (distance(this.origin, point) < TAP_SLOP) {
      this.tap();
      return;
    }
    this.startDrag(point); // A quick stroke.
    this.finish(point);
  }

  /** The system took the finger away: release the button, but do not tap. */
  cancel(id) {
    const point = this.fingers.get(id);
    if (!this.fingers.delete(id)) return;
    this.finish(point);
    if (this.fingers.size === 0) this.state = "idle";
  }

  /** The page loses the fingers, for example when the user changes to another app. */
  reset() {
    for (const id of [...this.fingers.keys()]) this.cancel(id);
  }

  startOne(point) {
    this.state = "waiting";
    this.startedAt = this.now();
    const last = this.lastTap;
    const isSecondTap =
      last &&
      this.startedAt - last.time < DOUBLE_TAP_MS &&
      distance(last.point, point) < DOUBLE_TAP_SLOP;
    this.start = isSecondTap ? last.point : point;
    this.origin = point;
    // The UI finds the item below the pointer from its last position, thus move there first.
    this.sink.pointer(MOVE, this.start, LEFT, false);
    this.timer = this.setTimer(() => this.longPress(), LONG_PRESS_MS);
  }

  moveWaiting(point) {
    if (distance(this.origin, point) < TAP_SLOP) return;
    this.stopTimer();
    if (this.now() - this.startedAt >= SECOND_FINGER_MS) this.startDrag(point);
  }

  startDrag(point) {
    this.state = "dragging";
    this.press(this.origin, this.orbit ? MIDDLE : LEFT, this.orbit);
    this.drag(point);
  }

  drag(point) {
    this.sink.pointer(MOVE, point, LEFT, this.held?.shift ?? false);
  }

  tap() {
    this.stopTimer();
    this.press(this.start, LEFT, false);
    this.release(this.start);
    this.lastTap = { point: this.start, time: this.now() };
    this.state = "idle";
  }

  longPress() {
    this.timer = null;
    if (this.state !== "waiting") return;
    this.press(this.start, RIGHT, false);
    this.release(this.start);
    this.state = "done";
  }

  startTwo() {
    const [a, b] = [...this.fingers.values()];
    this.finish(a);
    this.state = "two";
    this.span = Math.max(distance(a, b), 1);
    this.center = middleOf(a, b);
    this.sink.pointer(MOVE, this.center, LEFT, false);
  }

  moveTwo() {
    const [a, b] = [...this.fingers.values()];
    const center = middleOf(a, b);
    if (!this.held) {
      const moved = Math.max(distance(center, this.center), Math.abs(distance(a, b) - this.span));
      if (moved < TAP_SLOP) return;
      if (this.scrolls()) {
        this.scroll(center);
        return;
      }
      this.press(this.center, MIDDLE, false);
    }
    this.sink.pointer(MOVE, center, LEFT, false);
    const notches = Math.trunc(Math.log(Math.max(distance(a, b), 1) / this.span) / NOTCH);
    if (notches === 0) return;
    this.span *= Math.exp(notches * NOTCH);
    this.sink.wheel(center, -notches * WHEEL_DELTA_PER_NOTCH);
  }

  /** The content follows the fingers; the pointer stays over the list where they started. */
  scroll(center) {
    const steps = Math.trunc((center.y - this.center.y) / SCROLL_STEP);
    if (steps === 0) return;
    this.center = { x: this.center.x, y: this.center.y + steps * SCROLL_STEP };
    this.sink.wheel(this.origin, -steps * WHEEL_DELTA_PER_NOTCH);
  }

  /** End the gesture; the fingers that stay do nothing until all are up. */
  finish(point) {
    this.stopTimer();
    if (this.held) this.release(point);
    this.state = "done";
  }

  press(point, button, shift) {
    this.held = { button, shift };
    this.sink.pointer(DOWN, point, button, shift);
  }

  release(point) {
    const { button, shift } = this.held;
    this.held = null;
    this.sink.pointer(UP, point, button, shift);
  }

  stopTimer() {
    if (this.timer !== null) this.clearTimer(this.timer);
    this.timer = null;
  }
}
