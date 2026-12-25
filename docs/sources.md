# Sources: what VIsta takes from which emulator

VIsta is El1xr + VIctory + whatever else is best, measured on the target PC: an RTX 3080
10 GB, Ryzen 7 5800X, 32 GB of RAM. **Goal: Grand Theft Auto VI at Series X settings, 30 fps.**
Each part taken is measured there (a run log is written for every run) and stays only if it
helps.

## Repository check (6 December 2026)

Every GitHub repository named in this file, El1xr's THIRD_PARTY.md and the README (97),
asked of GitHub's API: 54 up, 25 blocked for legal reasons (the Take-Two DMCA wave), 18
deleted or made private. Names are as the API takes them (lower case).

- **All eight of the survey's forks are up**: tolimanl/victory-hydra, crbns/victory-tapin,
  giangero1/victory-rtx3070-8gb, gonzamen/victory-nvidia-8gb, skornuta/victory-memory-stack,
  kylepelham/el1xr, kitty-core/kitty6, lobomfz/victory-xmem. El1xr has no commit since 1 December.
- **cosmicdevsd/VIctory (this project's first fork) is blocked (451)** and gone from the account's
  list; cosmicdevsd/VIsta and cosmicdevsd/VIctory-subband are up. Full bundles of VIsta and
  VIctory (every branch) are kept outside the repositories in `C:/VIctor/backups`.
- TrustNo1-Coder's new runner Darner (Codeberg, account made 1 December) is 404 there, the
  account showing no repositories; XSEmu's install of it failed on 3 December.
- Blocked (451): biskwit/victory-reloaded, brcly/tuxbox, dexnom/victory, fayberr/victory-united, fxceless/victory-fork, halfwave50/victory-macos-halfwave50, jman730/victory, joshuudev/victory-amd, loopersalty/anyxboxx, loopersalty/victory, marvisak/victory, myokex/victory-amd, pastiijay/klbf-lab, projectleonida/mandy, r0y00/xbox2windows, realblastex/flamingo, reddxd-byte/shakirared-dt, soldsawn/victory-nvidia-8gb, stellarr-studio/kelvaroq, taynangt/vice-tay, trustno1-coder/victory-nvidia, voidopcode/vilocity, xavifortes/victory-rdna, xcl-dev/xcl, xeltax/vicky.
- Deleted or private (404): anoyarou/victory-rdna4-linux, avatarmanz/victory-7900xtx, belobug/victory-belobug-amd, cubeb/paradise-fork, dolberthi/neptune-dolberth-nvidia-8gb, doubleghosty/cool_fox, itsnotrexed/leonida, kyles98/victory-neo, naixue2233/yuk1, peppacodes/playablegames-peppa, pomxark/victory-pc-opt, readmet3xt-lab/foxhound, skornuta/victory-fork, thatrecompdev/five-star-recomp, thesmurphilicious/victorious-foxwoodhound-lite, uiliannn/vitoriabr, zm0kiemedia/neptune_vi, zslayerhq/victory-world-runtime.

## Runners installed in XSEmu (6 December 2026)

- **SandBar** (SandBar-developer/VIctory-SandBar, GPL, up; v0.3.1 installed, v0.3.2 out 5 December):
  the continuation of trustno1's VIctory-NVIDIA. Its memory model puts the title's memory in the
  card's memory through resizable BAR (D3D12 GPU upload heaps; Windows 11 24H2+, RTX 30+), with
  heap hooks (descriptor heap never read back: 35 ms to 1.3 ms), no guards (22 ms to 0.1 ms of the
  title's waits), submit frames, land in place, pool mirror. Measured by its author on an RTX 3080
  10 GB: Series S 1280x720 26.0 fps at ~5,500 draws, card ~87 % busy; Series X DLSS Quality 1440p
  23-24 fps. None of its switches (`VICTORY_MEMORY_MODEL`, `_CARD_POOLS`, `_HEAP_HOOKS`,
  `_NO_GUARDS`, `_SUBMIT_FRAMES`, `_POOL_MIRROR` ...) is in VIsta. **This PC's resizable BAR is
  off** (BAR1 256 MiB of a 10,240 MiB card): its card pools need it on.
- **larp** (2026.12.06, GPL, source as larp-src.zip with the package; XSEmu repackaging with
  DLSS 310.9.16, Streamline 2.14.16, FSR 2.4.0): its own runner, built on Linux. Sets an NVIDIA
  driver profile value for larp.exe (0x001ABC0F with bit 0x40000000: a larger shader heap).
- **larp GIMZZY 2.0.0** (6 December, on "the CNF source"): persistent descriptor-table copies
  freed after 16 unused list resets (larp keeps tables across lists: VIsta's step 2), a fix of
  the title's 16-bit range allocator race (crash and freeze), f16 interpolation fix, bounded
  DirectStorage cache. Its notes: nothing measured for fps, menu only.
- **Darner** (TrustNo1-Coder, v2026.12.01.02): installed from a "community mirror" after its
  Codeberg page went 404; packed binary, no source here.
- **victory-lite** ("LITE 4 GB", f702b80): for 4 GB cards; its build did not finish.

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

## The best today, for this PC (survey of 1 December 2026, evening)

Ranked for an RTX 3080 10 GB, Ryzen 7 5800X, 32 GB: open-world frame rate on a comparable
card first, then whether its tech fixes what limits VIsta now (textures refused on a full
card, then the CPU preparing frames). Vice-Tay and Vilocity (ranked 1 and 4 on the i95
standings) are blocked by Take-Two's DMCA notices of 1 December (HTTP 451), as are
ScarlettPort and their forks; CuteBooty's victory-8gb is gone (404).

| # | Emulator | PC | Open world, rendered | Tech worth taking |
|---|---|---|---|---|
| 1 | tolimanl/victory-hydra (cool_fox/VIctory unification) | RTX 3060 12 GB, Ryzen 5 5600X | 21.7 median (peak 22.8) at 1080p, DLSS Performance, FG off | CPU preparing 37-44 to 19-25 ms (scoped barriers opt-in, barrier elision in the shader compiler), traversal stutter waits, bcpack-v2 world load -55 % |
| 2 | crbns/victory-tapin | RTX 3070 8 GB, Ryzen 9 3900X | 19.9 median second free roam, DLSS Performance; driving 13-17 | stays inside an 8 GB budget (over it 0 of 54 s): texture-block compaction (a drain of occupied blocks), no texture shown before its data lands |
| 3 | giangero1/victory-rtx3070-8gb (foxhound) | RTX 3070 8 GB, 5800X3D | 24-26 open water boat, Series S, DLSS Performance | block-aware 8 GB eviction, neutral grey stand-ins for every texture kind instead of black |
| 4 | Gonzamen/VIctory-NVIDIA-8GB | RTX 3070 8 GB, Ryzen 7 9700X | 15-17 median, up to 28, Series S | new textures admitted by real size not a flat 64 MiB (trustno1 #669), best-fit placement, render-target reserve 1.5 GB not 3 (refusals 36,000 to 10,400 a minute) |
| 5 | skornuta/victory-memory-stack | RTX 5080 16 GB | ~17, Series X at 4K, unchanged | VRAM 12.6 to 8.55 GB with nothing drawn differently: slot eviction of idle textures past 60 % of the budget, GPU detile, allocator, prelude and staging trims (27 portable patches) |
| 6 | El1xr (our base) | 5090, 9950X3D | ~24 at 1440p | already in VIsta |
| 7 | kitty-core/Kitty6 (foxhound) | RTX 4070 12 GB | 16-19 at 6,000-8,000 draws | DLSS frame generation (RTX 40 only) |
| 8 | lobomfz/victory-xmem | RX 9070 XT, Linux | | title memory mapped straight into the GPU by a patched RADV: Linux and AMD only, not portable to Windows/NVIDIA |

What this says for VIsta: the 8 GB forks reach 15 to 26 fps because they **keep the card under
its budget**, not because they draw less. VIsta's runs on 1 December were over it (94 to 106 %)
with ~2 GB of host textures idle but still held by a slot. So the order is: free the card,
then cut preparing.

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

| **Idle textures let go when the card is full** (`VICTORY_IDLE_EVICT_CARD=1`, new in VIsta, with El1xr's `VICTORY_IDLE_EVICT_S=5`): El1xr's idle evict acted only on low free commit (and was off); now it also acts while the texture queue is refused for room | skornuta/victory-memory-stack's slot eviction, on El1xr's idle evict | `idle_evict.rs`, profile | run of 1 December (halved card copies): ~1,995 MB "filled idle but held", 479 refusals, 7,692 MB in use |

| **The render-target reserve given up once targets settle** (`VICTORY_CARD_ROOM_FOR_TARGETS_SETTLE_MS=20000`; El1xr has it, from foxhound 21b040da and trustno1 #1179, but off) | Gonzamen/VIctory-NVIDIA-8GB | profile | run of 1 December: 978 MB kept for targets in every one of 479 refusals |
| **Textures tab and F9 player-menu rows**: Texture scale (Full / 2048 / 1024 / 512 / 256, `VICTORY_TEXTURE_SCALE`, new), Free unused textures, and Frame generation offers FSR 3 (it offered only DLSS, which RTX 30 cards cannot run) | VIsta, on El1xr's menu | `menu/player.rs`, `menu/model.rs`, `menu/state.rs`, `tiles/shrink.rs` | |
| **SAGTS, smooth active global texture scaling** (`VICTORY_TEXTURE_SCALE=auto`, now VIsta's default; `VICTORY_SAGTS_TARGET=96`, `VICTORY_SAGTS_MISSES=16`, both live): the texture cap is judged every second from how full the card is and how many textures the draw passes held back, and moves in half steps (256, 128, 64 ... 1 tiles: 4096, ~2896, 2048 ... 256 a side); the refusal line sits one point over the aim | new in VIsta, on El1xr's levels on demand and lowmem #463's shrink | `tiles/sagts.rs`, `tiles/shrink.rs`, `draw.rs`, menu, profile | run of 2 December at a fixed 512: 38 refusals, never under 10 fps on the highway |
| **No guards outside the descriptor heaps** (`VICTORY_NO_GUARDS=1`, off by default since 6 December; Memory > No guards): view memory is no longer made read-only to catch the title's writes; its writes are known only as their writers tell them (the console's rule) | SandBar-developer/VIctory-SandBar b64e86f2, fitted to El1xr's sharded guards at their one entry (`guard_with_epochs_flags`) | `watch.rs`, `descriptor.rs`, menu, profile | run of 2 December: ~2,900 write faults a frame on the title's threads (SandBar: 439 cost 10 ms; its title waits 22 ms to 0.1 ms). Run of 6 December with it on: characters' skinned models drawn as long spikes, 10.6 fps, so VIsta's profile no longer sets it |
| **Deferred recording** (`VICTORY_THIN=1`, off by default; Threads > Deferred recording): the title's list calls are only written down, and eight threads of ours do the binding while the title goes on | SandBar-developer/VIctory-SandBar 27449060 (`list/thin.rs`, GPL), onto our queues' own lines (`Held::Lists`) in place of its `queue/behind.rs`; its bake rule (`VICTORY_THIN_BAKE`, 2) kept; its barrier narrowing, repeat counts and wait sharing left out | `list/thin.rs`, `list.rs`, `queue.rs`, `upscale.rs`, `native_rt.rs`, `tests/thin.rs` | Not measured in the game yet. Why it was taken: runs of 17 December, busy city: VIsta 7,605 draws in 107 ms with the presenting thread waiting ~70 ms for work; SandBar 8,447 draws in 67 ms with this on |
| **MFG Unlocker** (`VICTORY_MFG_UNLOCKER`, on; Display > MFG Unlocker): with `VICTORY_FRAME_GEN=dlss`, the user's own `mods\MFGUnlocker.dll` is loaded before Streamline, so DLSS frame generation runs on RTX 20 and 30 cards. No DLL is in this repository | SandBar-developer/VIctory-SandBar 27449060 (`load_mods`, GPL) | `mfg.rs`, `apps/victory/src/main.rs` | `streamline_probe` on an RTX 3080 (driver store DLSS-G 310.9.16): refused without it; with it 2x, 4x and 6x generated, at most 6x. Not run in the game yet |

## Next, in order (from the survey above)

A. **Gonzamen's admission by real size** (trustno1 #669: the PR is gone with VIctory-NVIDIA,
   its merge into Gonzamen's fork is not found yet) and **best-fit placement**.
B. **tapin's texture-block drain** (xmem calls it `VICTORY_POOL_MOVE`): occupied blocks emptied
   under pressure, so freed space is usable, not fragmented.
C. **Hydra's preparing cuts** (37-44 to 19-25 ms on a 5600X): the way past ~15 fps once the
   card has room.
D. The rest of the memory stack (GPU detile ring trim, allocator and prelude trims), mostly RAM.

## Earlier list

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
