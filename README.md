<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset=".github/assets/logo-dark.png">
  <source media="(prefers-color-scheme: light)" srcset=".github/assets/logo-light.png">
  <img alt="Project Kestrel-Next" src=".github/assets/logo-dark.png" width="680">
</picture>

<p><b>English</b> · <a href="README.zh-CN.md">简体中文</a></p>

<h3>Play your own Xbox Series copy of a supported game, natively on Windows.</h3>

No virtual machine and no cloud streaming: one program, <code>kestrel-next.exe</code>, runs the game's own code directly on your PC or VR headset.

<br><br>

<img alt="Windows 10 and 11, native" src="https://img.shields.io/badge/Windows%2010%20%C2%B7%2011-native-0078D4?style=flat-square&logo=windows11&logoColor=white">
<img alt="Direct3D 12, shader model 6.6" src="https://img.shields.io/badge/Direct3D%2012-shader%20model%206.6-107C10?style=flat-square">
<img alt="AMD Radeon RX 6000, 7000 and 9000 series" src="https://img.shields.io/badge/AMD%20Radeon-RX%206000%20%C2%B7%207000%20%C2%B7%209000-ED1C24?style=flat-square&logo=amd&logoColor=white">
<img alt="NVIDIA GeForce RTX 20, 30, 40 and 50 series" src="https://img.shields.io/badge/NVIDIA%20RTX-20%20%C2%B7%2030%20%C2%B7%2040%20%C2%B7%2050%20series-76B900?style=flat-square&logo=nvidia&logoColor=white">
<img alt="Works offline" src="https://img.shields.io/badge/works-offline-2EA043?style=flat-square">
<img alt="License GPL-3.0-or-later" src="https://img.shields.io/badge/license-GPL--3.0--or--later-A42E2B?style=flat-square">
<a href="https://github.com/niansi12580/kestrel-next/releases/latest"><img alt="Download latest release" src="https://img.shields.io/badge/download-latest%20release-2EA043?style=flat-square"></a>

<br><br>
<sub><b>WORKS TODAY</b></sub><br>
<img alt="30 to 58 FPS 4K native, 65 to 90+ FPS with Frame Generation, uncapped clock" src="https://img.shields.io/badge/frame%20rate-30--58%20fps%204K%20native%20%C2%B7%2065--90%2B%20w%2F%20FG%20(uncapped)-2EA043?style=flat-square">
<img alt="5.1 to 6.6 GB RAM" src="https://img.shields.io/badge/memory-5.1--6.6%20GB%20RAM%20(16%20GB%20PC%20ready)-0969DA?style=flat-square">
<img alt="AMD FSR 4.1.2 and 3.1.6 with Frame Generation" src="https://img.shields.io/badge/AMD%20FSR%204.1.2%20%2B%203.1.6-upscaling%20%C2%B7%202%C3%97%20FG%20%C2%B7%20Anti--Lag%202-ED1C24?style=flat-square&logo=amd&logoColor=white">
<img alt="DLSS 4.5 Super Resolution, DLAA and Frame Generation" src="https://img.shields.io/badge/DLSS%204.5-Super%20Resolution%20%C2%B7%202%C3%97--4%C3%97%20FG%20%C2%B7%20Reflex-76B900?style=flat-square&logo=nvidia&logoColor=white">
<img alt="Intel XeSS" src="https://img.shields.io/badge/Intel%20XeSS-Super%20Resolution-0071C5?style=flat-square&logo=intel&logoColor=white">
<img alt="DXR 1.1 Ray Tracing with live hot-toggle" src="https://img.shields.io/badge/DXR%201.1%20ray%20tracing-live%20F10%20toggle-2EA043?style=flat-square">
<img alt="DirectStorage 4x parallel SSD" src="https://img.shields.io/badge/DirectStorage-zlib%20%2B%20BCPack-2EA043?style=flat-square">
<img alt="Rebindable keyboard and mouse with key prompts" src="https://img.shields.io/badge/keyboard%20%26%20mouse-1%3A1%20aim%20%C2%B7%20map%20drag%20%C2%B7%20key%20prompts-2EA043?style=flat-square">
<img alt="Xbox controllers" src="https://img.shields.io/badge/Xbox%20controllers-supported-107C10?style=flat-square&logo=xbox&logoColor=white">
<img alt="DualSense, DualSense Edge and DualShock 4 native HID over USB and Bluetooth" src="https://img.shields.io/badge/DualSense%20%C2%B7%20DualShock%204-USB%20%26%20BT%20%C2%B7%20adaptive%20triggers%20%C2%B7%20PS%20prompts-003791?style=flat-square&logo=playstation&logoColor=white">
<img alt="In-game mouse settings menu and HUD" src="https://img.shields.io/badge/in--game%20overlay-F9%20stats%20%C2%B7%20F10%20mouse%20menu-D97706?style=flat-square">
<img alt="Hardware doctor check" src="https://img.shields.io/badge/PC%20doctor-one--click%20check-2EA043?style=flat-square">
<img alt="OpenXR 1.1 Stereoscopic 6DoF PCVR" src="https://img.shields.io/badge/OpenXR%201.1%20PCVR-6DoF%20hands%20%C2%B7%20controller%20aim-0284C7?style=flat-square">

