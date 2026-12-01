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

## Next, in order

1. **Measure El1xr's base here** at Series X with frame generation off, then on (FSR 3).
2. **Indexed heap buffer spans** (Mandy, `LEONIDA_INDEX_HEAP_SPANS`): 1.6 ms off the median
   frame on an RTX 4060 Ti, about 5 ms walking on an RX 6800.
3. **The game's dynamic resolution floor** (Mandy, `LEONIDA_RENDER_SCALE_MIN`): the card's
   share down where the card limits.
4. **CPU fixes from VIctory-NVIDIA and VIctory-Neo** where El1xr lacks them: write faults
   that ask about one page (`VICTORY_FAULT_UNLOCKED`), a release queue per list thread, list
   threads by the processor count. Each checked against what El1xr already does.
5. **The copy loop**: game memory the card reads in place, or copied far less (the work
   Kelvaroq describes). Large; the way to 30 rendered fps.
6. **Stand-in pipelines** while the real one builds (XSEmu Core, `pso_async.rs`), so draws
   are not dropped in new places.
7. **Lua mods and a trainer menu** (Mandy), for the mods to come.

## Looked at, not taken yet

- **XSEmu Core** (zortos293/XSEmu): now VIctory-NVIDIA with XSEmu's work on top; its fix of a
  freeze about 80 s into a run is in its Core. Checked against El1xr when it matters.
- **Kelvaroq** (stellarr-studio/kelvaroq): the memory layer that matters is not public.
- **VIctory-subband** (our VI-BR-PORT base, the `vi-br-base` branch): Series S profile,
  violet-leftover light fix, pre-cache. El1xr has its own lighting fixes.
