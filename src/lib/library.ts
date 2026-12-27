import type { Action, DialKeys, Item, Profile } from "./types.ts";

const item = (label: string, icon: string, action: Action): Item => ({ label, icon, action });
const keys = (label: string, icon: string, combo: string, mac?: string) =>
  item(label, icon, mac ? { type: "keys", keys: combo, mac } : { type: "keys", keys: combo });
const dial = (label: string, icon: string, up: string, down: string, press?: string, mac?: DialKeys) =>
  item(label, icon, { type: "dial", up, down, ...(press && { press }), ...(mac && { mac }) });

const zoom = dial("Zoom", "zoom", "Mod+Equal", "Mod+Minus", "Mod+0");
/** Scroll down to undo and up to redo. Apps disagree on the redo key. */
const history = (redo: "Y" | "Shift+Z") =>
  redo === "Y"
    ? dial("Undo / redo", "undo", "Mod+Y", "Mod+Z", undefined, { up: "Mod+Shift+Z", down: "Mod+Z" })
    : dial("Undo / redo", "undo", "Mod+Shift+Z", "Mod+Z");
const save = keys("Save", "save", "Mod+S");
const find = keys("Find", "search", "Mod+F");
const frames = dial("Frame by frame", "film", "Left", "Right");

/** Ready actions to drag onto a ring. */
export const LIBRARY: Record<string, Item[]> = {
  "Media and sound": [
    item("Play / Pause", "play", { type: "media", command: "play-pause" }),
    item("Next", "next", { type: "media", command: "next" }),
    item("Previous", "previous", { type: "media", command: "previous" }),
    item("Volume", "volume", { type: "volume", step: 2 }),
    item("Mute", "mute", { type: "mute" }),
    item("Mute microphone", "mic-off", { type: "mute-mic" }),
  ],
  Dials: [
    zoom,
    history("Y"),
    dial("Switch tabs", "app", "Ctrl+Shift+Tab", "Ctrl+Tab"),
    dial("Page up / down", "files", "PageUp", "PageDown"),
    dial("Left / right", "next", "Left", "Right"),
  ],
  Editing: [
    keys("Copy", "copy", "Mod+C"),
    keys("Paste", "paste", "Mod+V"),
    keys("Cut", "cut", "Mod+X"),
    keys("Undo", "undo", "Mod+Z"),
    keys("Redo", "redo", "Mod+Y", "Mod+Shift+Z"),
    keys("Select all", "check", "Mod+A"),
    save,
    find,
    item("Type text", "type", { type: "text", text: "Hello!" }),
  ],
  System: [
    keys("Screenshot", "camera", "Win+Shift+S", "Cmd+Shift+5"),
    keys("All windows", "windows", "Win+Tab", "Ctrl+Up"),
    keys("Show desktop", "home", "Win+D", "F11"),
    keys("Close window", "close", "Alt+F4", "Mod+W"),
    keys("Maximize", "maximize", "Win+Up", "Ctrl+Cmd+F"),
    keys("Search", "search", "Win+S", "Mod+Space"),
    item("Lock screen", "lock", { type: "lock" }),
  ],
  "Build your own": [
    item("Open…", "app", { type: "open", windows: "notepad.exe", mac: "TextEdit" }),
    item("Shortcut", "keyboard", { type: "keys", keys: "Mod+C" }),
    item("Custom dial", "dial", { type: "dial", up: "Up", down: "Down" }),
    item("Several steps", "steps", {
      type: "steps",
      steps: [{ type: "keys", keys: "Mod+A" }, { type: "keys", keys: "Mod+C" }],
    }),
    item("Folder", "folder", {
      type: "folder",
      items: [item("Play / Pause", "play", { type: "media", command: "play-pause" })],
    }),
  ],
};

