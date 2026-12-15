# GPlus

**Per-game colour profiles for Windows.** Set up the picture you want for each game, then let Gamma Booster switch it in when that game is focused. When you switch away, your desktop profile comes back.

<p align="center">
  <img src="assets/logo.png" alt="Gamma Booster logo" width="72">
</p>

<p align="center"><strong>Shape the picture on your display, game by game.</strong></p>

[Profile controls](#profiles-that-follow-your-games) · [See it in action](#see-it-in-action) · [How it works](#how-it-works) · [Build](#run-it-or-build-it)

---

## Profiles that follow your games

Gamma Booster lets you tune gamma, brightness, vibrance, and colour filters separately for each game. Add a game by entering its executable name, browsing to it, or selecting a running app. **Auto-switch** applies its profile when the app is focused; **Live preview** lets you try the selected profile from Gamma Booster.

Quick Looks are handy starting points, and every setting can be fine-tuned. Profiles save automatically.

## See it in action

### Profile editor

Set up a game, preview changes, and tune the picture with Quick Looks and individual controls.

![Gamma Booster profile editor showing an Escape from Tarkov profile, Quick Looks, and picture controls](assets/screenshots/profile.png)

### Before and after

The Visualize tab renders the profile into a comparison you can record. Choose the built-in test scene, Tarkov art, or one of your own screenshots; drag the divider or switch to side-by-side. Gamma and NVIDIA vibrance changes aren't captured by typical screen recorders, so the comparison is rendered inside the app. While Visualize is open, the real display stays neutral.

![Before and after comparison in the Visualize tab](assets/screenshots/visualize.png)

### Settings and monitor choices

Choose which monitors receive gamma, brightness, and NVIDIA vibrance. Colour filters—and vibrance on other graphics cards—use a Windows-wide filter and therefore apply to every display. Settings also include tray behavior, launch at sign-in, and performance information.

![Gamma Booster settings showing monitor selection, startup and tray options, and performance details](assets/screenshots/settings.png)

### Quiet in the background

When hidden or minimized, Gamma Booster uses Windows 11 Efficiency mode. On systems with enough CPU threads, it also keeps itself off core 0.

![Windows Task Manager showing Gamma Booster at 0 percent CPU](assets/screenshots/efficiency.png)

## Why this is not a cheat

Gamma Booster changes **how Windows displays the image**. It does not alter the game or its rules. The app identifies the foreground program so it can choose the right profile, then adjusts Windows display gamma, NVIDIA Digital Vibrance (when available), or a Windows colour filter.

It does not inject code into a game, read or write game memory, change game files, automate gameplay or input, reveal hidden game information, or communicate with game servers. The game itself keeps running normally; only the colours on the display change.

## What the controls do

| Control | Effect |
|---|---|
| **Gamma** | Changes the display's tonal curve. `1.00` is neutral; higher settings lift darker tones. |
| **Brightness** | Adjusts brightness through the display gamma ramp. `0` is neutral. |
| **Vibrance** | Changes colour intensity. On NVIDIA, `50` preserves the current driver setting and higher values raise it. Other graphics cards use the Windows colour filter. |
| **Colour filter** | Choose Protan (red-weak), Deutan (green-weak), Tritan (blue-weak), or Mono. **Correct** shifts colour differences to help distinguish them; **Simulate** previews how that vision type sees colour. Severity and strength tune the effect. |

## How it works

Gamma Booster has a small interface and a separate colour-engine thread. Windows wakes the engine when the focused app changes or a setting is edited. The engine checks the app's executable name, picks the matching profile, and applies only changed display settings. It sleeps between updates and periodically reasserts gamma in case a game resets it.

Gamma and brightness use the Windows display gamma ramp. NVIDIA vibrance goes through the NVIDIA driver API. Colour filters use a Windows screen-wide colour matrix. When Gamma Booster exits, it restores the display's original colour settings.

## Run it or build it

A ready-to-run `GammaBooster.exe` is included:

1. Download this repository (or its release package) and extract it.
2. Run `GammaBooster.exe`.
3. Add a game from the left sidebar and set its executable, such as `EscapeFromTarkov.exe`.
4. Choose a Quick Look or adjust the controls. Keep Auto-switch on to activate profiles as you change apps.

To build the app yourself, install Rust with `rustup` and double-click `build.bat`. The script builds a release executable and copies it to `GammaBooster.exe`. Visual Studio Build Tools may be needed if Rust requests them. Without the Windows SDK, the build still works but may omit the embedded icon.

## Tray, monitors, and compatibility

- The close button hides the app in the tray by default, so profiles continue switching. Click the tray icon to reopen it; choose **Exit** in the tray menu to quit and restore the original colours.
- **Settings → Monitors** controls which displays receive gamma, brightness, and NVIDIA vibrance.
- Colour filters and non-NVIDIA vibrance are applied by Windows across all displays.
- Gamma and brightness are unavailable while Windows HDR is enabled. Exclusive fullscreen games may bypass Windows colour filters.
- If Windows limits the gamma range, `Unlock-Wider-Gamma-Range.reg` can widen it. Applying the registry file requires administrator approval and a restart.
- Turn off Windows' own **Accessibility → Colour filters** if you do not want them to stack.

## Project files

| Path | What it is |
|---|---|
| `src/` | Rust application, colour engine, Windows integration, and image preview |
| `assets/` | App icon, logo, Tarkov artwork, and README screenshots |
| `vendor/` | Patched `eframe` source; see `vendor/PATCHES.md` for details |
| `build.bat` | Release build script |
| `Unlock-Wider-Gamma-Range.reg` | Optional Windows gamma-range setting |

Settings are saved as `%AppData%\GameColorProfiles\profiles.json` (with migration support for earlier `profiles.xml` settings).

---

*Made for a better-looking game and a more comfortable picture.*
