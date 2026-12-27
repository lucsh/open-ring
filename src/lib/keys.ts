const NAMES: Record<string, string> = {
  ArrowUp: "Up", ArrowDown: "Down", ArrowLeft: "Left", ArrowRight: "Right",
};
const MODIFIER_CODES = /^(Control|Shift|Alt|Meta|OS)(Left|Right)?$/;

type KeyPress = Pick<KeyboardEvent, "code" | "key" | "ctrlKey" | "altKey" | "shiftKey" | "metaKey">;

/** Turns a key press into config text like "Mod+Shift+K", or null while only modifiers are down. */
export function comboFrom(e: KeyPress, mac: boolean): string | null {
  if (!e.code || MODIFIER_CODES.test(e.code)) return null;
  const parts: string[] = [];
  if (mac ? e.metaKey : e.ctrlKey) parts.push("Mod");
  if (mac && e.ctrlKey) parts.push("Ctrl");
  if (!mac && e.metaKey) parts.push("Win");
  if (e.altKey) parts.push("Alt");
  if (e.shiftKey) parts.push("Shift");
  // The typed letter respects layouts such as Dvorak; other keys go by position.
  const letter = /^[a-z]$/i.test(e.key) ? e.key.toUpperCase() : null;
  parts.push(letter ?? NAMES[e.code] ?? e.code.replace(/^(Key|Digit)/, ""));
  return parts.join("+");
}

/** Config text as people on this OS know it, e.g. "Ctrl + C" or "⌘ C". */
export function pretty(combo: string, mac: boolean): string {
  const names: Record<string, string> = mac
    ? { mod: "⌘", cmd: "⌘", win: "⌘", ctrl: "⌃", alt: "⌥", shift: "⇧" }
    : { mod: "Ctrl", cmd: "Win" };
  return combo.split("+").map((t) => names[t.toLowerCase()] ?? t).join(mac ? " " : " + ");
}
