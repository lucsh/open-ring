// Mirrors src-tauri/src/config.rs.
export type MediaCommand = "play-pause" | "next" | "previous";

export type Action =
  | { type: "media"; command: MediaCommand }
  | { type: "volume"; step: number }
  | { type: "mute" }
  | { type: "keys"; keys: string; mac?: string }
  | { type: "open"; windows?: string; mac?: string }
  | { type: "folder"; items: Item[] };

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

const appKey = (name?: string) => name?.trim().toLowerCase().replace(/\.exe$/, "") || undefined;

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
