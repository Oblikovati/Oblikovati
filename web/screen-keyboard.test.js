// SPDX-License-Identifier: GPL-2.0-only
// Run: node --test "web/*.test.js"
import assert from "node:assert/strict";
import { test } from "node:test";
import { keysOf } from "./screen-keyboard.js";

const names = (type, data) => keysOf(type, data).map(({ code, key }) => [code, key]);

test("each edit becomes the keys of a real keyboard", () => {
  assert.deepEqual(names("insertText", "2,5"), [["", "2"], ["", ","], ["", "5"]]);
  assert.deepEqual(names("insertText", null), []);
  assert.deepEqual(names("insertLineBreak", null), [["Enter", "Enter"]]);
  for (const type of ["deleteContentBackward", "deleteWordBackward", "deleteSoftLineBackward"]) {
    assert.deepEqual(names(type, null), [["Backspace", "Backspace"]]);
  }
  assert.deepEqual(names("deleteContentForward", null), [["Delete", "Delete"]]);
});
