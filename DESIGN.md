# DangoFBT design system and motion

Define semantic tokens in `theme.json` and `src/themes/presets.ts`. Use shared controls from `src/ui/`. `scripts/check_boundaries.py` checks for raw hex colors, direct `nsh/base` imports in pages, and imports of another page's internal modules.

## 1. Color system and themes

DangoFBT ships 10 palettes (5 dark and 5 light) inspired by Hanami Dango, Dango Daikazoku, Chocolat Plum, Sakura, and Uji Matcha, paired with colorblind-safe Okabe-Ito and Paul Tol telemetry series and adaptive light and dark chart gridlines.

| Theme ID | Display name | Appearance | Role and surface direction |
|---|---|---|---|
| `dango-dark` *(default)* | Midnight Dango | Dark | Deep charcoal-navy canvas (`#21252B`), cream-ivory ink (`#FFF9F2`), tracking cyan primary (`#36D9D9`), sakura pink special (`#FFB7C5`), coral destructive (`#FF6B8B`). |
| `chocolat-dark` | Chocolat Plum | Dark | Deep warm plum-charcoal canvas (`#1A151B`), plum-slate cards (`#231C24`), soft plum selection wash (`#3E293B`), muted plum-pink primary (`#E89CB8`), warm lilac-ivory ink (`#F2EAF0`). |
| `sakura-dark` | Yozakura | Dark | Warm night-sakura charcoal canvas (`#22191E`), soft rose-slate cards (`#2C2127`), luminous sakura pink primary (`#FF8FB1`), warm blush-white ink (`#FFF4F7`). |
| `matcha-dark` | Uji Matcha | Dark | Deep tea-slate dark green canvas (`#181F1A`), forest-slate cards (`#212B24`), tender matcha green primary (`#95C76A`), crisp mint-ivory ink (`#F4F9F2`). |
| `oled` | OLED Black | Dark | True black canvas (`#000000`) with low-glare surfaces (`#14171C`) and restrained teal highlights (`#28B8B8`) for headset and VR viewing. |
| `hanami` | Hanami Dango | Light | Warm parchment canvas (`#F3ECE3`), crisp ivory cards (`#FFFDF9`), visible warm borders (`#C5B29E`), deep charcoal ink (`#1F242B`), deep teal primary (`#0F7676`), soft slate 3D studio stage (`#3D4550`). |
| `sakura-light` | Sakura Bloom | Light | Soft sakura-tinted canvas (`#F5E9EE`), crisp white cards (`#FFFFFF`), rose-mauve borders (`#C9A8B6`), deep plum ink (`#26171E`), cherry-sakura primary (`#B82C5B`), dusty plum-slate 3D studio stage (`#453944`). |
| `matcha-light` | Matcha Latte | Light | Soft tea-mist canvas (`#EAF1E6`), crisp white cards (`#FFFFFF`), sage borders (`#ACBF9F`), deep forest ink (`#192419`), deep matcha primary (`#396924`), moss-slate 3D studio stage (`#37443B`). |
| `chocolat-light` | Chocolat Cream | Light | Soft taro-blush canvas (`#EFE7F0`), crisp white cards (`#FFFFFF`), plum-taupe borders (`#BDA7C1`), deep plum ink (`#241925`), plum-berry primary (`#853763`), cocoa-plum 3D studio stage (`#3E3644`). |
| `daikazoku` | Dango Daikazoku | Light | Soft pastel lavender canvas (`#ECE7F5`), crisp white cards (`#FFFFFF`), lilac borders (`#B5A7D1`), ink (`#1F1E2C`), berry-rose primary (`#B33260`), lavender-slate 3D studio stage (`#3D3C50`). |

- **Legacy theme migration.** For saved preferences and imported SlimeVR configurations, `normalizeThemeId(...)` maps `light` and `trans` to `hanami`, keeps `oled`, and maps other legacy IDs such as `slime`, `space`, and `fox` to `dango-dark`.
- **Status independence.** Brand colors never convey connection health alone. Connected, sleeping, disconnected, error, and left or right limb indicators always combine distinct icons or labels with high-contrast semantic tokens.

## 2. Target platforms and responsive breakpoints