<br><br>
<b><a href="#quick-start">Quick start</a></b> ·
<a href="#highlights">Highlights</a> ·
<a href="#what-you-need">What you need</a> ·
<a href="#controls">Controls</a> ·
<a href="#openxr-vr-mode">VR mode</a> ·
<a href="#faq">FAQ</a>

</div>

<br>

> [!NOTE]
> **Clean-room & offline:** Licensed under `GPL-3.0-or-later`. Kestrel-Next includes **no game files, keys, or copyrighted assets**. You need your own legally obtained copy of a supported Xbox Series game. It runs 100% offline and never writes to your game folder.

---

## Quick start

1. **Download & extract:** Grab the latest `Kestrel-Next-v*-win64.zip` from [**Releases**](../../releases/latest) and extract it to an SSD folder.
2. **Launch in one click:** Double-click **`start-kestrel-next.cmd`**. On your first run, pick your game folder in the pop-up window (it is remembered automatically for next time):
   - Want to **check your PC, drivers, and game files first?** Double-click **`doctor-kestrel-next.cmd`**.
   - Want to **play in 6DoF VR?** Start Virtual Desktop / Quest Link / SteamVR, then double-click **`start-kestrel-next-vr.cmd`**.
   - Kestrel-Next starts in English. Change **F10 → Picture → Language** to save a different menu and overlay language. For the diagnostic tool, use `doctor-kestrel-next.cmd -Language zh-CN` for Simplified Chinese.
3. **Tune live in-game:** Press **`F10`** anytime to open the mouse-driven settings menu — adjust frame rate, upscaling, ray tracing, FOV, and graphics presets. If you started with RT off, restart after enabling it. Press **`F9`** for the FPS and VRAM overlay.

---

## Highlights

| Feature | What it means in practice |
| :--- | :--- |
| **Unlocked 60–120+ FPS** | Breaks the console 30 FPS cap (`30 / 40 / 60 / Uncapped`). Runs `30–58 FPS` native at 4K upscaled, or **`65–90+ FPS`** with 2× Frame Generation. |
| **Lean RAM & 8 GB GPU friendly** | Uses only **`5.1–6.6 GB` of system RAM** in-game (runs smoothly on **16 GB RAM PCs**) and includes automatic VRAM protection for **8 GB GPUs**. |
| **Full AMD & NVIDIA support** | Built-in **AMD FSR 4.1.2 / 3.1.6**, **NVIDIA DLSS 4.5**, **Intel XeSS**, Frame Generation (with vehicle anti-ghosting), **NVIDIA Reflex**, and **AMD Anti-Lag 2**. |
| **Ray tracing and indirect lighting** | With RT off, the renderer estimates indirect light in shadowed areas from the scene. If you started with RT off, restart after turning it back on. To disable the fallback for comparison, set both `KN_AMBIENT=0` and `KN_AMBIENT_SPECULAR=0` before launch. |
| **True PC Mouse & Keyboard** | Crisp 1:1 mouse aim, **interactive world-map mouse drag & wheel zoom**, **mouse-wheel sniper scope zoom**, **true first-person driver cockpit view**, 4 independent FOV sliders (`80°–120°`), and automatic keyboard/controller button prompts. |
| **`F10` Graphics Studio & PC Doctor** | Full mouse click & scroll menu with **4 one-click engine quality presets** (*Console Default / FPS Boost / PC High / PC Ultra+*), **77 categorized engine graphics options** (shadows, fog, water, draw distance), live **crowd & traffic density** sliders, and a one-click `doctor` PC health check. |
| **Native OpenXR 6DoF VR** | Works with **Quest 2 / 3 / Pro**, **Pico**, and **SteamVR**: includes first-person **6DoF motion-tracked hands**, **independent right-hand gun aiming**, **4 stereo 3D modes**, and a **floating 3D HUD panel** (zero overhead in normal 2D play). |

