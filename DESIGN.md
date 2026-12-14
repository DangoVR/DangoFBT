# DESIGN.md — DangoFBT Native Shell Design System & Motion Inventory

Normative UI specification for **DangoFBT** (by DangoVR). Semantic tokens live in `theme.json` and `src/themes/presets.ts` (10 original WCAG AA-verified DangoFBT palettes: 5 dark + 5 light), shared controls live in `src/ui/`, and boundary rules (no raw hex in `src/pages/` or `src/ui/`, no direct `nsh/base` or sibling-page internal imports) are enforced by `scripts/check_boundaries.py`.

## 1. Color System & Themes

DangoFBT ships 10 original palettes (5 dark + 5 light) inspired by Hanami Dango, Dango Daikazoku, Chocolat Plum, Sakura, and Uji Matcha, paired with colorblind-safe Okabe-Ito/Paul Tol telemetry series and adaptive light/dark chart gridlines:

| Theme ID | Display Name | Appearance | Role & Surface Direction |
|---|---|---|---|
| `dango-dark` *(default)* | Midnight Dango | Dark | Deep charcoal-navy canvas (`#21252B`), cream-ivory ink (`#FFF9F2`), tracking cyan primary (`#36D9D9`), sakura pink accent/special (`#FFB7C5`), coral destructive (`#FF6B8B`). |
| `chocolat-dark` | Chocolat Plum | Dark | Deep warm plum-charcoal canvas (`#1A151B`), plum-slate cards (`#231C24`), soft plum selection wash (`#3E293B`), muted plum-pink primary (`#E89CB8`), warm lilac-ivory ink (`#F2EAF0`). |
| `sakura-dark` | Yozakura | Dark | Warm night-sakura charcoal canvas (`#22191E`), soft rose-slate cards (`#2C2127`), luminous sakura pink primary (`#FF8FB1`), warm blush-white ink (`#FFF4F7`). |
| `matcha-dark` | Uji Matcha | Dark | Deep tea-slate dark green canvas (`#181F1A`), forest-slate cards (`#212B24`), tender matcha green primary (`#95C76A`), crisp mint-ivory ink (`#F4F9F2`). |
| `oled` | OLED Black | Dark | True black canvas (`#000000`) with low-glare surfaces (`#14171C`) and restrained teal highlights (`#28B8B8`) for headset/VR viewing. |
| `hanami` | Hanami Dango | Light | Warm cream-ivory canvas (`#FFF9F2`), deep charcoal ink (`#21252B`), deep teal primary (`#128080`), soft sakura accent wash (`#FADCE3`). |
| `sakura-light` | Sakura Bloom | Light | Soft sakura-blush canvas (`#FFF5F8`), deep plum-charcoal ink (`#2B1B22`), cherry-sakura primary (`#C43464`), sakura petal accent wash (`#FCDCE7`). |
| `matcha-light` | Matcha Latte | Light | Soft tea-cream canvas (`#F6FAF3`), deep forest ink (`#1D281D`), deep matcha primary (`#42732B`), soft matcha milk accent wash (`#DFEDD6`). |
| `chocolat-light` | Chocolat Cream | Light | Soft taro-cream canvas (`#F9F4F8`), deep plum ink (`#281D29`), plum-berry primary (`#8F3F6B`), soft lavender-plum accent wash (`#EEDCEB`). |
| `daikazoku` | Dango Daikazoku | Light | Soft pastel lavender-ivory canvas (`#F6F3FA`), ink (`#232230`), berry-rose primary (`#BD3B69`), sky-blue accent wash (`#DCEBFA`). |

- **Legacy theme migration**: Persisted `ui_preferences.json` or imported official configs normalize automatically via `normalizeThemeId(...)` (`light` / `trans` → `hanami`, `oled` → `oled`, all other legacy IDs such as `slime` / `space` / `fox` → `dango-dark`).
- **Status independence**: Brand colors never convey connection health alone; connected, sleeping, disconnected, error, and left/right limb indicators always combine distinct icons/labels with high-contrast semantic tokens.

## 2. Target Platforms & Responsive Breakpoints

| Target Family | Platforms | Layout & Interaction Rules |
|---|---|---|
| **Desktop (Tier 1: Windows, Linux; compile-verified: macOS)** | Win32/Direct2D, GTK 4, AppKit | Custom hidden titlebar (`42px`, `windowDrag`, native window control insets, profile quick-switch), persistent left `Navbar`, right `Sidebar` (`Checklist` ↔ `3D Skeleton` toggle + reset/BVH/pause bar). Breakpoints: **`800px`** (desktop vs compact shell), **`900px`** (settings two-column vs stacked), **`1100px`** (body-part drag/drop vs tap-sheet assignment). |
| **Mobile (Android, emulator-verified)** | Android Views (`API 26+`, `targetSdk 37`) | Safe-area insets (top/bottom/landscape, wizard footer, bottom sheets and select menus), `48dp` minimum touch targets, bottom navigation, system `BackHandler`, sheets instead of hover popovers, platform capability gating (`src/lib/platformCapabilities.ts`) hiding desktop-only SteamVR/serial/tray/shortcuts/file-dialog controls, standalone OSC onboarding, and narrow-viewport adaptations across Home, Proportions, and About/Licenses. |