| Target family | Platforms | Layout and interaction rules |
|---|---|---|
| **Desktop (Windows, Linux, macOS)** | Win32 and Direct2D, GTK 4, AppKit | Custom hidden titlebar (`42px`, `windowDrag`, native window control insets, profile quick-switch), persistent left `Navbar`, and right `Sidebar` (`Checklist` and `3D skeleton` toggle plus reset, BVH, and pause bar). Breakpoints: **`800px`** (desktop vs. compact shell), **`900px`** (settings two-column vs. stacked), **`1100px`** (body-part drag-and-drop vs. tap-sheet assignment). |
| **Mobile (Android)** | Android Views (`API 26+`, `targetSdk 37`) | Safe-area insets (top, bottom, horizontal orientation, wizard footer, bottom sheets, and select menus), `48dp` minimum touch targets, bottom navigation, system `BackHandler`, sheets instead of hover popovers, platform capability gating (`src/lib/platformCapabilities.ts`) hiding desktop-only SteamVR, serial, tray, shortcut, and file-dialog controls, standalone OSC onboarding, and narrow-viewport adaptations across Home, Proportions, and About and Licenses. |
| **iPadOS (bring-up)** | NSH UIKit, iPad idiom | Uses the measured window width for the existing compact and wide layouts. Keeps mobile feature gates and card defaults at both widths. Android notification and back handling remain Android-only. |

## 3. Typography, iconography, and audio rules

- **UI sans.** The default and `Noto Sans` use bundled `Noto Sans SC UI` for Simplified Chinese. Traditional Chinese, Japanese, and Korean prefer the corresponding desktop fonts so shared characters keep their local forms. On Linux, install Noto Sans CJK for full coverage. `OpenDyslexic`, `Lexend`, and `Ubuntu` stay first when selected. System sans follows the OS. Text scaling (`80%` to `150%`) drives `--type-*` length tokens via `setTheme(...)`.
- **Font inheritance.** NSH theme tokens keep only the first family. The desktop root and popup surfaces use `activeSansStyle()` for the full fallback list, and child views inherit it. Use `font-mono` for fixed-width text (`monospace` on macOS and Linux, `Cascadia Mono` on Windows).
- **Icons.** Use `src/ui/` SVG `Icon` components. Never use Unicode symbols or emoji as UI icons.
- **Audio cues.** All built-in reset, countdown, and tracking pause or resume cues are synthesized 48 kHz 16-bit mono PCM marimba, chime, and bell tones in `src/desktop/audio.ts` (zero bundled binary audio assets). Users may override any slot (including `chime`, with fallback read from legacy `mew` overrides) in **Settings → Behaviour**.

## 4. Motion inventory

Every state transition uses native NSH transitions or springs and honors system `reducedMotion`.

