# What is new in Phoenix

Phoenix is a modified version of earlier open-source work, first changed on 2026-12-04 ([credits](CREDITS.md)).

## New switches (2026-12-04)

All are off unless set. `Play-Phoenix.cmd` sets the ones marked with a star.

| Switch | What it does | Code |
|---|---|---|
| `PHOENIX_STEP_CAP_MS=125` * | Below 15 frames a second the game ran in slow motion. This lets one frame move game time further, so it runs at normal speed down to 8. Physics steps get longer too. | `phoenix-loader/src/step_cap.rs` |
| `PHOENIX_BINDINGS_DRIVING=<file>` * | A second set of keys that counts only while driving. | `phoenix-hle/src/modules/mnk.rs`, `gameinput.rs` |
| `PHOENIX_WINDOW_TITLE=<text>` * | The name in the game window's border. | `phoenix-gpu/src/host.rs` |
| `PHOENIX_TEXTURE_SWAP=<folder>` | Shows your own picture in place of a texture, matched by its size and hash. | `phoenix-gpu/src/texture.rs` |
| `PHOENIX_LOD_SCALE`, `PHOENIX_SMALL_CULL`, `PHOENIX_VEHICLE_LOD_BIAS`, `PHOENIX_SHADOW_CASCADES`, `PHOENIX_LOW_SHADOWS` and more (2026-12-05) | The game's own detail settings at load: how far detailed models are drawn, small objects, vehicles, shadows, fog, trees and grass. F1 > Graphics > World Detail > Light turns on the measured set: 20-28% more FPS on an RTX 5060, detail ending nearer. From [JustCity](https://github.com/JustNowaa/JustCity). | `phoenix-loader/src/detail.rs` |
| `PHOENIX_AMBIENT_FLOOR=<light>` | A least light everywhere. **Leave it off:** at 3 it made nights and rooms look flat. | `phoenix-gpu/src/ambient.rs` |

With `PHOENIX_BINDINGS_ONLY=1` the mouse's side buttons now press what the key file gives
them, and so does the wheel while aiming on foot.

## New in F1: the DETAIL page (2026-12-06)

The game's own graphics settings, each on its own (68 rows: shadows, light, distances, textures, water), 55 of
them changing while you play. Every row starts at GAME'S OWN. Switches `PHOENIX_GAME_*`; code
`phoenix-loader/src/game_settings.rs`, places from [larp](https://github.com/gamingwithhomie/larp).

## New in the F3 panel (2026-12-06)

- **1% / 0.1% LOW:** the frame rate of the slowest 1% and 0.1% of the last 1,000 frames, which an average hides.
- **FREEZES:** how many frames took a quarter of a second or more since the world was drawn, and the longest. Each
  one is also a `freeze:` line in the log. Code: `phoenix-gpu/src/host/lows.rs`.

## Changed (2026-12-04)

- The name Phoenix, with its own logo and icon.
- The F1 menu is new: five sections (Graphics, Speed, Lighting, Screen, Tools) down the left side, only the settings
  a player has a use for, and plainer names. The others, Controls and the key bindings among them, still work from
  `phoenix-settings.txt` and the `bindings` files. The F3 panel and the shader window have the same colours.
- The check for a newer version asks Phoenix's releases.
- New: `Play-Phoenix.cmd`, `scripts/play-phoenix.ps1`, `scripts/build-release.ps1`, `controls/`,
  `tools/make_logo.py`, and the documents in the main folder.
