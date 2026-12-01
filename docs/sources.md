# Sources: what VIsta takes from which emulator

VIsta is built by taking parts of the current emulators one at a time, each measured on the
3080 PC before it stays (the frame line's fps and "preparing", the stall line's mapping calls,
the watch line's faults; a run log is written for every run). A part that measures nothing,
or breaks the picture, goes back out.

## Taken

| Part | From | Where | What it measured |
|---|---|---|---|
| The engine: loader, runtime, D3D12 back end, shader recompiler | Marvisak/VIctory and the forks it carries | the whole tree | |
| 8 GB NVIDIA work: Series X profile, texture fixes, wave-wide fallback, thin lists, card steps | edsuuu/VI-BR-PORT (with trustno1-coder/VIctory-NVIDIA's ports) | the base | 27 to 30 fps Series S on an RTX 4060 Ti (theirs) |
| Built-in profile for XSEmu, pre-cache, Warm-up form | VIctory-subband | `apps/victory/src/profile.rs` | |
| PlayStation pads over HID | VIctory-subband | `crates/victory-hle/src/modules/playstation.rs` | read live from a DualSense |
| F11 borderless fullscreen | VIctory-subband | `crates/victory-hle/src/modules/lifecycle.rs` | |
| Default 4 MiB title-memory windows (not Low RAM's 256 KiB) | measured here | profile | preparing 59 to 50 ms a frame, 1 GB less RAM |
| List threads by the processor count | KyleS98/VIctory-Neo (idea; the switch is VI-BR's) | profile | Neo: frames over 50 ms halved on six cores |
| Stores beside the guards | VIctory-NVIDIA has it on (switch in this tree) | profile | not measured here yet |
| Page-mapping copies in runs, unchanged pages passed over | this tree's own switches | profile | not measured here yet |
| Violet leftovers dropped from the light (pink foliage) | a fork's fix, carried by VI-BR-PORT | profile | pink foliage gone |

## Next, in order

1. **`VICTORY_FAULT_UNLOCKED`** (trustno1-coder/VIctory-NVIDIA, `watch.rs`): a write fault
   asks about its one page, not a region of hundreds of MB. Neo: the title's threads' fault
   time 17 to 3 ms a frame. Here: 536 faults a frame, 4.75 ms of them waiting.
2. **A release queue per list thread** (VIctory-Neo): each list thread lost 3.3 of 22 ms a
   frame to one lock handing back the title's objects.
3. **The per-lane descriptor loops run once** (VIctory-NVIDIA pull request 458, carried by
   Neo): card time 27.6 to 24.4 ms in the cell. GPU-side; matters once the CPU is no longer
   the limit.
4. **Guards' protection changes without the lock held, or once per submission** (Neo's item
   30, known and not small): what the mapping calls wait behind.

## Not taken

- El1xr: set aside (owner's choice).