---

## What you need

| | Minimum (1080p) | Recommended (1440p / 4K / VR) |
| :--- | :--- | :--- |
| **Windows** | Windows 10 (20H1+) or Windows 11 64-bit | Windows 11 64-bit (latest updates) |
| **GPU** | Direct3D 12 with Shader Model 6.6 & mesh shaders (RTX 2060 / RX 6600+) | RTX 4070 / RX 7800 XT / RX 7900 XTX / RX 9070 XT or newer |
| **VRAM** | **8 GB** (auto VRAM guard active; 6 GB cards can use `-SeriesS`) | **12 GB or more** |
| **CPU** | 6-core CPU with AVX2 (Intel 10th Gen / Ryzen 3000+) | 8+ cores (Ryzen X3D, Dual-CCD Ryzen 9, or Intel 13th/14th Gen) |
| **RAM** | **16 GB** (with system-managed pagefile enabled) | **32 GB** dual-channel |
| **Storage** | **SSD** (~4 GB free for shader & pipeline cache) | NVMe SSD |

---

## Controls

### Overlay & Window Shortcuts

| Key | Action |
| :--- | :--- |
| **`F10`** | Open / close the **Live Settings Menu** (mouse click, scroll wheel, arrow keys, or `View + Menu` on controller) |
| **`F9`** | Show / hide the **FPS, 1% Low, CPU/GPU & VRAM HUD** |
| **`F7` / `V`** | Toggle first-person view (uses true driver cockpit camera inside vehicles) |
| **`F8`** | Cycle vehicle camera auto-centering (*On / Auto Delay / Off*) |
| **`F6`** | Release or recapture the mouse cursor |
| **`[` / `]`** | Decrease / increase mouse sensitivity live |
| **`Alt + Enter`** | Switch between borderless fullscreen and windowed mode |
| **`F11` · `Ctrl + F11`** | *(VR Mode)* `F11` recenter seated/standing 6DoF view · `Ctrl + F11` toggle **Immersive 6DoF ↔ 3D Cinema Screen** |

### Default PC Gameplay Keys (customizable in `controls.ini`)

| Context | Default Keys |
| :--- | :--- |
| **On Foot** | `W A S D` move · `Shift` sprint · `Space` jump · `Ctrl` crouch · `Q` cover · `E` interact · `F` enter/exit vehicle |
| **Combat & Scopes** | `Left Click` fire · `Right Click` aim · **`Scroll Wheel` while aiming zooms sniper scopes** · `R` reload · `Tab` weapon wheel |
| **Driving** | `W / S` throttle & brake · `A / D` smooth steering · `Space` handbrake · `H` headlights · `Ctrl` put away phone |
| **World Map** | **`Left / Middle Drag` pan map** · **`Scroll Wheel` zoom around cursor** · `Left Click` waypoint · `Right Click` back |
| **Aircraft & Minigames** | `W / S` throttle · `I J K L` (or Numpad / `Alt + Mouse`) pitch, roll & dual-stick minigames |

---

## OpenXR VR mode

1. Start your headset runtime on PC first (**Virtual Desktop VDXR**, **Quest Link**, or **SteamVR**).
2. Double-click **`start-kestrel-next-vr.cmd`** (or run `.\start-kestrel-next.ps1 -Vr -VrStereo hybrid` for alternating true-eye stereo).
3. Put on your headset:
   - Press **`F11`** to center your view, and press **`V`** for first-person view to activate **6DoF tracked hands & independent right-controller gun aiming**.
   - Open **`F10`** anytime to switch between *Immersive 6DoF* and *3D Cinema Screen*, toggle the *Floating 3D HUD*, or adjust head/hand tracking.

---

## FAQ

- **Does every launch compile pipelines again?**
  - No. The startup panel counts **From cache** and **Compiled** separately. Hardware, driver or shader changes can require new work. Keep your `cache/` folder when updating.
- **What changes on a 16 GB PC?**
  - On PCs with up to 20 GiB of system RAM, compact mode reads the shader data needed for warm-up, limits concurrent cold compiles at startup and uses smaller upload arenas. It does not change resolution or ray tracing. To compare with the previous memory policy, run `.\start-kestrel-next.ps1 -CompactMemory 0`. In compact mode, `-UploadGrace` optionally keeps a repeatedly needed third upload arena for up to five seconds after use unless RAM is tight. This experiment is off by default.
