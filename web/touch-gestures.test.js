// SPDX-License-Identifier: GPL-2.0-only
// Run: node --test "web/*.test.js"
import assert from "node:assert/strict";
import { test } from "node:test";
import { TouchGestures } from "./touch-gestures.js";

const KINDS = ["down", "up", "move"];

function recorder() {
  const log = [];
  let timer = null;
  const clock = { now: 0, scrolls: false };
  const touch = new TouchGestures({
    pointer: (kind, point, button, shift) =>
      log.push(
        kind === 2
          ? `move ${point.x},${point.y}${shift ? " shift" : ""}`
          : `${KINDS[kind]} ${button} ${point.x},${point.y}${shift ? " shift" : ""}`,
      ),
    wheel: (point, delta) => log.push(`wheel ${delta} ${point.x},${point.y}`),
    scrolls: () => clock.scrolls,
    now: () => clock.now,
    setTimer: (task) => (timer = task),
    clearTimer: () => (timer = null),
  });
  // A finger that rests longer than a second finger needs.
  const down = (id, point) => {
    touch.down(id, point);
    clock.now += 1000;
  };
  return { touch, log, clock, down, wait: () => timer?.() };
}

const at = (x, y) => ({ x, y });

test("a tap moves the pointer and clicks", () => {
  const { touch, log } = recorder();
  touch.down(1, at(10, 20));
  touch.move(1, at(12, 20));
  touch.up(1, at(12, 20));
  assert.deepEqual(log, ["move 10,20", "down 0 10,20", "up 0 10,20"]);
});

test("a drag presses where the finger started", () => {
  const { touch, log, down } = recorder();
  down(1, at(0, 0));
  touch.move(1, at(20, 0));
  touch.up(1, at(30, 0));
  assert.deepEqual(log, ["move 0,0", "down 0 0,0", "move 20,0", "up 0 30,0"]);
});

test("one finger turns the view while orbit is on, and still taps", () => {
  const { touch, log, down } = recorder();
  touch.orbit = true;
  down(1, at(0, 0));
  touch.move(1, at(20, 0));
  touch.up(1, at(20, 0));
  assert.deepEqual(log, ["move 0,0", "down 1 0,0 shift", "move 20,0 shift", "up 1 20,0 shift"]);
  log.length = 0;
  down(1, at(5, 5));
  touch.up(1, at(5, 5));
  assert.deepEqual(log, ["move 5,5", "down 0 5,5", "up 0 5,5"]);
});

test("a long press is one right click", () => {
  const { touch, log, wait } = recorder();
  touch.down(1, at(5, 5));
  wait();
  touch.move(1, at(50, 5));
  touch.up(1, at(50, 5));
  assert.deepEqual(log, ["move 5,5", "down 2 5,5", "up 2 5,5"]);
});

test("two fingers move the view and never click", () => {
  const { touch, log } = recorder();
  touch.down(1, at(0, 0));
  touch.down(2, at(100, 0));
  touch.move(1, at(0, 10));
  touch.move(2, at(100, 10));
  touch.up(1, at(0, 10));
  touch.move(2, at(200, 90));
  touch.up(2, at(200, 90));
  assert.deepEqual(log, [
    "move 0,0",
    "move 50,0",
    "down 1 50,0",
    "move 50,10",
    "up 1 0,10",
  ]);
});

test("a pinch zooms in with a negative wheel delta, and back", () => {
  const { touch, log } = recorder();
  touch.down(1, at(0, 0));
  touch.down(2, at(100, 0));
  log.length = 0;
  touch.move(2, at(124, 0));
  touch.move(2, at(100, 0));
  assert.deepEqual(log, [
    "down 1 50,0",
    "move 62,0",
    "wheel -200 62,0",
    "move 50,0",
    "wheel 200 50,0",
  ]);
});

test("a second finger releases the drag of the first", () => {
  const { touch, log, down } = recorder();
  down(1, at(0, 0));
  touch.move(1, at(20, 0));
  down(2, at(40, 0));
  assert.deepEqual(log.slice(3), ["up 0 20,0", "move 30,0"]);
});

test("a cancelled finger releases the button and does not click", () => {
  const { touch, log, down } = recorder();
  down(1, at(0, 0));
  touch.cancel(1);
  assert.deepEqual(log, ["move 0,0"]);
  down(1, at(0, 0));
  touch.move(1, at(20, 0));
  touch.reset();
  assert.equal(log.at(-1), "up 0 20,0");
  down(3, at(1, 1));
  touch.up(3, at(1, 1));
  assert.equal(log.at(-1), "up 0 1,1");
});

test("a first finger that moves before the second one presses nothing", () => {
  const { touch, log, clock } = recorder();
  touch.down(1, at(0, 0));
  clock.now += 30;
  touch.move(1, at(12, 0));
  touch.down(2, at(100, 0));
  touch.up(2, at(100, 0));
  touch.up(1, at(12, 0));
  assert.deepEqual(log, ["move 0,0", "move 56,0"]);
});

test("a quick stroke is a drag and no tap", () => {
  const { touch, log, clock } = recorder();
  touch.down(1, at(0, 0));
  clock.now += 30;
  touch.up(1, at(40, 0));
  assert.deepEqual(log, ["move 0,0", "down 0 0,0", "move 40,0", "up 0 40,0"]);
});

test("the second tap of a double tap clicks at the first one", () => {
  const { touch, log, clock } = recorder();
  touch.down(1, at(10, 10));
  touch.up(1, at(10, 10));
  clock.now += 200;
  touch.down(1, at(22, 14));
  touch.up(1, at(22, 14));
  assert.deepEqual(log.slice(3), ["move 10,10", "down 0 10,10", "up 0 10,10"]);
  clock.now += 400;
  touch.down(1, at(22, 14));
  assert.equal(log.at(-1), "move 22,14");
});

test("two fingers scroll a list and press nothing", () => {
  const { touch, log, clock } = recorder();
  clock.scrolls = true;
  touch.down(1, at(0, 200));
  touch.down(2, at(100, 200));
  log.length = 0;
  touch.move(1, at(0, 100));
  touch.move(2, at(100, 100));
  touch.up(1, at(0, 100));
  touch.up(2, at(100, 100));
  assert.deepEqual(log, ["wheel 100 0,200", "wheel 100 0,200"]);
});
