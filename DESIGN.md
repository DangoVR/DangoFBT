# DangoFBT design system and motion

Define semantic tokens in `theme.json` and `src/themes/presets.ts`. Use shared controls from `src/ui/`. `scripts/check_boundaries.py` checks for raw hex colors, direct `nsh/base` imports in pages, and imports of another page's internal modules.

## 1. Color System & Themes

DangoFBT ships 10 original palettes (5 dark + 5 light) inspired by Hanami Dango, Dango Daikazoku, Chocolat Plum, Sakura, and Uji Matcha, paired with colorblind-safe Okabe-Ito/Paul Tol telemetry series and adaptive light/dark chart gridlines:

| Theme ID | Display Name | Appearance | Role & Surface Direction |
|---|---|---|---|
| `dango-dark` *(default)* | Midnight Dango | Dark | Deep charcoal-navy canvas (`#21252B`), cream-ivory ink (`#FFF9F2`), tracking cyan primary (`#36D9D9`), sakura pink accent/special (`#FFB7C5`), coral destructive (`#FF6B8B`). |
| `chocolat-dark` | Chocolat Plum | Dark | Deep warm plum-charcoal canvas (`#1A151B`), plum-slate cards (`#231C24`), soft plum selection wash (`#3E293B`), muted plum-pink primary (`#E89CB8`), warm lilac-ivory ink (`#F2EAF0`). |
| `sakura-dark` | Yozakura | Dark | Warm night-sakura charcoal canvas (`#22191E`), soft rose-slate cards (`#2C2127`), luminous sakura pink primary (`#FF8FB1`), warm blush-white ink (`#FFF4F7`). |
| `matcha-dark` | Uji Matcha | Dark | Deep tea-slate dark green canvas (`#181F1A`), forest-slate cards (`#212B24`), tender matcha green primary (`#95C76A`), crisp mint-ivory ink (`#F4F9F2`). |
| `oled` | OLED Black | Dark | True black canvas (`#000000`) with low-glare surfaces (`#14171C`) and restrained teal highlights (`#28B8B8`) for headset/VR viewing. |
| `hanami` | Hanami Dango | Light | Warm parchment canvas (`#F3ECE3`), crisp ivory cards (`#FFFDF9`), visible warm borders (`#C5B29E`), deep charcoal ink (`#1F242B`), deep teal primary (`#0F7676`), soft slate 3D studio stage (`#3D4550`). |
| `sakura-light` | Sakura Bloom | Light | Soft sakura-tinted canvas (`#F5E9EE`), crisp white cards (`#FFFFFF`), rose-mauve borders (`#C9A8B6`), deep plum ink (`#26171E`), cherry-sakura primary (`#B82C5B`), dusty plum-slate 3D studio stage (`#453944`). |
| `matcha-light` | Matcha Latte | Light | Soft tea-mist canvas (`#EAF1E6`), crisp white cards (`#FFFFFF`), sage borders (`#ACBF9F`), deep forest ink (`#192419`), deep matcha primary (`#396924`), moss-slate 3D studio stage (`#37443B`). |
| `chocolat-light` | Chocolat Cream | Light | Soft taro-blush canvas (`#EFE7F0`), crisp white cards (`#FFFFFF`), plum-taupe borders (`#BDA7C1`), deep plum ink (`#241925`), plum-berry primary (`#853763`), cocoa-plum 3D studio stage (`#3E3644`). |
| `daikazoku` | Dango Daikazoku | Light | Soft pastel lavender canvas (`#ECE7F5`), crisp white cards (`#FFFFFF`), lilac borders (`#B5A7D1`), ink (`#1F1E2C`), berry-rose primary (`#B33260`), lavender-slate 3D studio stage (`#3D3C50`). |

