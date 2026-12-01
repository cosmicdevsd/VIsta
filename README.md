# VIsta

An Xbox Series X|S (GDK) compatibility layer for Windows, built from the best parts of
the current VIctory-family emulators, measured on a mid-range PC first: an **RTX 3080
10 GB, Ryzen 7 5800X and 32 GB of RAM**. It runs the console build of a title from your
own files. The title's x86-64 code runs natively; the console's system libraries are
reimplemented, its Direct3D 12.X work runs on PC Direct3D 12, and its RDNA 2 shaders are
recompiled to DXIL.

**No game files are in this repository.** Bring your own copy. GPL-3.0, like everything it
is built from.

## Status (1 December 2026)

Grand Theft Auto VI (Xbox Series 1.0.2.1) is playable into the open world on the 3080 PC:

| Scene | Series S profile, no frame cap |
|---|---|
| Menus, cutscenes | 50 to 55 fps |
| Open world | 9 to 16 fps, CPU-bound (the card works about 2 ms a frame) |

What limits it, and what is being done about it: [docs/fork-survey.md](docs/fork-survey.md).

## Play it with XSEmu

In [XSEmu Launcher](https://github.com/zortos293/XSEmu) (0.2.4 or later): **Runners → add a
custom runner**, paste `https://github.com/cosmicdevsd/VIsta`, let it install (it builds from
source; Git, the MSVC build tools and Rust are set up on the way), pick it for your game, run
**Warm-up** once, then play. XSEmu starts the engine with no settings of its own, so VIsta
applies its tuned profile itself. Details, switches and fallbacks: [docs/rtx3080.md](docs/rtx3080.md).

- **Controllers:** Xbox pads, and DualShock 4 / DualSense without Steam Input or DS4Windows.
- **F11:** borderless fullscreen and back.
- **Logs:** each run writes `data\logs\run-<time>.log` in the runner's XSEmu folder.
- **Low RAM:** on a 32 GB PC close background apps first (`scripts\lean-windows.ps1`) and
  give the paging file a fixed size on an SSD.

## What it is built from

VIsta starts from [VIctory-subband](https://github.com/cosmicdevsd/VIctory-subband), which is
[edsuuu/VI-BR-PORT](https://github.com/edsuuu/VI-BR-PORT) (the 8 GB NVIDIA build of
[Marvisak/VIctory](https://github.com/Marvisak/VIctory)) with a 3080 profile, CPU-side tuning
and the fixes above. What it takes from other emulators, part by part, with what each part
measured, is in [docs/sources.md](docs/sources.md). VI-BR-PORT's own README, with its
measurements and credits, is [docs/README-VI-BR-PORT.md](docs/README-VI-BR-PORT.md).