## 3. Typography, Iconography & Audio Rules

- **UI sans**: Bundled `Noto Sans SC UI` default, with user-selectable accessibility fonts (`OpenDyslexic`, `Lexend`, `Ubuntu`, `Noto Sans`, system sans). Dynamic UI text scaling (`80%`–`150%`) drives `--type-*` length tokens via `setTheme(...)`.
- **Monospace caveat**: `font-mono` defaults to `monospace` on macOS/Linux and `Cascadia Mono`, `Consolas` on Windows. NSH 0.7.2 passes only the first family of a theme font token to the renderer, so non-Windows defaults must not rely on a later fallback.
- **Icons**: Use `src/ui/` SVG `Icon` primitives; never use Unicode symbols or emoji as UI icons.
- **Audio cues**: All built-in reset, countdown, and tracking pause/resume cues are pure-code synthesized 24 kHz 16-bit mono PCM Dango marimba/chime/bell tones in `src/desktop/audio.ts` (zero bundled binary audio assets). Users may override any slot (including `chime`, with automatic fallback read from legacy `mew` overrides) in Settings → Interface.

## 4. Motion Inventory

Every state transition uses native NSH transitions/springs and honors system `reducedMotion`:

| Surface / Trigger | Native NSH Motion Tool | Duration / Curve | Reduced Motion Fallback |
|---|---|---|---|
| Button / Tracker Card press & hover | Style transition (`opacity`, background wash, `0.98` scale) | `120ms` ease-out | Opacity/wash only, zero scale |
| Settings sidebar link hover / selection | Background fill only; no press scale or opacity change | Instant | Unchanged |
| Sidebar `Checklist` ↔ `Skeleton 3D` swap | `ShaderTransition` / cross-fade + `LayoutAnimation` | `200ms` ease-in-out | Instant swap |
| Tracker Group / Collapsible expand-collapse | `Collapsible` spring height + chevron rotation | Spring (`damping: 22, stiffness: 260`) | Instant height toggle |
| Dialog / Sheet / Popover open & dismiss | `Dialog` / `Sheet` detent spring + backdrop fade | `180ms` enter / `140ms` exit | `100ms` opacity fade |
| Reset Countdown (`Full` / `Yaw` / `Mounting`) | Native `AnimatedValue` ring progress + synced PCM marimba/chime cue | Exact server countdown `ms` | Numeric countdown + progress bar |
| Onboarding 17-step wizard progression | `NavStack` / step slide + progress bar interpolation | `220ms` ease-out | Cross-fade `100ms` |
| Settings Quick Search (`Mod+K`) | `Dialog` scale `0.96 -> 1.0` + fade | `150ms` ease-out | Instant focus |
| Settings appearance / language selection | Existing `Select` popup motion; update text in place | Control closes without layout animation; keep keyboard focus |
| Settings overscroll pull-to-switch | Damped `translateY` offset (max `40px`, deadzone `40px` wheel / `14px` touch) + `h-1.5` threshold bar | `150ms` ease-out release snap-back | Release snap-back disabled (`motion-reduce:transition-none`); threshold bar updates directly |
| Mounting method and preparation | Shared button feedback and wizard slide. Hold the standing example during full reset, then show the selected movement when ready. | Existing wizard timing; follow the configured reset delay | Static pose and numeric countdown |
| Step mounting and AutoBone examples | Live 3D movement, replay on request | Step mounting shows a 2 → 1 countdown before a repeat or a supplementary movement. Play one 4.8 s example per attempt. | Keep the countdown and show the key pose. Replay remains available. |
| Body proportions export format | Existing `Select` popup and selected label; button hover/press use shared controls | Existing control motion | Existing reduced-motion control behavior |
| Body proportions save-location picker | Native system save dialog | Platform-owned | Platform-owned |
| Body proportions import/export result | Inline status below toolbar; clear on next transfer or profile change | Immediate text update so the saved path stays readable | Unchanged |
| VRChat avatar information and tracker destinations | Update ID, scaled eye height, headset height and wrist distance in place. Use the standard dialog for a second output and expand the checklist for a new connected-driver warning. | Existing control, dialog and checklist timing; no animation on live values | Shared reduced-motion behavior |