- **Legacy theme migration**: For saved preferences and imported SlimeVR configurations, `normalizeThemeId(...)` maps `light` and `trans` to `hanami`, keeps `oled`, and maps other legacy IDs such as `slime`, `space` and `fox` to `dango-dark`.
- **Status independence**: Brand colors never convey connection health alone; connected, sleeping, disconnected, error, and left/right limb indicators always combine distinct icons/labels with high-contrast semantic tokens.

## 2. Target Platforms & Responsive Breakpoints

| Target Family | Platforms | Layout & Interaction Rules |
|---|---|---|
| **Desktop (Windows, Linux, macOS)** | Win32/Direct2D, GTK 4, AppKit | Custom hidden titlebar (`42px`, `windowDrag`, native window control insets, profile quick-switch), persistent left `Navbar`, right `Sidebar` (`Checklist` ↔ `3D Skeleton` toggle + reset/BVH/pause bar). Breakpoints: **`800px`** (desktop vs compact shell), **`900px`** (settings two-column vs stacked), **`1100px`** (body-part drag/drop vs tap-sheet assignment). |
| **Mobile (Android)** | Android Views (`API 26+`, `targetSdk 37`) | Safe-area insets (top/bottom/landscape, wizard footer, bottom sheets and select menus), `48dp` minimum touch targets, bottom navigation, system `BackHandler`, sheets instead of hover popovers, platform capability gating (`src/lib/platformCapabilities.ts`) hiding desktop-only SteamVR/serial/tray/shortcuts/file-dialog controls, standalone OSC onboarding, and narrow-viewport adaptations across Home, Proportions, and About/Licenses. |
| **iPadOS (bring-up)** | NSH UIKit, iPad idiom | Use the measured window width for the existing compact and wide layouts. Keep mobile feature gates and card defaults at both widths. Android notification and back handling remain Android-only. |

## 3. Typography, Iconography & Audio Rules

- **UI sans**: The default and `Noto Sans` use bundled `Noto Sans SC UI` for Simplified Chinese. Traditional Chinese, Japanese and Korean prefer the corresponding desktop fonts so shared characters keep their local forms. On Linux, install Noto Sans CJK for full coverage. `OpenDyslexic`, `Lexend` and `Ubuntu` stay first when selected. System sans follows the OS. Text scaling (`80%`–`150%`) drives `--type-*` length tokens via `setTheme(...)`.
- **Font inheritance**: NSH theme tokens keep only the first family. The desktop root and popup surfaces use `activeSansStyle()` for the full fallback list. Child views inherit it. Use `font-mono` for fixed-width text (`monospace` on macOS and Linux, `Cascadia Mono` on Windows).
- **Icons**: Use `src/ui/` SVG `Icon` primitives; never use Unicode symbols or emoji as UI icons.
- **Audio cues**: All built-in reset, countdown, and tracking pause/resume cues are pure-code synthesized 24 kHz 16-bit mono PCM Dango marimba/chime/bell tones in `src/desktop/audio.ts` (zero bundled binary audio assets). Users may override any slot (including `chime`, with automatic fallback read from legacy `mew` overrides) in Settings → Interface.

## 4. Motion Inventory

Every state transition uses native NSH transitions/springs and honors system `reducedMotion`:

