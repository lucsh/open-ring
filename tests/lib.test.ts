import assert from "node:assert/strict";
import { test } from "vitest";
import { hit, offset } from "../src/lib/geometry.ts";
import { comboFrom, pretty } from "../src/lib/keys.ts";
import { addItems, addProfiles, usable, type Item } from "../src/lib/types.ts";

test("pointing at any bubble selects it", () => {
  for (let count = 1; count <= 8; count++)
    for (let i = 0; i < count; i++) {
      const { x, y } = offset(i, count);
      assert.equal(hit(x, y, count), i, `${i} of ${count}`);
    }
});

test("the middle and far away select nothing", () => {
  assert.equal(hit(0, 0, 8), -1);
  assert.equal(hit(10, -30, 8), -1);
  assert.equal(hit(0, -900, 8, 180), -1);
  assert.equal(hit(0, -900, 8), 0);
  assert.equal(hit(-1, -100, 8), 0); // just left of the top wraps round
});

const press = (code: string, key: string, mods = {}) =>
  ({ code, key, ctrlKey: false, altKey: false, shiftKey: false, metaKey: false, ...mods });

test("key presses become portable combos", () => {
  assert.equal(comboFrom(press("F8", "F8"), false), "F8");
  assert.equal(comboFrom(press("KeyC", "c", { ctrlKey: true }), false), "Mod+C");
  assert.equal(comboFrom(press("KeyC", "c", { metaKey: true }), true), "Mod+C");
  assert.equal(comboFrom(press("KeyC", "c", { ctrlKey: true }), true), "Ctrl+C");
  assert.equal(comboFrom(press("Digit1", "!", { shiftKey: true, metaKey: true }), false), "Win+Shift+1");
  assert.equal(comboFrom(press("ArrowUp", "ArrowUp", { altKey: true }), false), "Alt+Up");
  assert.equal(comboFrom(press("ControlLeft", "Control", { ctrlKey: true }), false), null);
});

test("combos read naturally on each OS", () => {
  assert.equal(pretty("Mod+Shift+K", false), "Ctrl + Shift + K");
  assert.equal(pretty("Mod+Shift+K", true), "⌘ ⇧ K");
});

const mute = (label: string): Item => ({ label, icon: "mute", action: { type: "mute" } });

test("imports fit directly, then as a folder, then not at all", () => {
  const ring = (n: number) => Array.from({ length: n }, (_, i) => mute(`${i}`));
  assert.equal(addItems(ring(3), ring(5), "x")!.length, 8);
  const folded = addItems(ring(6), ring(5), "x")!;
  assert.equal(folded.length, 7);
  assert.equal(folded[6].action.type, "folder");
  assert.equal(addItems(ring(8), ring(1), "x"), null);
});

test("imported app rings never replace yours", () => {
  const mine = [{ name: "Mine", windows: "Paint.exe", items: [mute("a")] }];
  const theirs = [
    { name: "Theirs", windows: "paint", items: [mute("b")] },
    { name: "Code", mac: "Code", items: [mute("c")] },
  ];
  assert.deepEqual(addProfiles(mine, theirs).map((p) => p.name), ["Mine", "Code"]);
});

test("launchers need a target for this OS", () => {
  const item: Item = { label: "a", icon: "app", action: { type: "open", windows: "calc.exe" } };
  assert.equal(usable(item, false), true);
  assert.equal(usable(item, true), false);
});
