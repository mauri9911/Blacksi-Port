# Secret Americas | Blacksi Port — Handoff para Claude

**Última actualización:** 2026-11-29  
**Versión actual:** `Blacksi Port v2.1.0` (+ `bcpack.rs` actualizado)  
**Repositorio local:** `F:\victory-data\foxhound`  
**Repositorio GitHub:** `https://github.com/mauri9911/Blacksi-Port` (remote `blacksi`, rama `blacksi-main` -> `main`)  

---

## 1. Hardware y Entorno Actual
- **CPU:** AMD Ryzen 5 7500X3D (6C/12T, Zen 4 3D V-Cache) — compilar siempre con `RUSTFLAGS="-C target-cpu=znver4"`
- **Motherboard:** ASRock B850M-C
- **RAM:** 24 GB DDR5 (16+8 GB Flex Dual Channel @ 5600 MHz)
- **GPU:** NVIDIA GeForce RTX 5060 Ti 16 GB — **Driver `621.40 WHQL`**, **Resizable BAR ON (`16384 MiB` BAR1)**, **HAGS ON (`HwSchMode=2`)**
- **OS:** Windows 10 Enterprise LTSC 2021 (`19044`), recién reinstalado (modo oscuro, VS 2022 Community C++ MSVC, Rust, Git, `gh`, JDK 21, Notepad++, VC++ Redists, DirectX instalados).
- **Herramientas RE (Rakion):** `F:\Tools\` (`ghidra`, `x64dbg`, `dnspy`).

---

## 2. Rutas Clave en Disco (`F:\`)
> **Regla crítica:** Nunca poner builds, caches ni logs pesados en `C:`. Usar siempre `F:\victory-data\`.

- **Código fuente (nuestro port):** `F:\victory-data\foxhound`
- **Target dir de compilación:** `F:\victory-data\target_foxhound_v2` (`--profile release-opt`, Fat LTO)
- **Binario desplegado:** `F:\victory-data\run_foxhound\victory.exe`
- **Caché / Datos / Saves:** `F:\victory-data\cache_fox`, `F:\victory-data\data_fox`, `F:\victory-data\state_fox`
- **Agility SDK (Windows 10):** `F:\victory-data\agility\x64` (`VICTORY_D3D12_AGILITY`)
- **Streamline SDK `v2.14.16` (DLSS 4 + FG/Multi-FG):** `F:\victory-data\streamline\bin\x64` (`VICTORY_STREAMLINE_DIR`)
- **DXC:** `F:\victory-data\dxc\dxcompiler.dll` (`VICTORY_DXC`)
- **Juego:** `F:\GTAVI\GTA6-mllorente37dump\game_scarlett_master.exe`
- **Launcher y Warm:** `F:\Backup C\LEONIDA\BlacksiPort.ps1`, `F:\Backup C\LEONIDA\Warm_Blacksi_v2.ps1` / `.cmd`
- **Acceso directo en Escritorio:** `C:\Users\Mauricio\Desktop\Blacksi Port v2.1.0.lnk`
- **Otros forks compilados en `znver4` para comparación:**
  - `VIctory-NVIDIA v2026.11.29.04`: `F:\victory-data\src_nvidia` -> `F:\victory-data\run_nvidia_latest\victory.exe`
  - `VIctoryUnified v5.0.2`: `F:\victory-data\src_unified` -> `F:\victory-data\run_unified\victory.exe` (+ `START.bat`)

---

## 3. Qué Tiene Ya Portado `Blacksi Port v2.1.0`
1. **Optimizaciones propias (`v1.0`–`v1.3.0`):**
   - Descriptor copy batching (`mirror_range` + batched `Heap::host` replay en `descriptor.rs`) + `BuildHasherDefault<AddressHash>` en `descriptor/host.rs` (-40.7% `tex_queue_taken`).
   - Safe Host Anisotropic Filtering (`VICTORY_FORCE_AF=16` en `sampler.rs`, solo samplers anisotrópicos existentes).
   - Native 1:1 Borderless Fullscreen (`VICTORY_FULLSCREEN=1` + `F11` en `lifecycle.rs`).
   - Intel SSE4a JIT stubs (`console_insn.rs`).
   - DLSS 4 Transformer (`VICTORY_DLSS_PRESET="k"`, `preset=11`) + Frame Generation 2x / Multi-FG 3x / 4x.
2. **Fixes portados en `v2.0.0`–`v2.1.0`:**
   - **Paired Lanes (`wave64`-in-`wave32`):** portado completo en `crates/victory-shader` (`paired.rs`, `paired_fp32.rs`, `halves.rs`) + `half_views` en `shader_cache.rs` -> **agua limpia sin cuadrados en NVIDIA**.
   - **DLSS SR near/far planes** (`vilocity 20d6563` en `streamline.rs`).
   - **Night decal blotch fix** (`vilocity 652b571`: omite `CS_UpdateDecalArgs` en GPUs 32-lane NVIDIA en `pipeline/make.rs`).
   - **`s_min`/`s_max` SCC fix** (`VIctory-NVIDIA 532127a` en `victory-shader/src/emit/lower.rs`).
   - **NVIDIA `621.40` LDS atomic sub fix** (`vilocity 5c8149f`: `lds_int_sub` CAS loop en `bitcode.rs` + `lower.rs` para `weatherParticle:CS_BeginUpdate`).
   - **393,216 dynamic descriptor slots en NVIDIA** (`VIctory-NVIDIA d7c2d8a` en `descriptor/host.rs`).
   - **`bcpack.rs` actualizado** (desde `VIctory-NVIDIA v2026.11.29.04` en `crates/victory-formats/src/bcpack.rs`) para corregir texturas verdes (como el casco del barco).

---

## 4. Rendimiento Actual y Próximos Objetivos (FPS es la misión)
- **Rendimiento actual:** ~**21 FPS nativos** (16 FPS en escenas pesadas de noche con ~8.214 draws/frame) en Series S + DLSS 4 Quality sin FG. Con FG 2x / Multi-FG 3x ya está listo para probar.
- **Pendiente de commit/push:** los cambios de `v2.1.0` + `bcpack.rs` están compilados y desplegados en `F:\victory-data\run_foxhound\victory.exe`, pero aún **no** fueron commiteados/pusheados a `blacksi/main` (no hacer `git push` sin aprobación explícita del usuario).
- **Próximas optimizaciones prioritarias solicitadas por el usuario:**
  1. **Pipeline cache sin stutter** (`voidopcode/vilocity` commit `06e3dd3` — evita pausas al guardar el pipeline library).
  2. **Bloques de descriptor tables por command list** (`voidopcode/vilocity` commits `d52fdcb` + `1c646f1` — reduce contención de locks entre los 6 workers de CPU).
  3. **Perfilado in-game en el 7500X3D:** pedirle al usuario una corrida de 2 min con `Log detallado (info)` activado en `BlacksiPort.ps1` (`F:\victory-data\ultima_corrida_fox.log`) para medir el cuello de botella exacto (`preparing`, `copies`, `textures`, `GPU`, `draws/frame`) y evaluar subir `VICTORY_WINDOWS_BAR_MB` (actualmente `1024`, con 16 GB ReBAR disponible).

---

## 5. Restricciones y Reglas de Trabajo
- **Idioma:** Responder siempre en **español rioplatense**, conciso y directo.
- **Warm-Safe:** No modificar `crates/victory-shader` sin avisar y pedir confirmación al usuario (invalida `cache_fox`).
- **Series S DLAA:** Nunca usar `VICTORY_DLSS_MODE=dlaa` en `series-s` (causa OOM `int 3` en `TileHeap` de 4 GB). Usar `quality`.
- **Git:** Nunca hacer `git push` sin aprobación explícita.
- **PowerShell 5.1:** No usar `&&`; encadenar con `; if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE };`.
