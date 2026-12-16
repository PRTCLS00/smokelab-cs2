# Installing SmokeLab CS2

## From the installer

1. Download `SmokeLab CS2_x.y.z_x64-setup.exe` (or the `.msi`) from the GitHub Actions run
   ("Windows build" workflow, artifact `SmokeLab-CS2-windows`) or from a GitHub release.
2. Run it. It installs for your Windows user only and needs no admin rights.
   WebView2 is already part of Windows 11.
3. Launch **SmokeLab CS2**, drag it to your second monitor, and size it. Position and size are remembered.

Windows SmartScreen may warn that the app is unrecognised, because the installer isn't code-signed yet.
Choose "More info" → "Run anyway".

## Connect it to CS2 (optional)

1. Open **Settings → Game State Integration**.
2. Click **Install config file**. SmokeLab finds your CS2 folder through Steam and writes
   `game/csgo/cfg/gamestate_integration_smokelab.cfg`. If it can't find it, use **Choose CS2 cfg folder…**
   and pick `…\steamapps\common\Counter-Strike Global Offensive\game\csgo\cfg`.
3. Restart CS2. The sidebar shows "CS2 connected" once a match is loaded.
4. Turn the automatic display on or off, and pick CT side too if you want it.

This is the only file SmokeLab writes in your CS2 folder. Delete it to disconnect.

## Hotkeys

Defaults: `Ctrl+Alt+S` show/hide, `Ctrl+Alt+G` open the instant grid for the current map.
Change them in Settings (format `Ctrl+Alt+Shift+Key`, F-keys allowed).

## Where data lives

`%APPDATA%\gg.smokelab.cs2\` holds `smokelab.sqlite` and the `media` folder with your screenshots.
Back up that folder to keep your lineups and progress.

## Build it yourself

Requirements: Node.js 22, Rust stable, and the Tauri prerequisites for Windows (Visual Studio Build Tools with
"Desktop development with C++").

```powershell
npm ci
npx tauri build
```

Installers land in `src-tauri\target\release\bundle\nsis` and `\msi`.
