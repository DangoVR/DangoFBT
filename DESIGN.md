# DESIGN.md — SlimeVR Native Shell Design System & Motion Inventory

Normative UI specification for `slimevr-rust`. Establish `theme.json` + `src/ui/` and verify light/dark + desktop/mobile states before building feature screens in `src/pages/`.

## 1. Target Platforms & Responsive Breakpoints

| Target Family | Platforms | Layout & Interaction Rules |
|---|---|---|
| **Desktop (Tier 1: Windows, Linux; compile-verified: macOS)** | Win32/Direct2D, GTK 4, AppKit | Custom hidden titlebar (`42px`, `windowDrag`, native window control insets, profile quick-switch), persistent left `Navbar`, right `Sidebar` (`Checklist` ↔ `3D Skeleton` toggle + reset/BVH/pause bar). Breakpoints: **`800px`** (desktop vs compact shell), **`900px`** (settings two-column vs stacked), **`1100px`** (body-part drag/drop vs tap-sheet assignment). |
| **Mobile (planned: Android)** | Android Views (`API 26+`) | Target design: safe-area insets, `48dp` minimum touch targets, bottom navigation, system back, sheets instead of hover popovers, and no desktop-only SteamVR runtime quiz or global keybinds. Compact desktop layout does not imply Android runtime support. |

## 2. Theme Palettes & Semantic Tokens

Upstream `gui/app/tailwind.config.ts` defines **10 user-selectable themes** (`slime`, `space`, `oled`, `light`, `fire`, `citrus`, `trans`, `asexual`, `snep`, `fox`).
- Map all 10 palettes to NSH `setTheme(...)` presets over semantic tokens in `theme.json`:
  - Surfaces & text: `background`, `foreground`, `card`, `card-foreground`, `popover`, `popover-foreground`, `muted`, `muted-foreground`, `border`, `input`, `ring`.
  - Brand & status: `primary`, `primary-foreground`, `secondary`, `accent`, `destructive`, `success`, `warning`, `special`, `assign-left`, `assign-right`.
- **Typography**: Bundled `Noto Sans SC UI` is the default UI sans, with user-selectable accessibility fonts (`OpenDyslexic`, `Lexend`, `Ubuntu`, `Noto Sans`, system sans). Fixed-width views use `font-mono`, independent of the appearance font. It defaults to `monospace` (AppKit's monospaced system font on macOS and Pango's configured monospace on Linux). Windows retains the `Cascadia Mono`, `Consolas` preference list. NSH 0.7.2 only passes the first family of a theme font token to the renderer, so non-Windows defaults must not depend on a later fallback. Dynamic UI text scaling (`80%`–`150%`) drives the `type-xs`, `type-sm`, `type-base`, `type-lg`, `type-xl`, and `type-2xl` length tokens via `theme.json` + `setTheme(...)` (`text-(length:--type-*)`).
- **Zero raw hex / palette classes** in `src/ui/` or `src/pages/`: all colors come from semantic tokens (data-driven bone/chart series colors use dedicated chart/bone tokens).

## 3. Shared `src/ui/` Component Library (Built on `nsh/base`)

Every feature page composes ONLY these app-owned controls (never unstyled `nsh/base` directly):
- `Button`, `IconButton`, `Toggle`, `ResetActionBar` (variants: `primary`, `secondary`, `ghost`, `destructive`; sizes: `sm`, `md`, `lg`; visible `active:` press feedback + `focus-visible:` ring)
- `Switch`, `Checkbox`, `RadioGroup`, `Slider`, `NumberInput`, `Input`, `KeybindRecorder`
- `Select`, `Combobox`, `Command` (used for localized Settings Quick Search `Mod+K`)
- `SidebarLink` (desktop Settings navigation; selected and hovered rows use `bg-accent`, keyboard focus adds a 1px `ring`-colored outline just outside the row)
- `Tabs`, `Accordion`, `Collapsible`, `Card`, `Badge`, `Progress`, `StatusDot`
- `Dialog`, `AlertDialog`, `Sheet`, `Popover`, `Tooltip`, `ToastStack`
- `Icon` (unified SVG icon set + body-part SVG diagrams; never Unicode characters or emoji as UI icons)
- `RichLocalizedText` (renders `FluentI18n` span arrays from Rust, turning `<docs>` / `<discord>` tags into accessible `Link` spans)

## 4. Motion Inventory

Every state transition uses native NSH transitions/springs and honors system `reducedMotion`:

| Surface / Trigger | Native NSH Motion Tool | Duration / Curve | Reduced Motion Fallback |
|---|---|---|---|
| Button / Tracker Card press & hover | Style transition (`opacity`, background wash, `0.98` scale) | `120ms` ease-out | Opacity/wash only, zero scale |
| Settings sidebar link hover / selection | Background fill only; no press scale or opacity change | Instant | Unchanged |
| Sidebar `Checklist` ↔ `Skeleton 3D` swap | `ShaderTransition` / cross-fade + `LayoutAnimation` | `200ms` ease-in-out | Instant swap |
| Tracker Group / Collapsible expand-collapse | `Collapsible` spring height + chevron rotation | Spring (`damping: 22, stiffness: 260`) | Instant height toggle |
| Dialog / Sheet / Popover open & dismiss | `Dialog` / `Sheet` detent spring + backdrop fade | `180ms` enter / `140ms` exit | `100ms` opacity fade |
| Reset Countdown (`Full` / `Yaw` / `Mounting`) | Native `AnimatedValue` ring progress + synced `.ogg` tick | Exact server countdown `ms` | Numeric countdown + progress bar |
| Onboarding 17-step wizard progression | `NavStack` / step slide + progress bar interpolation | `220ms` ease-out | Cross-fade `100ms` |
| Settings Quick Search (`Mod+K`) | `Dialog` scale `0.96 -> 1.0` + fade | `150ms` ease-out | Instant focus |
| Settings appearance / language selection | Existing `Select` popup motion; update text in place | Control closes without layout animation; keep keyboard focus |
