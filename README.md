# Actions Ring

Press a key and a ring of up to eight actions opens at the pointer. Tauri 2, Rust and Svelte, for Windows and macOS.

- **Tap** the key, then click a bubble. Or **hold** it, point, and let go.
- Turn on **Only show while held** to keep the ring up exactly as long as the key is down. Media bubbles can then be clicked repeatedly.
- Give any app its own ring with **+ Add app**; it is used automatically while that app is in front.
- Scroll over a volume bubble to change the volume; click it to mute.
- Esc, right-click, the middle, or clicking elsewhere goes back or closes.
- Settings are in the tray or menu bar icon.

## Build

Needs Rust and Node 22. `corepack pnpm install` first.

| | |
|---|---|
| Windows, from WSL | `corepack pnpm build:windows` (needs `mingw-w64` and the `x86_64-pc-windows-gnu` Rust target). Ship `actions-ring.exe` and `WebView2Loader.dll` together. |
| macOS, on a Mac | `corepack pnpm build:mac` (needs the Xcode command line tools). |
| Checks | `corepack pnpm check` and `corepack pnpm test` |

On macOS, sending keys needs permission under Privacy & Security > Accessibility.

## Config

One JSON file, the same format that Import and Export use:
`%APPDATA%\dev.actionsring.desktop\config.json` or
`~/Library/Application Support/dev.actionsring.desktop/config.json`.

`Mod` in a shortcut means Ctrl on Windows and Cmd on macOS. See `src-tauri/src/default-config.json` for an example.
