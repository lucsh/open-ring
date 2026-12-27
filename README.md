# Open Ring

Press a key and a ring of up to eight actions opens at your pointer. For Windows and macOS.

![Three rings: one for media, one for Photoshop and one for VS Code](docs/hero.png)

## What it does

- **Tap** the key, then click a bubble. Or **hold** it, point, and let go.
- Turn on **Only show while held** to keep the ring up exactly as long as the key is down. Media bubbles can then be clicked repeatedly.
- Give any app its own ring with **+ Add app**; it is used automatically while that app is in front.
- Dials: point at a bubble and scroll. Volume is built in (click to mute); custom dials press one shortcut per step up and another per step down.
- Several steps: shortcuts, typed text, apps and waits, run in order from one click.
- Drag ready-made actions onto the ring, or start from a ready-made ring for apps such as Photoshop, Excel or VS Code.
- Esc, right-click, the middle, or clicking elsewhere goes back or closes.
- Settings are in the tray or menu bar icon, where you can also import and export your setup to share it.

| Drag actions onto your ring | Run several steps from one click |
|---|---|
| ![Settings with the list of ready-made actions](docs/settings.png) | ![A bubble that opens a website, waits, then plays music](docs/steps.png) |

## Install

Get the Windows or Mac installer from the [releases page](https://github.com/lucsh/open-ring/releases). The notes there explain the security warnings.

To publish a new version, change the version in `package.json`, `src-tauri/tauri.conf.json` and `src-tauri/Cargo.toml`, commit, then push a matching tag such as `v0.2.0`.

## Build

Built with Tauri 2, Rust and Svelte.

Needs Rust and Node 22. `corepack pnpm install` first.

| | |
|---|---|
| Windows, from WSL | `corepack pnpm build:windows` (needs `mingw-w64` and the `x86_64-pc-windows-gnu` Rust target). Ship `open-ring.exe` and `WebView2Loader.dll` together. |
| macOS, on a Mac | `corepack pnpm build:mac` (needs the Xcode command line tools). |
| Checks | `corepack pnpm check` and `corepack pnpm test`. After editing `src/lib/library.ts`, run the tests once with `UPDATE=1`. |

On macOS, sending keys needs permission under Privacy & Security > Accessibility.

## Config

One JSON file, the same format that Import and Export use:
`%APPDATA%\dev.openring.desktop\config.json` or
`~/Library/Application Support/dev.openring.desktop/config.json`.

`Mod` in a shortcut means Ctrl on Windows and Cmd on macOS. See `src-tauri/src/default-config.json` for an example.

## License

[MIT](LICENSE)
