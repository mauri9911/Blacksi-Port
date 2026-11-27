# Secret Americas | Blacksi Port (v0.9.5)

An optimized, Windows 10/11-ready **NVIDIA RTX** fork of [VIctory](https://github.com/Marvisak/VIctory) (an open-source Xbox Series compatibility layer), combining the best community performance, stability, audio, and upscaling breakthroughs into one unified build with a built-in GUI launcher and live Debug HUD.

> **Asset Policy:** This repository contains **source code and scripts only**. It includes **no game files, shaders, dumps, icons, or proprietary NVIDIA Streamline binaries**. You must supply your own legally obtained copy of the title and download the NVIDIA Streamline SDK separately. See [docs/asset-policy.md](docs/asset-policy.md).

---

## Key Features (v0.9.5)

### Performance Highlights (20-Minute Endurance Tested — i7-11700 + RTX 5060 Ti 16 GB)
- **Zero crashes / zero long-session slowdown** over 20 continuous minutes (`5,380 MB` textures streamed, `0` pipelines pending).
- **14.3–15.0 fps base (`70.2 ms/frame`, `59.4 ms` preparing, `1.7 ms` heap buffers, `9.0 ms` copy-back)** → **~28–30 fps** with **DLSS Frame Generation 2x**.
- **Helper Thread Priority (`VICTORY_HELPER_PRIORITY=1`)**: Elevates copy/landing/descriptor workers to `AboveNormal`, preventing game threads from starving frame preparation on 6–8 core CPUs.
- **Long-Session Slowdown Fix & Shared Prelude Pool (`foxhound 0.2.0-pre.4`)**: Evicts released textures from look tables, pools command list preludes (~190 alive vs ~1,100), adds `VICTORY_TEXSPK_PASS_MS=8` + `VICTORY_PASSES_HOT=1`, and auto-selects the highest-VRAM GPU (`VICTORY_ADAPTER`).

### Upscaling & Frame Generation (NVIDIA RTX)
- **DLSS Super Resolution (`VICTORY_DLSS=1`)**: Intercepts the title's FidelityFX (`ffxDispatch`) pass to feed color, depth, motion vectors, exposure, and reactive mask directly into NVIDIA Streamline (`dlaa`, `quality`, `balanced`, `performance`, `ultraperformance`).
- **DLSS Frame Generation 2x (`VICTORY_FRAMEGEN=1`)**: Hardware-accelerated frame generation on RTX 40/50-series GPUs with **NVIDIA Reflex Low Latency** enabled automatically.
- **Native 1440p Series X Profile**: Optional `--console series-x` with `VICTORY_NATIVE_1440P=1`.

### Performance & Frametime Optimizations
- **Resizable BAR Zero-Copy (`VICTORY_WC_BAR=1` + `VICTORY_WINDOWS_BAR_MB=1024`)**: Maps write-combined buffers and vertex/constant windows directly into `D3D12_HEAP_TYPE_GPU_UPLOAD` on 16 GB+ Resizable BAR GPUs, eliminating redundant host-to-card copies.
- **Lock-Free & Low-Contention Refresh Pipeline**:
  - `has_pending` atomic fast-path in `Shadow` (eliminates thousands of unnecessary `Mutex` locks per frame).
  - Dynamic chunking in `wide_each` (eliminates atomic cache-line bouncing across worker threads).
  - `O(log N)` binary search on `Journal::ahead` + batched `RwLock::read()` per 64-span chunk in `refresh_front`.
- **AVX2 Non-Temporal Copies (`VICTORY_NT_COPY=1`)**: Uses `_mm256_stream_si256` streaming stores for large buffer copies (`>= 64 KiB`) to avoid polluting CPU L3 cache, with configurable parallel threshold (`VICTORY_COPY_PARALLEL_KB=512`).
- **Multi-Threaded Copy Pool (`VICTORY_WIDE_THREADS=6` + `VICTORY_WIDE_SPIN=200`)**: Configurable copy worker threads with spin-wait to avoid ~95 kernel wakeups per frame.
- **Background Retirement & Fill Skipping (`VICTORY_BURY_ASIDE=1`, `VICTORY_FILL_TITLE=2`)**: Drops retired D3D12 objects off the relay thread and avoids redundant CPU/GPU fill checks.
- **Native ThinLTO Profile (`[profile.release-opt]`)**: `lto = "thin"` + `codegen-units = 1` for maximum CPU throughput.

### Stability, Memory & Audio
- **Windows 10 DirectX 12 Agility SDK (`VICTORY_D3D12_AGILITY`)**: Runtime loading via `ID3D12SDKConfiguration1::CreateDeviceFactory`, enabling Shader Model 6.6 on Windows 10 (21H2 / 19044+).
- **RAM Pool Discard (`VICTORY_POOL_DISCARD=1`)**: Automatically returns released pool pages to Windows when free RAM drops below 4 GB, preventing paging stutters on 32 GB systems.
- **Arena Storm Prevention (PR #88)**: Reserves arena space up front and avoids memory arena storms when the low range fills during world streaming.
- **Placed View Padding Fix (PR #58)**: Fixes placed-view leaks and face rendering artifacts ("confetti").
- **Audio DSP Mono Convolutions (PR #77)**: Restores phone calls, TV audio, and reverb.
- **Live Telemetry Export (`VICTORY_TELEMETRY_FILE`)**: Exports real-time FPS, frame time (`ms`), and `draws/frame` for external Debug HUDs.

---

## Requirements

- **OS:** Windows 10 (2004 / 21H2+ with [DirectX 12 Agility SDK](https://devblogs.microsoft.com/directx/directx12agility/) for SM 6.6) or Windows 11.
- **CPU:** x86-64 with AVX2 (8+ cores recommended).
- **RAM:** 32 GB recommended (`VICTORY_POOL_DISCARD=1` enabled by default).
- **GPU:** NVIDIA GeForce RTX GPU with SM 6.6 & Mesh Shaders (RTX 40/50-series + HAGS enabled for DLSS Frame Generation; Resizable BAR recommended for `VICTORY_WC_BAR=1`).
- **Build Tools:** Rust toolchain (pinned in `rust-toolchain.toml`) and MSVC C++ Build Tools + Windows SDK.

---

## Building from Source

### Standard Portable Release Build
```powershell
cargo build --release --locked -p victory
```

### Native Optimized Build (ThinLTO + Host CPU AVX2/AVX-512)
```powershell
$env:RUSTFLAGS = "-C target-cpu=native"
cargo build --profile release-opt --locked -p victory
```

---

## Setup & Usage

1. **NVIDIA Streamline SDK (for DLSS & Frame Generation):**
   - Download `streamline-sdk-v2.14.16.zip` (x64) from [NVIDIA-RTX/Streamline](https://github.com/NVIDIA-RTX/Streamline/releases).
   - Extract outside this repository and set `VICTORY_STREAMLINE_DIR` to its `bin\x64` folder.
   - Verify DLSS & Frame Generation in 3 seconds without launching the title:
     ```powershell
     .\target\release\victory.exe upscaler-check --present
     ```
2. **Windows 10 Agility SDK:**
   - Place `D3D12Core.dll` (Agility SDK 1.614+) in a folder outside the repo and set `VICTORY_D3D12_AGILITY=<path>`.
3. **Shader & Pipeline Pre-warming (once per build/driver):**
   ```powershell
   .\target\release\victory.exe shaders "C:\Path\To\Your\Dump\shaders.rpf"
   .\target\release\victory.exe warm
   ```
4. **Configure paths:** Copy `victory.example.toml` to `victory.toml` (git-ignored) and set `game_dir`, `cache_dir`, and `data_dir` on an SSD.

---

## Credits & Upstream Projects

Built on top of the incredible work of the VIctory open-source community:
- **[Marvisak/VIctory](https://github.com/Marvisak/VIctory)** — Core Xbox Series compatibility layer.
- **[readmet3xt-lab/foxhound](https://github.com/readmet3xt-lab/foxhound)** — NVIDIA Streamline DLSS / Frame Generation integration, FidelityFX hooks, Series X 1440p, and Resizable BAR experiments.
- **[louketa/paulistalow](https://github.com/louketa/paulistalow)** & **Yaekai/victory-scarlett-3070** — `VICTORY_WIDE_THREADS` and `VICTORY_POOL_DISCARD`.
- **Peppacodes** — `VICTORY_BURY_ASIDE` and `VICTORY_FILL_TITLE=2`.
- **[trustno1-coder/VIctory-NVIDIA](https://github.com/trustno1-coder/VIctory-NVIDIA)** — PR #88 (arena storm fix), PR #58 (placed views fix), and PR #77 (audio DSP convolutions).
- Upstream PR #969 — DirectX 12 Agility SDK runtime loader (`agility.rs`).

*Porting, profiling, and optimization work in this fork was AI-assisted.*

---

## License

Licensed under the **GNU General Public License v3.0 or later** ([LICENSE](LICENSE)).