const browser = [
  dial("Switch tabs", "app", "Ctrl+Shift+Tab", "Ctrl+Tab"),
  keys("New tab", "plus", "Mod+T"),
  zoom,
  keys("Reload", "refresh", "Mod+R"),
  keys("Close tab", "close", "Mod+W"),
  keys("Reopen tab", "undo", "Mod+Shift+T"),
  keys("Back", "back", "Alt+Left", "Mod+BracketLeft"),
  find,
];

/** Ready-made rings, using each app's default shortcuts. */
export const APP_RINGS: Profile[] = [
  { name: "Chrome", windows: "chrome.exe", mac: "Google Chrome", items: browser },
  { name: "Edge", windows: "msedge.exe", mac: "Microsoft Edge", items: browser },
  { name: "Firefox", windows: "firefox.exe", mac: "Firefox", items: browser },
  {
    name: "Photoshop", windows: "Photoshop.exe", mac: "Adobe Photoshop",
    items: [
      dial("Brush size", "brush", "BracketRight", "BracketLeft", "B"),
      zoom,
      history("Shift+Z"),
      keys("Eraser", "eraser", "E"),
      keys("Transform", "maximize", "Mod+T"),
      keys("Deselect", "close", "Mod+D"),
      keys("New layer", "windows", "Mod+Shift+N"),
      save,
    ],
  },
  {
    name: "Illustrator", windows: "Illustrator.exe", mac: "Adobe Illustrator",
    items: [
      keys("Select", "pointer", "V"),
      zoom,
      history("Shift+Z"),
      keys("Pen", "pen", "P"),
      keys("Text", "type", "T"),
      keys("Group", "group", "Mod+G"),
      keys("Bring to front", "windows", "Mod+Shift+BracketRight"),
      save,
    ],
  },
  {
    name: "Premiere Pro", windows: "Adobe Premiere Pro.exe", mac: "Adobe Premiere Pro",
    items: [
      keys("Play", "play", "Space"),
      frames,
      dial("Timeline zoom", "zoom", "Equal", "Minus"),
      keys("Cut at playhead", "cut", "Mod+K"),
      keys("Mark in", "back", "I"),
      keys("Mark out", "next", "O"),
      history("Shift+Z"),
      keys("Export", "download", "Mod+M"),
    ],
  },
  {
    name: "Lightroom Classic", windows: "Lightroom.exe", mac: "Adobe Lightroom Classic",
    items: [
      dial("Browse photos", "image", "Left", "Right"),
      keys("Develop", "dial", "D"),
      keys("Grid", "windows", "G"),
      keys("Pick", "check", "P"),
      keys("Reject", "close", "X"),
      keys("Before / after", "refresh", "Backslash"),
      keys("Copy settings", "copy", "Mod+Shift+C"),
      keys("Paste settings", "paste", "Mod+Shift+V"),
    ],
  },
  {
    name: "DaVinci Resolve", windows: "Resolve.exe", mac: "DaVinci Resolve",
    items: [
      keys("Play", "play", "Space"),
      frames,
      keys("Blade", "cut", "B"),
      keys("Select", "pointer", "A"),
      keys("Mark in", "back", "I"),
      keys("Mark out", "next", "O"),
      history("Shift+Z"),
      save,
    ],
  },
  {
    name: "Final Cut Pro", mac: "Final Cut Pro",
    items: [
      keys("Play", "play", "Space"),
      frames,
      dial("Timeline zoom", "zoom", "Mod+Equal", "Mod+Minus", "Shift+Z"),
      keys("Cut at playhead", "cut", "Mod+B"),
      keys("Mark in", "back", "I"),
      keys("Mark out", "next", "O"),
      history("Shift+Z"),
      keys("Select", "pointer", "A"),
    ],
  },
  {
    name: "Figma", windows: "Figma.exe", mac: "Figma",
    items: [
      dial("Zoom", "zoom", "Mod+Equal", "Mod+Minus", "Shift+1"),
      history("Shift+Z"),
      keys("Frame", "crop", "F"),
      keys("Text", "type", "T"),
      keys("Pen", "pen", "P"),
      keys("Auto layout", "windows", "Shift+A"),
      keys("Component", "star", "Mod+Alt+K"),
      keys("Comment", "chat", "C"),
    ],
  },
  {
    name: "Word", windows: "WINWORD.EXE", mac: "Microsoft Word",
    items: [
      history("Y"),
      keys("Bold", "bold", "Mod+B"),
      keys("Italic", "italic", "Mod+I"),
      keys("Underline", "underline", "Mod+U"),
      keys("Copy", "copy", "Mod+C"),
      keys("Paste", "paste", "Mod+V"),
      find,
      save,
    ],
  },
  {
    name: "Excel", windows: "EXCEL.EXE", mac: "Microsoft Excel",
    items: [
      dial("Switch sheets", "files", "Ctrl+PageUp", "Ctrl+PageDown", undefined, { up: "Alt+Left", down: "Alt+Right" }),
      history("Y"),
      keys("Sum", "sum", "Alt+Equal", "Mod+Shift+T"),
      keys("Filter", "filter", "Mod+Shift+L", "Mod+Shift+F"),
      keys("Copy", "copy", "Mod+C"),
      keys("Paste", "paste", "Mod+V"),
      find,
      save,
    ],
  },
  {
    name: "PowerPoint", windows: "POWERPNT.EXE", mac: "Microsoft PowerPoint",
    items: [
      dial("Slides", "files", "PageUp", "PageDown"),
      history("Y"),
      keys("Present", "present", "F5", "Mod+Shift+Enter"),
      keys("Present from here", "play", "Shift+F5", "Mod+Enter"),
      keys("New slide", "plus", "Ctrl+M", "Mod+Shift+N"),
      keys("Duplicate", "copy", "Mod+D"),
      keys("Group", "group", "Mod+G", "Mod+Alt+G"),
      save,
    ],
  },
  {
    name: "Slack", windows: "slack.exe", mac: "Slack",
    items: [
      dial("Channels", "chat", "Alt+Up", "Alt+Down"),
      keys("Jump to", "search", "Mod+K"),
      keys("Unreads", "bell", "Mod+Shift+A"),
      keys("Threads", "files", "Mod+Shift+T"),
      keys("Direct messages", "mail", "Mod+Shift+K"),
      item("Mute microphone", "mic-off", { type: "mute-mic" }),
    ],
  },
  {
    name: "Notion", windows: "Notion.exe", mac: "Notion",
    items: [
      keys("Search", "search", "Mod+P"),
      keys("New page", "plus", "Mod+N"),
      history("Shift+Z"),
      keys("Dark mode", "moon", "Mod+Shift+L"),
      keys("Comment", "chat", "Mod+Shift+M"),
      keys("Back", "back", "Mod+BracketLeft"),
    ],
  },
  {
    name: "Discord", windows: "Discord.exe", mac: "Discord",
    items: [
      keys("Mute", "mic-off", "Mod+Shift+M"),
      keys("Deafen", "headphones", "Mod+Shift+D"),
      dial("Channels", "chat", "Alt+Up", "Alt+Down"),
      dial("Unread channels", "bell", "Alt+Shift+Up", "Alt+Shift+Down"),
      keys("Jump to", "search", "Mod+K"),
      item("Volume", "volume", { type: "volume", step: 2 }),
    ],
  },
  {
    name: "VS Code", windows: "Code.exe", mac: "Code",
    items: [
      keys("Command palette", "zap", "Mod+Shift+P"),
      keys("Go to file", "search", "Mod+P"),
      zoom,
      history("Y"),
      keys("Comment", "code", "Mod+Slash"),
      keys("Format", "check", "Shift+Alt+F"),
      keys("Terminal", "terminal", "Ctrl+Backquote"),
      keys("Find everywhere", "files", "Mod+Shift+F"),
    ],
  },
];
