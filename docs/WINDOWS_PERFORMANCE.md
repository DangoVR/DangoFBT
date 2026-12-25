# Windows resource use: DangoFBT and SlimeVR Server

## DangoFBT on 2026-12-25

The Windows release ZIP for `bae7e510` used **56.2 MiB** of private resident memory in the desktop app's VR mode. The [SteamVR dashboard](#steamvr-dashboard) is a separate feature. Enabling it starts a helper process, even when another dashboard tab is visible.

### Desktop and in-app VR mode

Ten simulated trackers sent motion data over loopback UDP at 100 Hz each. SteamVR was off. Values are medians of five runs. All memory columns use MiB.

| Window | Private working set | Total working set | Private commit | CPU (%) | GPU 3D (%) | Dedicated VRAM |
|---|---:|---:|---:|---:|---:|---:|
| Home, preview on | 57.4 | 130.5 | 135.1 | 0.46 | 0.84 | 49.8 |
| Home, preview off | 53.9 | 125.4 | 119.9 | 0.36 | 0.42 | 39.7 |
| In-app VR | 56.2 | 129.9 | 132.8 | 0.19 | 0.08 | 40.2 |
| Minimized after Home, preview on | 19.2 | 30.6 | 113.0 | 0.11 | 0.00 | 19.3 |
| Minimized after Home, preview off | 17.7 | 28.6 | 101.1 | 0.12 | 0.00 | 10.9 |
| Minimized after in-app VR | 15.1 | 25.6 | 116.2 | 0.10 | 0.00 | 22.5 |

Across the five runs, Home used 57.2 to 58.5 MiB of private resident memory with the preview on and 53.3 to 53.9 MiB with it off. GPU 3D usage ranged from 0.84% to 0.86% with the preview on and 0.41% to 0.43% with it off. CPU ranges overlapped. In-app VR used 55.3 to 58.5 MiB while active and 14.4 to 15.5 MiB when minimized.

### SteamVR dashboard

With SteamVR running and the dashboard off by default, the test app ran as one process. In one headset session, in-app VR used 59.4 MiB of private resident memory and 133.2 MiB of total working set. Minimized, it used 9.0 MiB and 20.5 MiB respectively. Each state had eight one-second samples with valid headset poses.

A second session used Home with the preview off and the dashboard enabled. The sampler switched between the DangoFBT tab and another tab five times. It checked the helper's rendering PID and the 1600 × 860 mirror texture each time DangoFBT was visible. All 68 headset poses were valid. Each row gives the median of five readings at the end of the indicated interval, in MiB.

| Dashboard state | Desktop private | Helper private | Combined private | Sum of working sets | Combined private commit | Helper local VRAM |
|---|---:|---:|---:|---:|---:|---:|
| DangoFBT visible for 3 s | 54.3 | 17.3 | 71.7 | 185.1 | 203.6 | 52.4 |
| Another tab visible for 8 s | 54.3 | 16.6 | 71.0 | 184.3 | 202.8 | 19.0 |

The helper releases its mirror textures after five idle seconds. Its local VRAM ranged from 52.41 to 52.45 MiB while visible and returned to 19.03 MiB after every switch away. Combined private resident memory changed little, ranging from 71.05 to 71.72 MiB while visible and 69.89 to 71.56 MiB after switching away.

**Why a counter can exceed 200 MiB.** Private commit includes memory that is not resident in RAM. The sum of working sets can count shared pages twice. The combined private working set counts only resident pages exclusive to each process. Each column uses its own median, so rounded components need not add up to the reported total.

### How the December 25 runs were measured

- **System:** Windows 11 Pro build 26300, Ryzen 9 9950X3D, GeForce RTX 4070 Ti SUPER, 2560 × 1440 at 100% scaling. The sampler followed only the test app's process tree, excluding the installed copy, SteamVR, the simulator and the sampler.
- **Desktop:** Each run started with a fresh profile on a separate Windows desktop. The active window showed the Simplified Chinese tracker table at 1440 × 900 or in-app VR at 640 × 840. Screenshots and window state confirmed the selected view. HID and controller shortcuts were off. Driver IPC was enabled only for the headset sessions.
- **Sampling:** The three desktop scenarios ran in varying order. After warm-up, the sampler recorded six one-second intervals with the window active and another six starting about six seconds after minimization, for 180 samples. Memory and VRAM use the median within each run. CPU and GPU use time-weighted means within each run.
- **Input:** SolarXR confirmed all ten assigned trackers moved at 99 to 100 TPS across 60 desktop checks. The sender missed two scheduling slots in one preview-on run. Excluding that run gave 57.7 MiB private and 0.85% GPU 3D. Both headset sessions reported 100 TPS per tracker at the input checks.
- **Counters:** CPU is the share of all 32 logical processors. GPU 3D is the busiest physical 3D engine after summing the app's processes per engine. Desktop VRAM uses the Windows dedicated GPU memory counter. The dashboard table uses the helper's WDDM local memory usage from `D3DKMTQueryVideoMemoryInfo`.

These short runs measure steady use and dashboard switching, not startup peaks or memory growth over a long play session. Simulated UDP input does not exercise the USB receivers or the radio link.

## Comparison with SlimeVR Server on 2026-12-18

The paired runs below used DangoFBT `acbfea4` and SlimeVR Server `0f649034`. With the preview visible, DangoFBT used less private memory and CPU but more GPU 3D time and dedicated VRAM. The December 25 runs used different inputs and did not retest SlimeVR Server.

Each pair is **DangoFBT / SlimeVR Server**. Memory is the private working set of the application and its child processes. VRAM is dedicated GPU memory. Both are in MiB. The preview column records the setting before minimization.

