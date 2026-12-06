# Handoff

Where the work stands, for the next person or coding agent. Read [AGENTS.md](AGENTS.md) first.

**Updated:** 2026-12-06

## Goal

More real frames a second and a steady, good-looking picture on a mid-range PC, without new hardware. Frames
made by frame generation do not count.

**Test PC:** RTX 5060 8 GB, i5-14400F (16 threads), 24 GB DDR4-2667, Windows 11, a 1080p 60 Hz screen, Resizable BAR on.

**Best settings so far:** Series S, the scene drawn at 1280x720, DLSS Quality to 1920x1080, frame generation 6x
(shows about 4x on a 60 Hz screen), ray tracing off, water light off.

## Measurements

**Real plays** (readings every 5 seconds):

| Profile | Length | Typical FPS | Lowest | Time under 8 FPS | Waiting for the card, per frame |
|---|---|---|---|---|---|
| Series X, 1440p | 81 min | 11.0 | 0.6 | 4.5% | 22 ms |
| Series X, 1440p | 43 min | 11.0 | 1.4 | 3.9% | 19 ms |
| Series S, 1080p | 31 min | 14.1 | 9.2 | 0% | 1 ms |
| Series S, 1080p, full textures | 90 min | 13.0 | 6.8 | 0.1% | 2 ms |
| **Series S, 1080p, full textures, as Phoenix** | 25 min | **14.0** | **9.8** | **0%** | **1 ms** |

**Same save, standing still,** 80 seconds each (the idle camera moves, so the views differ):

| Profile | Real FPS |
|---|---|
| Series X, DLSS Quality | 13.5 and 13.6 |
| Series X, DLSS Performance | 13.9 and 16.1 |
| Series S, DLSS Quality | 18.8 (one run) |

**Where a frame goes** (the Series S play: about 71 ms a frame, 5,500 draws; medians, and some parts overlap):

- The thread that sends the work to the card is busy for about 57 ms: copies in the card's memory 14.6, refreshes
  10.8, waiting for the submission lock 7.2, asking which memory the game wrote 5.9, copies and fills 4.6, sending 3.2.
- The card is about 82% busy. Both sides are close to their limit, so a gain on one alone will be small.

## Open problems

1. **Memory grows.** From 22 to 27 GB in the 31-minute play, on a 24 GB PC. The card was slightly over its budget
   (7.1 of 6.5 GB), and about 6,500 textures were waiting to load. The cause is not known.
2. **Missing water.** Near the end of the 81-minute play, a whole area of water was gone. It was back after a
   restart. Most likely its data never loaded because memory was full. Not proven.
3. **Nights and rooms** looked flat with `PHOENIX_AMBIENT_FLOOR=3`. It is off now, but nobody has confirmed how they
   look without it.
4. **The GPL-2.0-only code** in `crates/phoenix-loader/src/console_insn.rs` and `console_insn_decode.rs` should be
   replaced (see the license section of the [README](README.md#license)).

5. **One page of game memory missing.** On some starts the log says, for the whole play, that shaders touched one page
   that had no copy (`title memory by address`). Seen in Phoenix's first play and twice in the old VIctory build. The
   picture looked right.

## Tried without a gain

- `PHOENIX_RAM_TRIM=soft`: freed about 220 MB once and kept a thread busy.
- Half-size textures: no clear memory gain, in different scenes.
- On the older VIctory-based build, not tried again here: splitting submissions, building pipelines ahead, skipping
  or merging refreshes, lower limits for the game's draw lists, a smaller title memory budget, the graphics driver.

## Worth trying next

- DLSS Balanced or Performance on Series S.
- A fixed driving route, so that driving can be compared between versions.
- Finding what keeps growing in memory: the log's `memory now:` lines, and `PHOENIX_PROCESS_MEMORY=1`.

## Good to know

- **NVIDIA's driver keeps built shaders by the program's name and place.** A build in a new folder starts with
  about 40 minutes of shader building. Copy a new `phoenix.exe` over the one you already play with.
- `scripts/build-release.ps1 -Version v2026.12.04.01` makes the release zip in `dist`. It hides the PC's folder names
  and publishes nothing.
- Series X cannot show less than 1440p: the game stops at start.
- Log names use UTC. The line `fps, ... ms/frame` comes about every 5 seconds and has most of the numbers above.
- F1's settings are applied over the launcher's at every start. `--set NAME=VALUE` wins over both.
- Performance changes a lot with the number of draws. Compare scenes with about the same number.

## Log

Newest first.

- **2026-12-06:** F1 > DETAIL: the game's own graphics settings, 68 rows, 55 live
  (`crates/phoenix-loader/src/game_settings.rs`, hooks on the game's settings apply and its update's condition;
  places from larp). Tests pass. In the game
  (copy of the saves) the game took every value at its first apply; 15 lower values (shadows, light, fog,
  reflections, water, lod 0.5): 15.2 and 15.1 fps against 15.3 and 15.7, draws not fewer (the views drifted). No
  gain measured. Live changes not yet tried in a play.
- **2026-12-06:** F3 shows **1% / 0.1% LOW** and **FREEZES** (frames of 250 ms or more after the world is drawn, with
  the longest; each one is a `phoenix_gpu::lows` line in the log). `crates/phoenix-gpu/src/host/lows.rs`, fed by the
  frame meter. Only shows numbers. Not yet seen in a play.
- **2026-12-06:** F1 > Graphics > World Detail. LIGHT turns on the game's own lower detail settings at load
  (`crates/phoenix-loader/src/detail.rs`, from JustCity): 15.7 to 20.1 and 16.4 to 19.6 fps in the same view, draws down by
  a third. Default FULL. Not yet tested in a long play.
- **2026-12-04:** First play as Phoenix: 25 minutes, a mission finished, no crash, a normal end. The first start took 7
  minutes.
- **2026-12-04:** A new F1 menu, F3 panel and shader window in Phoenix's own style. What is shown where is in `page_of`
  (`crates/phoenix-gpu/src/host/menu.rs`), the colours are in `font.rs`. `menu_pictures` and `panel_pictures` (ignored
  tests) draw them to files.
- **2026-12-04:** Phoenix started, with the changes in [CHANGES.md](CHANGES.md). Automatic
  tests pass, except two of the shader translator's that failed before it too
  (`sampled_marks_restore_early_depth_only_when_safe_in_pixel_shaders` and
  `lds_shared_atomic_add_producer_executes_wave32_on_hardware`, on an RTX 5060). `legacy_mul_forms_are_exact` was
  stopped after 10 minutes: it tries every float.
