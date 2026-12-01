# VIsta

An Xbox Series X|S (GDK) compatibility layer for Windows: **El1xr + VIctory + the best of the
other emulators**, aimed at one goal: **Grand Theft Auto VI at Series X settings, 30 fps, on
an RTX 3080 10 GB, Ryzen 7 5800X and 32 GB of RAM.** It runs the console build of a title
from your own files: the title's x86-64 code runs natively, the console's system libraries
are reimplemented, its Direct3D 12.X work runs on PC Direct3D 12 and its RDNA 2 shaders are
recompiled to DXIL.

**No game files are in this repository.** Bring your own copy. GPL-3.0, like everything it
is built from.

## Status (1 December 2026)

The engine is El1xr's (VIctory on the Neptune base, with El1xr's CPU, loading and stability
work), with VIsta's profile, controller and window additions. Not measured on the target PC
yet. What every emulator in this family is limited by, and VIsta's plan for it:
[docs/sources.md](docs/sources.md).

## Play it with XSEmu

In [XSEmu Launcher](https://github.com/zortos293/XSEmu) (0.2.4 or later): **Runners → add a
custom runner**, paste `https://github.com/cosmicdevsd/VIsta`, let it install (it builds from
source), pick it for your game **with the Series X console**, run **Warm-up** once, then play.
XSEmu starts the engine with no settings of its own, so VIsta applies El1xr's tuned set
itself (and its low-memory set under 48 GB of RAM); your choices in the in-game menu win.

- **In game:** F9 the settings menu, F10 the overlay, F8 the trainer, **F11 borderless
  fullscreen**.
- **Controllers:** Xbox pads, and DualSense / DualShock 4 without Steam Input or DS4Windows.
- **Frame generation on an RTX 30:** FSR 3. Put AMD's signed `amd_fidelityfx_loader_dx12.dll`
  and `amd_fidelityfx_framegeneration_dx12.dll` (FidelityFX SDK 2.1.0,
  `Kits/FidelityFX/signedbin`) in `%LOCALAPPDATA%\VIsta\fsr`, then turn frame generation on
  in the F9 menu (`VICTORY_FRAME_GEN=fsr`). DLSS frame generation needs an RTX 40 or 50.
- **Logs:** each run writes `data\logs\run-<time>.log` in the runner's XSEmu folder.
- **Low RAM:** on a 32 GB PC close background apps first (`scripts\lean-windows.ps1`) and give
  the paging file a fixed size on an SSD.

## Built from

- [kylepelham/El1xr](https://github.com/kylepelham/El1xr) (Bone/Nevaa): the engine as it is at
  `3d2e53a`; its README, launch script and third-party notes are in [el1xr/](el1xr/).
- [Marvisak/VIctory](https://github.com/Marvisak/VIctory) and the forks El1xr's engine carries
  (see [el1xr/THIRD_PARTY.md](el1xr/THIRD_PARTY.md)).
- [VIctory-subband](https://github.com/cosmicdevsd/VIctory-subband): VIsta's first base, kept on
  the `vi-br-base` branch.
- Everything else, part by part, in [docs/sources.md](docs/sources.md).