| Surface or trigger | Native NSH motion tool | Duration or curve | Reduced-motion fallback |
|---|---|---|---|
| Button and tracker card press and hover | Style transition (`opacity`, background wash, `0.98` scale) | `120ms` ease-out | Opacity and wash only, zero scale |
| Tracker port conflict at startup | Shared button feedback for retry and closing SlimeVR Server. Update the port owner, progress and errors in place. | Standard button timing, immediate status changes | Shared reduced-motion buttons, static status text |
| Motion on tracker rows, cards, assignment slots, and Devices workspace tracker cards (Overview, Receiver details, Calibration, Firmware OTA) | Discrete 8-level glow from latest motion sample; never interpolate shadows | Immediate | Static crisp highlight outline (`borderColor` and unblurred ring, no multi-step blur halo) |
| Settings sidebar link hover and selection | Background fill only; no press scale or opacity change | Instant | Unchanged |
| Sidebar `Checklist` and `3D skeleton` swap | `LayoutAnimation` (`opacity`) | `160ms` ease-in-out | Instant swap |
| Desktop pane resize handles (Home sidebar, Settings menu, Body Proportions 3D preview) and Home sidebar toggle | `LayoutAnimation` on Home hide or show; handle pill color transition (`120ms` ease-out); immediate width tracking during drag | `160ms` ease-in-out on hide or show; immediate drag and double-click or `Home` reset (`320px` Home, `224px` Settings, `384px` 3D preview) | Skip `LayoutAnimation`; instant hide or show, handle state, and drag |
| Tracker group and `Collapsible` expand or collapse | `Collapsible` spring height and chevron rotation | Spring (`damping: 22, stiffness: 260`) | Instant height toggle |
| `Dialog` open and dismiss | Native `Dialog` presentation and scrim backdrop (`src/ui/Overlays.tsx`) | `animation="slide"` by default | `animation="fade"` (or `"none"` when explicitly set) |
| `Sheet` open and dismiss | Native `Sheet` drag, detents, and scrim backdrop (`src/ui/Overlays.tsx`) | Platform-owned native sheet detents | Platform-owned reduced motion |
| `Popover` and `Tooltip` open and dismiss | Style transition (`opacity` on both, `scale-95` on `Popover` only, in `src/ui/styles.ts`) | `180ms` ease-out enter, `140ms` ease-in exit | `100ms` opacity fade, no scaling |
| Reset countdown (`Full`, `Yaw`, `Mounting`) | Linear `Progress` bar, `border-ring` button highlight, `${seconds}s` button label, and synced 48 kHz PCM cues (`src/lib/resetCountdown.ts`) | Exact server countdown in `ms` | Numeric countdown and static progress bar |
| Finger and toe mounting; glove calibration | Shared mounting countdown, button, and dialog motion; glove instructions stay in place | Shared button, dialog, and countdown timing | Static instructions and numeric countdown |
| Onboarding stages | `createMotion` (`fadeInRight` forward, `fadeInLeft` back) and `LayoutAnimation` for stage changes. The compact stage picker uses `Sheet`. | `220ms` ease-out | `fadeIn` (`100ms` ease-out), skip `LayoutAnimation` |
| Proportion guide and symptom selection | Shared `Dialog` or compact `Sheet`. Scroll to the selected control and briefly outline it in the primary color. | Shared overlay timing, static outline | Reduced overlay motion, immediate scroll and static outline |
| Game offset editor | Switch between proportions and binding points with shared selection feedback. Expand saved profiles and VRChat settings with `Collapsible`. | Shared control and panel timing | Instant selection and panel changes |
| Settings Quick Search (`Mod+K`) | Standard `Dialog` (`animation="fade"`, `src/components/QuickSearchDialog.tsx`) | Standard `Dialog` fade | `animation="none"`, instant focus |
| Settings appearance and language selection | Existing `Select` popup motion; update text in place | Control closes without layout animation; keep keyboard focus | Unchanged |
| Mocap and VMC | Shared switch, button, and path dialog feedback across Settings, Home, and VR mode. BVH status and errors update in place. | Standard control and dialog timing, no animation on status updates | Shared reduced-motion controls |
| Motion recordings | Shared navigation and button feedback; recording and playback swap in place | Shared control timing; elapsed time updates without pulsing | Shared reduced-motion controls |
| Recent recordings | Shared row hover, press, and focus feedback; list stays in place while loading | Immediate in-place status and date refresh; reorder only on return from playback without row animation | Shared reduced-motion controls |
| Playback timeline | Shared button feedback and popover motion for grouped markers; fixed ticks and markers | Immediate scrub preview; seek on release; no playhead easing on jumps or frame steps | Manual seeking and stepping unchanged |
| Device console selection, command history popover, and reconnect | Shared `Select`, `Popover`, and button feedback; in-place port, history, and status updates | `180ms` / `140ms` popover transitions; no animation on polling or history recall updates | Shared reduced-motion controls |
| Settings overscroll pull-to-switch | Damped `translateY` offset (max `40px`, deadzone `40px` wheel or `14px` touch) and `h-1.5` threshold bar | `150ms` ease-out release snap-back | Release snap-back disabled (`motion-reduce:transition-none`); direct threshold bar update |
| Mounting method and preparation | Shared button feedback and onboarding step transition | Existing wizard timing and configured reset delay | Static pose and numeric countdown |
| Step mounting and AutoBone examples | Live 3D movement replay on request | 2 to 1 countdown before repeat or supplementary movement; one 4.8 s example per attempt | Keep countdown and static key pose; replay remains available |
| SteamVR Guided prompt | Centered movement example or height illustration with fixed controller targets | Same 4.8 s movement as desktop, then hold key pose; stop on recording, countdown, cancel, or stale input | Hold static key pose; 1 s countdown updates; immediate hover and press feedback |
| Height measurement | Static pose illustrations swap in place (fit up to `512px`) | Pose changes when sensors confirm each step | Same static illustrations |
| SteamVR height and AutoBone | Gaze-centered instruction panel with Guided controller targets | Desktop illustrations for height; stage countdown and one desktop example for AutoBone | Static key pose with live countdown |
| Body proportions export format | Existing `Select` popup and shared button feedback | Existing control motion | Existing reduced-motion controls |
| Body proportions save-location picker | Native system save dialog | Platform-owned | Platform-owned |
| Body proportions import and export result | Inline status below toolbar; clears on next transfer or profile change | Immediate text update | Unchanged |
| VRChat avatar info and tracker destinations | In-place text updates, standard dialog, and checklist expansion | Existing control, dialog, and checklist timing; no animation on live values | Shared reduced-motion controls |
| Game offsets | Workspace mode uses the shared resizable `384px` preview pane (`PaneResizeHandle`). `LayoutAnimation` on compact preview collapse and right-pane tab switch; standard `AlertDialog` and countdown buttons. | Immediate dot movement and drag orbit without interpolation; `160ms` ease-in-out `LayoutAnimation` | Static examples; skip `LayoutAnimation`; shared reduced-motion controls |
| Game proportions | Immediate 3D overlay updates in 1% length or width steps and 0.1 cm split steps | Immediate update without interpolation | No automatic posing or camera animation |
| Body proportions workspace and scaled split layout | Shared `Tabs` sliding indicator and `LayoutAnimation` on compact preview collapse or VR panel docking | `160ms` ease-in-out `LayoutAnimation` and shared `Tabs` timing | Skip `LayoutAnimation`; static tab selection and instant pane toggles |
| Quick leg measure (3-point and room floor) | Shared switch, button countdown, and live-tilt indicator (`20°` to `35°` tilt, `1.5` to `3.0 cm` spread) | Shared countdown timing; static tilt dot updates without pulsing | Static status updates and numeric countdowns |
| VR skeleton check and 3D tape measure | `LayoutAnimation` for docked pane and global bottom-bar strip changes in `MainLayout`, shared `Tabs` sliding indicator, compact `Toggle` layer chips, and global `Dialog` on non-docked routes or compact viewports; headset 3D ruler and midpoint centimeter pill anchor to room space | `160ms` ease-in-out `LayoutAnimation`; no interpolation on headset skeleton, dots, or tape | Reduced dialog motion; skip `LayoutAnimation`; uninterpolated tracking and tape updates |
| Avatar profiles | Standard `Select`, `Dialog`, and button feedback; in-place model-change announcement | Shared control timing; never animate between unrelated models | Shared reduced-motion controls |
| Standing and eye height | Shared form and confirmation dialog motion | Shared dialog timing; in-place measurement updates | Static readings and reduced dialog motion |
| VR comparison and joint measurements | In-place preview layer swap (pink proposal over cyan physical skeleton) | Instant layer swap; no layer animation | No layer animation |
| Replay comparison | Shared selection feedback on shared playback clock | Immediate swap on current replay frame, including while paused | Instant pose changes and manual frame stepping |
| App updates (`AppUpdateDialog`, **Settings → About & Updates**, `TopBar` indicator) | Shared `Button`, `Select`, `Switch`, `Progress`, and `Dialog` motion; in-place release notes and progress | Shared control and dialog timing; no animation on byte-progress updates | `Dialog` opacity fade and static progress updates |
| Announcement center (`AnnouncementCenterDialog` and `TopBar` bell badge) | Shared `Dialog` and `Button` motion | Shared `Dialog` and `Button` timing; scroll resets on item switch without list animation | `Dialog` opacity fade |
| Remote receivers ([HID forwarding](docs/HID_FORWARDING.md)) | Shared `Tabs` indicator, switch, and button feedback; system confirmation for forgetting a device. Keep **Stop** accessible at all times, require comparing the eight-character verification code before granting USB control, and show network loss separately from receiver radio loss. | `120ms` control feedback; in-place peer-keyed status and metric updates; no drag gesture or continuous animation | Shared reduced-motion controls; static status text and numbers |
| Devices workspace (`DevicesWorkspacePage`, `PairingDialog`, `ReceiverBatchCommandsDialog`, `ChannelPanel`, `CalibrationTab`, `FirmwareTab`, `DevToolsTab`) and Home receiver quick power controls | Shared `Tabs` indicator, `Dialog`, `Popover`, `Tooltip`, `Collapsible`, `Progress`, `LayoutAnimation` (`160ms` ease-in-out on channel panel toggle), and `AlertDialog` confirmations; `warning` and `destructive` button variants with matched icon tones; in-place interactive RSSI hover crosshair and severity bars, native 60 Hz 3D calibration overlays (`accel18`, `magSphere`, `gyroAxis` in `Viewport3D`), thermal curves, VQF replay plots, top-promoted active transfer progress, and terminal calibration banners that hide `Progress` and auto-dismiss after observation stops (`4s` on clean apply, `6s` on warning, failure, or rejection) | `120ms` control feedback; `160ms` ease-in-out `LayoutAnimation`; `180ms` / `140ms` popover transitions; immediate pointer crosshair and uninterpolated 3D coverage updates | Shared reduced-motion controls; skip `LayoutAnimation`; static bars, progress, and dialog fade |
