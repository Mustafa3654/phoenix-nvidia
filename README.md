<p align="center"><img src="docs/phoenix-logo.png" alt="Phoenix" width="220"></p>

# Phoenix

**Phoenix runs an Xbox Series X|S game on a Windows PC with an NVIDIA card.** The game's own code runs
natively; Phoenix stands in for the console's system and graphics. It is tuned for mid-range PCs with
8 GB of video memory.

Made by [Mustafa3654](https://github.com/Mustafa3654), as a modified version of earlier open-source work
([credits](CREDITS.md)). What is new is in [CHANGES.md](CHANGES.md).

> **Bring your own game.** This repository contains no game files, code or assets. You need a game you own,
> dumped by you from your own console. We don't say where to get games. Phoenix is not affiliated with or
> endorsed by Microsoft, NVIDIA, or any game's developer or publisher.

## Where it stands

It is an early, experimental project. One game runs so far, missions included, and it is playable but slow.

| Played on an RTX 5060 8 GB, i5-14400F, 24 GB RAM | Real FPS, typical | Lowest |
|---|---|---|
| **Phoenix, Series S, 1080p, 25 minutes** | **14.0** (about 61 shown with frame generation) | 9.8 |
| Before the rename, Series S, 1080p, 90 minutes | 13.0 | 6.8 |
| Before the rename, Series X, 1440p, 81 minutes | 11.0 | 0.6 |

Those are from the logs of real plays on 2026-12-04, one reading every 5 seconds. None of them crashed. Other PCs
will differ.

<p align="center">
  <img src="docs/phoenix-f1.png" alt="The F1 settings menu" width="600">
  <img src="docs/phoenix-f3.png" alt="The F3 panel during a play" width="158">
</p>

The settings menu (F1), and the stats panel (F3) during that play.

**Known problems**
- Memory use grows during a long play. With 24 GB of RAM, restart the game if it starts to stutter.
- Some textures load late, or not at all, when the card's memory is full.

## What you need

- Windows 10 or 11 and an NVIDIA GeForce RTX card with a recent driver
- 32 GB of RAM is recommended; 24 GB works, with the problem above
- Your own dump of the game, with `game_scarlett_master.exe` in it

**Frame generation** shows extra frames between the real ones. What you get depends on your card:

| Your card | Frame generation |
|---|---|
| RTX 50 | NVIDIA DLSS, up to 6x |
| RTX 40 | NVIDIA DLSS, 2x |
| RTX 20 and 30 | AMD FSR 3, 2x. The first start offers to download AMD's files. |

Phoenix picks the right one by itself. It has only been tested on an RTX 5060 so far.

## How to play

1. Download `phoenix-v….zip` from the [latest release](https://github.com/Mustafa3654/phoenix-nvidia/releases/latest)
   and unpack it. Windows may say the publisher is unknown, because the program is not signed.
2. Drag your game's folder onto `Play-Phoenix.cmd`.
3. Say yes when it offers NVIDIA's DLSS files (about 70 MB, from NVIDIA).

**The first start can take about 40 minutes**, because every shader is built once. Later starts take one to
two minutes.

Your settings, keys, saves and logs are in `%LOCALAPPDATA%\Phoenix`.

| Key | Opens |
|---|---|
| F1 | The settings |
| F2, F3 | Performance panels |

**Not fast enough?** In F1 > Graphics, keep Console Mode on Series S, and set World Detail to Light (20-28% more FPS in our test, with less detail far away). It made the biggest difference in our tests. What
settings cost is explained in [the reference](docs/reference.md#the-f1-menu-every-setting-explained).

## Default keys

| | On foot | Driving |
|---|---|---|
| Move or drive | W A S D | W A S D |
| Aim, shoot | Right mouse, left mouse | Right mouse, left mouse |
| Xbox A | Space or Enter | Space or Enter |
| Xbox B | Ctrl or Backspace | Ctrl |
| Xbox X | R | R |
| Xbox Y | E | F |
| Left, right bumper | Tab, Q | Tab, Q |
| Left stick click | Shift | E |
| Right stick click | C or middle mouse | C |
| Map, pause | M, Esc or P | M, Esc or P |

An Xbox or PlayStation controller works too. To change the keys, edit `bindings.ini` and `bindings-driving.ini`
in `%LOCALAPPDATA%\Phoenix` while the game is closed.

## Build it yourself

You need [Rust](https://rustup.rs) and Microsoft's C++ build tools. It takes about 7 minutes:

```powershell
cargo build --release --locked -p phoenix
```

Then double-click `Get-NVIDIA-DLSS.cmd` once, and start the game with `Play-Phoenix.cmd` as above. The other
`.cmd` files are older launchers.

## Documents

| File | What is in it |
|---|---|
| [CHANGES.md](CHANGES.md) | What is new in Phoenix |
| [HANDOFF.md](HANDOFF.md) | Where the work stands, what was measured, what was tried |
| [AGENTS.md](AGENTS.md) | Rules and technical overview, for people and coding agents |
| [docs/reference.md](docs/reference.md) | Every setting and switch |
| [docs/troubleshooting.md](docs/troubleshooting.md) | Known errors and what to do |
| [CONTRIBUTING.md](CONTRIBUTING.md) | How to report a problem or send a change |

## License

[GPL-3.0-or-later](LICENSE). Two older parts need a note:

- `crates/phoenix-formats/src/bcpack-tables.bin` is not covered by the license
  ([why it is here](docs/asset-policy.md#the-one-exception)).
- `crates/phoenix-loader/src/console_insn.rs` and `console_insn_decode.rs` follow code that is GPL-2.0-only, which
  does not combine with GPL-3.0. They are to be replaced or removed.

NVIDIA's DLSS files are NVIDIA's. They are downloaded from NVIDIA and are not part of this repository.

Much of this code was written with AI coding agents.