### Nine physical HID trackers

Two SlimeNRF receivers were connected. Eight trackers were assigned to the upper chest, hips, thighs, lower legs and feet. One was unassigned. The trackers reduced their reporting rates at rest, so the two runs did not reproduce identical motion.

| Window | Preview | Memory (MiB) | CPU (%) | GPU 3D (%) | VRAM (MiB) |
|---|---|---:|---:|---:|---:|
| Foreground | On | 51.5 / 569.1 | 0.87 / 1.50 | 2.01 / 0.34 | 71.0 / 60.3 |
| Foreground | Off | 45.0 / 563.6 | 0.66 / 1.05 | 0.32 / 0.32 | 34.1 / 60.4 |
| Minimized | On | 15.7 / 492.1 | 0.14 / 0.94 | 0.00 / 0.00 | 19.6 / 59.5 |
| Minimized | Off | 14.4 / 479.7 | 0.19 / 0.48 | 0.00 / 0.00 | 11.1 / 60.4 |

### Ten simulated UDP trackers and one physical HID tracker

This workload gives the closest comparison of CPU and GPU use under continuous motion. Ten simulated trackers sent rotations and acceleration at 100 Hz each over loopback. They covered the same eight body positions plus both upper arms. The physical tracker was stationary and unassigned.

| Window | Preview | Memory (MiB) | CPU (%) | GPU 3D (%) | VRAM (MiB) |
|---|---|---:|---:|---:|---:|
| Foreground | On | 58.5 / 583.5 | 1.34 / 2.10 | 2.31 / 0.86 | 107.6 / 66.0 |
| Foreground | Off | 54.6 / 567.0 | 1.11 / 1.70 | 0.71 / 0.87 | 96.1 / 63.1 |
| Minimized | On | 19.6 / 498.8 | 0.20 / 1.05 | 0.00 / 0.00 | 19.6 / 66.0 |
| Minimized | Off | 15.8 / 479.6 | 0.17 / 0.84 | 0.00 / 0.00 | 11.2 / 61.6 |

### Six simulated UDP trackers and eight physical HID trackers

The simulated trackers drove the upper chest, hips, thighs and lower legs at 100 Hz each. Two physical trackers drove the feet. The other six physical trackers were online but unassigned.

| Window | Preview | Memory (MiB) | CPU (%) | GPU 3D (%) | VRAM (MiB) |
|---|---|---:|---:|---:|---:|
| Foreground | On | 55.0 / 589.6 | 1.04 / 1.84 | 1.50 / 0.58 | 71.7 / 76.1 |
| Foreground | Off | 50.3 / 562.8 | 0.71 / 1.52 | 0.40 / 0.57 | 44.1 / 70.9 |
| Minimized | On | 19.0 / 500.5 | 0.17 / 1.15 | 0.00 / 0.00 | 19.6 / 71.4 |
| Minimized | Off | 16.9 / 478.0 | 0.17 / 0.99 | 0.00 / 0.00 | 11.1 / 70.4 |

### Test conditions for the paired runs

- **Builds:** DangoFBT 0.1.0 (`acbfea4`), Windows release package. SlimeVR Server 22.0.0-rc.6 (`0f649034`), Steam build 27063005, bundled Java 25.
- **System:** Windows 11 Pro build 26300, Ryzen 9 9950X3D (16 cores, 32 logical processors), GeForce RTX 4070 Ti SUPER, 2560 × 1440 at 100% scaling. SteamVR and games were not running.
- **Window:** Both apps used a 1440 × 900 client area, Simplified Chinese, the home tracker table and a collapsed checklist. Screenshots verified the mesh and floor grid or the disabled preview. Windows reported focus or minimization at each sample.
- **Timing:** Each application started separately with a fresh profile for each workload and preview setting. After warm-up, the sampler ran once per second for 15 seconds in the foreground, then for 15 seconds starting about six seconds after minimization. The 24 measurement windows yielded 360 samples.
- **Input checks:** A local SolarXR client checked four frames before foreground sampling, after minimization and after background sampling. The checks covered online counts, body assignments, tracker rates and rotation changes. DangoFBT's local WebSocket listener was enabled for these checks.
- **Process scope:** The sampler included all application child processes, including Electron and Java for SlimeVR. It excluded the Steam client, Windows desktop compositor, simulator and sampler.
- **Counters:** Memory and VRAM are medians. The private working set excludes shared pages and differs from private committed memory. CPU is the time-weighted share of all 32 logical processors. GPU 3D is the time-weighted utilization of the busiest physical 3D engine after summing the application's processes per engine. VRAM excludes shared GPU memory.

Each condition was sampled once. These short runs measure desktop use, not startup peaks or long-session memory growth. The number of assigned trackers and the input transport differ across workloads, so the tables do not establish a per-tracker cost. UDP simulation does not exercise the USB or radio path.

## Foreground rendering with ten simulated trackers

DangoFBT `f449c8d` ran with ten moving UDP trackers at 100 Hz each. HID was disabled, so this test differs from the comparison above with one physical tracker online.

| 3D preview | Private working set | CPU | GPU 3D | Dedicated VRAM |
|---|---:|---:|---:|---:|
| On | 51.0 MiB | 1.12% | 1.40% | 45.9 MiB |
| Off | 46.7 MiB | 1.05% | 0.80% | 37.3 MiB |

Each row combines two 15-second runs after warm-up on the same PC with the same 1440 × 900 tracker table. SolarXR confirmed motion and 100 TPS on all ten trackers during the minimization check.