- **Where are my saves and settings stored?**
  - Everything lives cleanly inside the portable `data/` (saves & `settings.ini`), `cache/`, and `logs/` folders next to the launcher. Your game folder is strictly read-only.
- **How do I get the highest FPS in dense city areas or on an 8 GB GPU?**
  - Press `F10`, open the **`[Engine]`** tab and pick the **`FPS Boost`** preset, or lower *Crowd Density* / *Traffic Density* on the **`[Picture]`** tab and enable *FSR 3.1* + *2× Frame Generation*.
- **What if Adaptive CPU LOD is already at tier 6 downtown?**
  - In `F10 → Picture`, choose a native FPS target, then enable **Adaptive LOD distance** (`[picture]` → `adaptive_lod_distance = on`). It's off by default. Sustained misses after grass and clutter reach tier 6 lower object distance to 80%, then 60% of your draw scale, subject to the minimum LOD scale of 0.15. It recovers with headroom. Trees can pop in; a manual `lod_scale` takes priority.
- **How can I compare frame-generation stalls?**
  - Keep the default three buffers. Run `.\start-kestrel-next.ps1 -PacingTrace` twice on the same route, with frame generation on and off in F10. Compare `submission window` (roughly five seconds) and `present breakdown` (a one-second sample). For internally paced frame generation, `pacer deadlines` compares scheduled times to Present calls, not display scan-out. Add `-ProfileGpu` for GPU timestamps; these can affect performance.
- **Something isn't working — how do I check what's wrong?**
  - Double-click **`doctor-kestrel-next.cmd`**. It checks your Windows build, CPU, RAM/pagefile, GPU driver, Direct3D 12 features, NVIDIA shader heap, audio device, and game files in one second, and prints exact fix tips.

---

<details>
<summary><b>For developers: measured benchmarks, repository layout &amp; building from source</b></summary>

<br>

### Measured performance (`Ryzen 9 9900X` + single-DIMM `16 GB DDR5-6000` + `RX 7900 XTX`)

| Scenario (`2560x1440 -> 3840x2160` 4K output) | Frame rate | System RAM |
| :--- | :--- | :--- |
| **FSR Quality · Ray Tracing OFF · No Frame Gen (100% Native)** | **`34.9 FPS` avg** (`38.7–58.6 FPS` in lighter streets/interiors) | **`5.1–6.6 GB`** |
| **FSR 4.1.2 Quality · Hardware Ray Tracing ON (`DXR 1.1`) · No Frame Gen** | **`31.5–33.1 FPS` avg** (`78.5 FPS` peak, 0 crashes) | **`5.5–6.6 GB`** |
| **FSR Quality · Hardware Ray Tracing ON (`DXR 1.1`) · 2× Frame Gen** | **`66.7 FPS` avg** (`91.3 FPS` peak) | **`5.5–5.8 GB`** |

### Workspace crates

- `apps/kestrel-next` — CLI front-end (`run`, `doctor`, `inspect`, `census`, `translate`, `config`, `zip-logs`, `nv-profile`).
- `crates/kn-gpu` & `crates/kn-shader` — D3D12 host backend, GFX10.3 → SM 6.6 DXIL compiler, drain-safe DXR 1.1 ray tracing, FSR/DLSS/XeSS upscaling & frame generation, OpenXR stereo runtime, and `F9`/`F10` overlay.
- `crates/kn-recomp` — 18 hot-function native `AVX2 / AVX-512` detours.
- `crates/kn-hle`, `crates/kn-loader` & `crates/kn-game` — PE64 loader, system HLE, 3-zone Dual-CCD / X3D thread scheduler, 4× parallel DirectStorage, PC mouse/keyboard & 6DoF dual-arm IK.
- `scripts/` — One-click Windows launchers (`start-kestrel-next.cmd`, `start-kestrel-next-vr.cmd`, `doctor-kestrel-next.cmd`) and default `controls.ini`.

### Building from source

Requires Windows 10/11 x64, Rust `stable` (`x86_64-pc-windows-msvc`), and the Windows 10/11 SDK (`dxc.exe`).

```powershell
cargo build --release -p kestrel-next
cargo test --workspace
```

</details>

---

## License & acknowledgements

Licensed under the **GNU General Public License v3.0 or later (`GPL-3.0-or-later`)** — see [LICENSE](LICENSE).

Built upon clean-room research and open-source GPLv3 community foundations including `larp`, `larp-amd`, `Darner`, and `larp-vr`.