| Surface / Trigger | Native NSH Motion Tool | Duration / Curve | Reduced Motion Fallback |
|---|---|---|---|
| Button / Tracker Card press & hover | Style transition (`opacity`, background wash, `0.98` scale) | `120ms` ease-out | Opacity/wash only, zero scale |
| Motion on tracker rows, cards and assignment slots | Show one of eight glow levels from the latest motion sample. Never interpolate shadows between levels. | Immediate | No glow |
| Settings sidebar link hover / selection | Background fill only; no press scale or opacity change | Instant | Unchanged |
| Sidebar `Checklist` ↔ `Skeleton 3D` swap | `ShaderTransition` / cross-fade + `LayoutAnimation` | `200ms` ease-in-out | Instant swap |
| Tracker Group / Collapsible expand-collapse | `Collapsible` spring height + chevron rotation | Spring (`damping: 22, stiffness: 260`) | Instant height toggle |
| Dialog / Sheet / Popover open & dismiss | `Dialog` / `Sheet` detent spring + backdrop fade | `180ms` enter / `140ms` exit | `100ms` opacity fade |
| Reset Countdown (`Full` / `Yaw` / `Mounting`) | Native `AnimatedValue` ring progress + synced PCM marimba/chime cue | Exact server countdown `ms` | Numeric countdown + progress bar |
| Finger and toe mounting; glove calibration | Use the mounting countdown for each group. The glove dialog keeps instructions in place during open-hand and fist capture and shows failures next to the retry action. | Shared button, dialog and countdown timing | Static instructions and numeric countdown |
| Onboarding 17-step wizard progression | `NavStack` / step slide + progress bar interpolation | `220ms` ease-out | Cross-fade `100ms` |
| Settings Quick Search (`Mod+K`) | `Dialog` scale `0.96 -> 1.0` + fade | `150ms` ease-out | Instant focus |
| Settings appearance / language selection | Existing `Select` popup motion; update text in place | Control closes without layout animation; keep keyboard focus |
| Motion recordings | The rail or compact More sheet selects the Recordings page. Recording and playback replace the choices in place. Keep the timer and stop action available on other pages during capture. | Shared navigation and button feedback. Update elapsed time without pulsing. | Shared reduced-motion controls |
| Recent recordings | Pair each file and folder with its duration and local recording start. Select the row to replay, the folder to open its directory or × to forget the path. Keep the list in place while loading. | Shared hover, press and focus feedback. Show progress on the folder button and any error below its row. Refresh dates in place when the locale changes. Update order only on return from playback, without animating rows past the pointer. | Shared reduced-motion controls |
| Playback timeline | Keep ticks and operation markers fixed as the playhead moves. Hover or focus a marker to see its time and operation. Select one to pause there. | Shared button feedback and popover motion for grouped markers. Scrubbing previews immediately and seeks on release. No playhead easing on jumps or frame steps. | Manual seeking and stepping work unchanged. |
| Serial console device selection and reconnect | Shared `Select` and button feedback. Update the port label, connection status and available action in place as the device leaves or returns. | No animation on polling updates | Shared reduced-motion behavior |
| Settings overscroll pull-to-switch | Damped `translateY` offset (max `40px`, deadzone `40px` wheel / `14px` touch) + `h-1.5` threshold bar | `150ms` ease-out release snap-back | Release snap-back disabled (`motion-reduce:transition-none`); threshold bar updates directly |
| Mounting method and preparation | Shared button feedback and wizard slide. Hold the standing example during full reset, then show the selected movement when ready. | Existing wizard timing; follow the configured reset delay | Static pose and numeric countdown |
| Step mounting and AutoBone examples | Live 3D movement, replay on request | Step mounting shows a 2 → 1 countdown before a repeat or a supplementary movement. Play one 4.8 s example per attempt. | Keep the countdown and show the key pose. Replay remains available. |
| SteamVR Guided prompt | Centre the movement example or height illustration in the left third and the instructions in the right two thirds. Keep controller targets fixed below both columns. Use cyan for the current cue and a contrasting ring for ray focus. | Play the same 4.8 s movement as the desktop, then hold its key pose. Stop on recording, countdown, cancellation or stale input. A trigger press and release must land on the same button. | Keep the key pose. Change the countdown once a second and show hover and press feedback immediately. |
| Height measurement | During measurement, replace the desktop skeleton and controls with the current pose. Fit the illustration to the remaining height, up to 512 px, with instructions above and Cancel below. | Change the pose when the sensors confirm each step. | Same static illustrations. |
| SteamVR height and AutoBone | Center the instruction panel on the gaze axis. Keep the same controller targets as Guided. | Height uses the desktop illustrations. AutoBone counts down each stage and plays the corresponding desktop example once. | Show the key pose with the same live countdown. |
| Body proportions export format | Existing `Select` popup and selected label; button hover/press use shared controls | Existing control motion | Existing reduced-motion control behavior |
| Body proportions save-location picker | Native system save dialog | Platform-owned | Platform-owned |
| Body proportions import/export result | Inline status below toolbar; clear on next transfer or profile change | Immediate text update so the saved path stays readable | Unchanged |
| VRChat avatar information and tracker destinations | Update ID, scaled eye height, headset height and wrist distance in place. Use the standard dialog for a second output and expand the checklist for a new connected-driver warning. | Existing control, dialog and checklist timing; no animation on live values | Shared reduced-motion behavior |
| Game offsets | Tap a ring or draft dot to select its point and side. Close-up follows just that segment. When enabled, send edits to the game immediately. Save keeps them. Cancel or leaving the editor restores the saved positions. | Drag to orbit without selecting. Move affected dots with the input, without interpolation. Keep the skeleton and camera fixed when editing. | Static examples. Shared reduced-motion behavior for controls. |
| Game proportions | Draw the adjusted torso and limbs in outlined pink over the physical skeleton. Keep original rings and final dots selectable. Offer raised-knee, bent-arm and reaching examples alongside live tracking. Show the save scope when an avatar is recognized. | Adjust lengths and widths in 1% steps and the chest, elbow or knee split in 0.1 cm steps. Show the result immediately. Switching either layer off preserves its values. Switching avatars replaces the draft with the applicable saved proportions. | No automatic posing or camera animation. |
| VR skeleton check | Use the manual proportions dialog. Keep the exit visible while controls scroll. Show live heights separately from the trigger reading. | Use the standard dialog motion. In the headset, anchor the skeleton, tracker dots and controller point to the room. | Respect reduced dialog motion. Update tracking and readings without interpolation. |
| Avatar profiles | Keep the current avatar, save scope and last saved VRChat modes beside the game controls. Select a saved set to copy it or confirm removal. Announce a model change in place. | Standard select, dialog and button feedback. Never animate between unrelated models. | Shared reduced-motion controls. |
| Standing and eye height | Show the saved stature separately from the eye measurement. Preview the effect of recalculating lengths before confirmation. | Shared form and confirmation dialog motion. Update measurements in place. | Static readings and reduced dialog motion. |
| VR comparison and joint measurements | Show sample count, spread and side differences with each proposal. In preview, compare the pink proposal against the cyan physical skeleton in place of the game and binding layers. | Restore layer switches on exit. New marks revoke confirmation. Keep the stop button outside the scroll area. | No layer animation. |
| Replay comparison | Keep both skeletons on the same playback clock. Switch the comparison proportions without moving the playhead or camera. | Shared selection feedback. Apply changes on the current replay frame, including when paused. | Instant pose changes and manual frame stepping. |
| App updates (`AppUpdateDialog`, `Settings -> About` card & `TopBar` indicator) | Auto-open `AppUpdateDialog` once per newly discovered version after startup checks (suppressed during full onboarding wizard, re-openable via `TopBar` pill or on background download completion); render Markdown release notes, determinate byte progress, and deferred SteamVR OpenVR driver notice in place; reuse shared `Button`, `Select`, `Switch`, `Progress`, and `Dialog` motion. | Shared control, progress, and dialog timing; no animation on byte-progress updates | Shared reduced-motion behavior (`Dialog` opacity fade, static progress updates) |
| Announcement center (`AnnouncementCenterDialog` & `TopBar` bell badge) | TopBar bell button with numeric unread badge opens a Master-Detail modal (stacked list/detail on compact widths) with unread/read grouping, explicit mark-read controls, and safe `https://`-only Markdown rendering. | Shared `Dialog` and `Button` timing; scroll resets on item switch without list animation | Shared reduced-motion behavior (`Dialog` opacity fade) |
