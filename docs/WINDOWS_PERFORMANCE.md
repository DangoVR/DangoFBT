# Windows resource use: DangoFBT and SlimeVR Server

On 2026-12-18, with nine physical trackers online and the 3D preview visible, DangoFBT used **51.5 MiB** of private resident memory and SlimeVR Server used **569.1 MiB**. After minimizing the windows, the figures were **15.7 MiB** and **492.1 MiB**. Both applications continued receiving tracker data.

The comparison below uses DangoFBT `acbfea4`. With ten simulated trackers moving at 100 Hz, this build used less CPU but more GPU time and dedicated video memory than SlimeVR with the preview visible. A [separate test of the optimized Windows build](#foreground-rendering-with-ten-simulated-trackers) shows foreground usage with the preview on and off.

## Results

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

## Test conditions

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
