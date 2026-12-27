// Mirrors src-tauri/src/config.rs.
export type MediaCommand = "play-pause" | "next" | "previous";

export type Action =
  | { type: "media"; command: MediaCommand }
  | { type: "volume"; step: number }
  | { type: "mute" }
  | { type: "keys"; keys: string; mac?: string }
  | { type: "open"; windows?: string; mac?: string }
  | { type: "folder"; items: Item[] }
  | ({ type: "dial"; mac?: DialKeys } & DialKeys)
  | { type: "mute-mic" }
  | { type: "lock" }
  | { type: "text"; text: string }
  | { type: "steps"; steps: Action[] }
  | { type: "wait"; ms: number };

export interface DialKeys {
  up: string;
  down: string;
  press?: string;
}

/** What each step of a several-step action can be. */
export const STEP_TYPES: Partial<Record<Action["type"], string>> = {
  keys: "Keyboard shortcut",
  text: "Type text",
  open: "Open app, file or website",
  wait: "Wait",
  media: "Media control",
  mute: "Mute sound",
  "mute-mic": "Mute microphone",
  lock: "Lock screen",
};

/** What a bubble can be. */
export const BUBBLE_TYPES: Partial<Record<Action["type"], string>> = {
  media: "Media control",
  volume: "Volume dial",
  dial: "Custom dial",
  mute: "Mute sound",
  "mute-mic": "Mute microphone",
  keys: "Keyboard shortcut",
  text: "Type text",
  open: "Open app, file or website",
  steps: "Several steps",
  lock: "Lock screen",
  folder: "Folder",
};

export function blank(type: Action["type"]): Action {
  switch (type) {
    case "media": return { type, command: "play-pause" };
    case "volume": return { type, step: 2 };
    case "keys": return { type, keys: "Mod+C" };
    case "dial": return { type, up: "Mod+Equal", down: "Mod+Minus", press: "Mod+0" };
    case "open": return { type, windows: "https://example.com", mac: "https://example.com" };
    case "text": return { type, text: "Hello!" };
    case "steps": return { type, steps: [blank("keys")] };
    case "wait": return { type, ms: 500 };
    case "folder": return { type, items: [{ label: "Play / Pause", icon: "play", action: blank("media") }] };
    case "mute":
    case "mute-mic":
    case "lock": return { type };
  }
}

/** Whether scrolling over this bubble does something. */
export const isDial = (item?: Item) => item?.action.type === "volume" || item?.action.type === "dial";

export interface Item {
  label: string;
  icon: string;
  action: Action;
}

export interface Config {
  version: number;
  trigger: string;
  accent: string;
  /** Show the ring only while the trigger is held. */
  hold: boolean;
  /** Scrolling forward turns dials down instead of up. */
  reverse_dials: boolean;
  items: Item[];
  /** Left out of the file when there are none. */
  profiles?: Profile[];
}

/** A ring used instead of the main one while an app is in front. */
export interface Profile {
  name: string;
  windows?: string;
  mac?: string;
  items: Item[];
}

export const MAX_ITEMS = 8;

/** A launcher with no target for this OS can't do anything here. */
export function usable(item: Item, mac: boolean): boolean {
  return item.action.type !== "open" || !!(mac ? item.action.mac : item.action.windows)?.trim();
}

/**
 * Adds imported bubbles to a ring: directly if they fit, else as one folder, else not at all.
 */
export function addItems(current: Item[], incoming: Item[], folderName: string): Item[] | null {
  if (current.length + incoming.length <= MAX_ITEMS) return [...current, ...incoming];
  if (current.length < MAX_ITEMS)
    return [...current, { label: folderName, icon: "folder", action: { type: "folder", items: incoming } }];
  return null;
}

/** Compares app names the way src-tauri/src/config.rs does. */
export const appKey = (name?: string) =>
  name?.trim().toLowerCase().replace(/\.exe$/, "").replace(/ 20\d\d$/, "") || undefined;

/** Adds imported app rings, keeping yours where both have one for the same app. */
export function addProfiles(current: Profile[], incoming: Profile[]): Profile[] {
  const taken = (p: Profile) =>
    current.some(
      (q) =>
        (appKey(p.windows) && appKey(p.windows) === appKey(q.windows)) ||
        (appKey(p.mac) && appKey(p.mac) === appKey(q.mac)),
    );
  return [...current, ...incoming.filter((p) => !taken(p))];
}
