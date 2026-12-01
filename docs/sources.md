# Sources: what VIsta takes from which emulator

VIsta is El1xr + VIctory + whatever else is best, measured on the target PC: an RTX 3080
10 GB, Ryzen 7 5800X, 32 GB of RAM. **Goal: Grand Theft Auto VI at Series X settings, 30 fps.**
Each part taken is measured there (a run log is written for every run) and stays only if it
helps.

## What stands between us and the goal (survey of 1 December 2026)

Every public emulator in this family runs a **copy loop**: each frame, the game's changed
memory is copied to the graphics card by one thread that prepares and submits the frame's
work. That thread is the limit everywhere it is measured:

| Emulator | PC | Open world, rendered | What limits it |
|---|---|---|---|
| VIctory-subband (our VI-BR base) | 3080, 5800X, 32 GB | 9 to 16 fps, Series S | preparing 50 to 85 ms a frame; the card works 2 ms |
| Mandy (Leonida continued) | 4060 Ti 16 GB, Ryzen 5 7600X, 32 GB | 16 to 18 fps, Series X | the card ~56 ms and the handing thread ~56 ms |
| AnyXboxX (El1xr's parent) | 4070 SUPER, i7-13700KF | about 24 fps median, Series X at 1080p (the game renders 1280x720 inside); 30 in scenes up to ~4,000 draws | the copy loop ("unified memory emulation" in progress) |
| ScarlettPort (rebased on VIctory-NVIDIA) | RTX 3060 12 GB, Ryzen 5 5600X, 32 GB | 16 to 17 standing, 11 to 13 walking, Series S; 29 to 32 shown with FSR 3 | one thread preparing the frame |
| El1xr | 5090, 9950X3D, 64 GB | about 24 fps, 1440p | preparing 15.7 to 21.2 ms; the game's own passes 22.8 ms |
| Foxhound | 4070 SUPER | 16 to 21 fps in heavy scenes | one thread copying changed buffers, 17 to 25 ms at 8,000 draws |
| Kelvaroq | 5080 | ~10 fps prologue at 4K (public build) | the copy loop: ~140 ms an open-world frame where the card needs 22 ms |

Kelvaroq measured the floor: with nothing drawn the game's own code holds 30 fps, and with
its data in video memory the card needs 22 ms for an open-world frame. Its memory layer
that ends the loop (copied memory per frame from over 100 MB to under 8 MB in early scenes)
is in testing and **not public**.

So:
- **30 rendered fps at Series X needs the copy loop gone** (game memory where the card
  reads it, or copied far less). No public code does that yet. It is VIsta's main work.
- **30 shown fps comes sooner**: about 15 to 20 rendered with FSR 3 frame generation (RTX 30
  cards cannot use DLSS frame generation). VIsta has FSR 3 frame generation from El1xr
  (`VICTORY_FRAME_GEN=fsr`, AMD's signed DLLs from `VICTORY_FSR_FG_DIR`).

## Taken

| Part | From | Where | What it measured |
|---|---|---|---|
| The engine: loader, runtime, D3D12 back end, shader recompiler | Marvisak/VIctory and its forks, via El1xr's Neptune (VIctory Edit.) 2026-11-25c base | the whole tree | |
| El1xr's CPU, loading and stability work, in-game menu (F9), overlay (F10), trainer (F8), settings registry, DualSense over HID, borderless window, FSR 3 / DLSS frame generation | kylepelham/El1xr at 3d2e53a | the whole tree | theirs: 24 fps open world at 1440p, preparing 15.7 to 21.2 ms (5090, 9950X3D) |
| El1xr's tuned switch set and low-memory set, applied by the engine | El1xr's `lancer_victory.ps1` | `apps/victory/src/profile.rs`, `el1xr/` | dry run here: 246 switches, low-memory on |
| Run log files | VIctory-subband | `crates/victory-core/src/logging.rs` | |
| DualShock 4 on El1xr's HID reader | VIctory-subband | `gameinput/dualsense.rs` | |
| F11 borderless toggle, through El1xr's live window mode | VIctory-subband (idea) | `lifecycle.rs`, `window_mode.rs` | |
| Write faults beside a closing guard walk (`VICTORY_FAULT_UNLOCKED=1`, which El1xr has but leaves off) | trustno1-coder/VIctory-NVIDIA, carried by VIctory-Neo | profile | Neo: the title's fault time 17 to 3 ms a frame |
| Copy-loop helper threads at half the logical processors (`VICTORY_WIDE_THREADS`: 8 on a 5800X, El1xr's 16 is half its 9950X3D) | measured reasoning from El1xr's and Neo's notes | profile | not measured here yet |
| AMD's FSR 3 DLLs looked for in `%LOCALAPPDATA%/VIsta/fsr`, a folder runner rebuilds keep | VIsta | profile | |
| **Series X: DLSS Quality by default** (`VICTORY_UPSCALE=dlss`, `VICTORY_UPSCALE_QUALITY=quality`: 1706x960 for 2560x1440) | measured here | profile | baseline run, 1 December, Series X at the full 2560x1440: 9 to 19 fps (median 14.4), preparing 18 to 24 ms (VI-BR: 50 to 85), the card 68 to 84 % busy and full (8,977 MB against a line of 8,595), textures refused |
| **Textures actively downscaled**: no level of more than 64 tiles (4 MiB) on the card from the first frame (`VICTORY_TEXTURE_MAX_TILES=64`, new in VIsta: the 4096x4096 tops of the largest textures go, they show from 2048), and El1xr's shrink near the line on top (`VICTORY_TEXTURE_SHRINK=1`, from WalkEmDownTony223/VIctory-NVIDIA-8GB) | VIsta + El1xr | `tiles/shrink.rs`, `tiles.rs`, profile | run of 1 December with DLSS Quality: 96 refusals, 19,547 textures waiting (7,972 MB in use + 1,186 MB kept against a line of 8,474) |
| **Card copies of title memory halved** (`VICTORY_CARD_WINDOWS_MB=768`, `VICTORY_CARD_BUFFERS_MB=768`; El1xr's set: 1,536 each, for a 32 GB card) | measured here | profile | runs of 1 December: 2,372 MB of card copies while textures were refused 547 times (Series S, 94 % of the budget) and 452 (Series X, 106 %); the texture caps reach only textures with levels on demand (1,626, 333 MB), not the other 23,632 host textures (3,599 MB) |
| **Every large texture made level by level** (`VICTORY_LEVELS_ALL=1`, new in VIsta): the texture caps reach all of them, so a full card shows them smaller instead of refusing them ("crummy, but everything shows") | VIsta | `tiles.rs`, `resource.rs`, profile | before: 1,626 such textures (333 MB) and 23,632 made whole (3,599 MB), refused 479 to 547 times a run; the halved card copies (above) cost fps, Series X 11.4 to 4.8, kept as the owner's choice while textures come right |
| **Series S system**: a 1920x1080 output (the title's FidelityFX takes no more: ScarlettPort #635) and the ray-tracing skinning passes left out (`VICTORY_SKIP_RT_SKIN=1`), on `--console series-s` or `VICTORY_CONSOLE=series-s` | VIsta, from ScarlettPort's measurements | profile | ScarlettPort, Series S on an RTX 3060: about 60 % more frames from the skip; not measured here yet |

## Next, in order

0. **Downscale the host textures the caps do not reach** (23,632 of them, 3.6 GB at Series S):
   VI-BR's `VICTORY_TEXTURE_MIP_DROP` (Marvisak/VIctory PR 2146, antikohza; about 460 lines
   over texture creation, copies, views and copy-back) creates their copies without the top
   level. El1xr has neither of its foundations (`base_level`, `held_only`): a port, if the
   halved card copies do not make room enough.

1. **Measure El1xr's base here** at Series X with frame generation off, then on (FSR 3: AMD's
   signed DLLs from FidelityFX SDK 2.1.0 are in `%LOCALAPPDATA%/VIsta/fsr`, signatures checked).
   Then, if the card limits at Series X, AnyXboxX's choice: a 1920x1080 output, which has the
   game render 1280x720 inside (the menu's resolution, `VICTORY_RESOLUTION`).
2. **Lazy readback** (AnyXboxX `VICTORY_LAZY_BACK`, from JMAN730/victory PR 802 and
   fever308): what the card wrote is copied back into a title page only when the CPU touches
   it, and unread page versions are kept on the device. The copy loop's other half (8 to 10 ms
   a frame of copying back in the VI-BR logs here). About 1,450 lines over the guards, the
   relay, `inplace` and file I/O, opt-in even there. **Mapped on 1 December:** it stands on a
   permanent side view of title memory (`inplace::beside`, a second mapping of the same pages
   written through while the title's view is guarded), which El1xr does not have (AnyXboxX took
   it from Vice-Tay; VI-BR has it for `VICTORY_STORE_BESIDE`), and on six more helpers El1xr
   lacks (`beside_for_pager`, `views_of_section_all`, `sections_in`, `readable_view`,
   `left_alone`, `ensure_handler`); El1xr's guards are sharded where AnyXboxX's are one lock.
   So the port is the side view first, then the readback: likely over 3,000 lines in the
   protection and fault code, testable only in game. Not started; its own project after a
   baseline run.
3. ~~Indexed heap buffer spans~~ (Mandy, `LEONIDA_INDEX_HEAP_SPANS`): not needed. El1xr's
   heap pass already looks only at changed slots (`VICTORY_HEAP_PASS_DIRTY`), spreads and caps
   its safety net and runs on 4 threads.
4. **The game's dynamic resolution floor** (Mandy, `LEONIDA_RENDER_SCALE_MIN`): the card's
   share down where the card limits.
5. **CPU fixes from VIctory-NVIDIA and VIctory-Neo**: write faults beside the walk and the
   helper threads by the processor count are in (above). Neo's list-thread items do not
   apply: El1xr does not record lists on threads of its own (no thin lists).
6. **The copy loop**: game memory the card reads in place, or copied far less (the work
   Kelvaroq describes). Large; the way to 30 rendered fps.
7. **Stand-in pipelines** while the real one builds (XSEmu Core, `pso_async.rs`), so draws
   are not dropped in new places.
8. **Lua mods and a trainer menu** (Mandy), for the mods to come.

## Looked at, not taken yet

- **ScarlettPort** (ZigZagBoi1/ScarlettPort, GPL-3.0 engine): its 60 % gain on Series S is
  leaving out the ray-tracing skinning passes. El1xr keeps them on at Series X on purpose
  (left out, a GPU hang at world entry); `VICTORY_SKIP_RT_SKIN=1` is there for Series S. Its
  upscaler buffer in card memory (55 to 70 ms to 0.1 ms a frame) was its pre-rebase engine's;
  El1xr's line keeps title buffers of 1 MiB to 1,024 MB in card memory already.
- **AnyXboxX** (LooperSalty/AnyXboxX): El1xr's parent, last changed 28 November; El1xr has
  moved past it except for lazy readback (above).

- **XSEmu Core** (zortos293/XSEmu): now VIctory-NVIDIA with XSEmu's work on top; its fix of a
  freeze about 80 s into a run is in its Core. Checked against El1xr when it matters.
- **Kelvaroq** (stellarr-studio/kelvaroq): the memory layer that matters is not public.
- **VIctory-subband** (our VI-BR-PORT base, the `vi-br-base` branch): Series S profile,
  violet-leftover light fix, pre-cache. El1xr has its own lighting fixes.
