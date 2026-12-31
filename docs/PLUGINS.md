# Writing DangoFBT plugins

DangoFBT supports UI and control-plane plugins via **NSH extensions** (Host API **`2.0`**).
The plugin contract is declared in [`sdk/dango-plugin-api.d.ts`](../sdk/dango-plugin-api.d.ts)
and [`sdk/dango-plugin-ui.d.ts`](../sdk/dango-plugin-ui.d.ts), and a minimal starter template
lives in [`examples/plugin-template/`](../examples/plugin-template/).

## Official first-party extensions

DangoFBT ships its SlimeNRF device-management and developer-diagnostics surfaces as first-party
NSH extensions under `extensions/`:

- [`extensions/slimenrf-manager/`](../extensions/slimenrf-manager/) (`dev.dangovr.dangofbt.slimenrf`): RF
  channel management, RSSI spectrum scan, sensor calibration guides, and SlimeNRF custom commands.
- [`extensions/slimenrf-devtools/`](../extensions/slimenrf-devtools/) (`dev.dangovr.dangofbt.slimenrf.devtools`):
  desktop HID packet log, raw sensor capture, and offline VQF replay.

Packaged desktop builds bundle signed `.nshpkg` artifacts for both official extensions and
preinstall or upgrade them into NSH's extension store on launch after syncing the certificate
revocation list. Users can disable or explicitly uninstall either official extension from
**Settings → Plugins**; explicit uninstalls are persisted so subsequent launches and Tier 1
Extension OTA do not reinstall them unless the user manually installs a package again. When an
official extension is not yet installed (and neither disabled nor explicitly uninstalled), Tier 1
Extension OTA also discovers and stages signed updates from
`<update-origin>/extensions/<id>/latest.json`.

For local development, run [`scripts/dev.sh`](../scripts/dev.sh) to launch `nsh run .` with both
official extensions hot-loaded from source (`--extension extensions/slimenrf-manager --extension
extensions/slimenrf-devtools`). Use [`scripts/build-extensions.sh`](../scripts/build-extensions.sh)
to type-check (`--check`) or build, sign, and verify standalone `.nshpkg` packages
(`--key <secret> --cert <cert> [--root <pub>] [--out <dir>]`).

## Choose the right integration model

| Need | Recommended mechanism | Trust and isolation |
| --- | --- | --- |
| Tight UI inside DangoFBT (sidebar page, settings card, dongle or tracker card) | **NSH extension** (this guide) | Runs inside DangoFBT's QuickJS runtime with full app access. Must be signed by a key certified under DangoFBT's `nsh.json` `extensions.roots`. |
| Untrusted or isolated third-party UI | NSH Mini App (separate engine and `capabilities` sandbox) | Not yet bundled in DangoFBT; see NSH documentation if isolation is required. |
| Unsigned external tool, firmware updater, or heavy compute in any language | Out-of-process companion over **DangoFBTRpc** | Separate OS process; see [`SOLARXR_RPC.md`](SOLARXR_RPC.md). |

> **Security model (two-level signing).** NSH extensions are **not** restricted to a single
> hardcoded developer. DangoFBT ships an offline root public key in `nsh.json`
> (`extensions.roots`). Third-party authors generate their own release keypair and receive a
> scoped certificate via `nsh certify --root <root.secret> --key <author.pub> --apps "<id-pattern>" -o <author.cert>`.
> NSH supports certificate revocation lists (CRLs) during verification; packaged desktop builds
> automatically sync root-signed CRLs from `<update-origin>/extensions/revocations.json` into
> NSH's trust store on startup and before installing packages (missing `404` feeds are ignored).

## Quick start

1. Copy [`examples/plugin-template/`](../examples/plugin-template/) to a new directory.
   The template already includes both `host.d.ts` and `dango-plugin-ui.d.ts`. When starting
   from scratch or upgrading SDK types, copy **both**
   [`sdk/dango-plugin-api.d.ts`](../sdk/dango-plugin-api.d.ts) as `host.d.ts` **and**
   [`sdk/dango-plugin-ui.d.ts`](../sdk/dango-plugin-ui.d.ts) alongside it (keeping the
   filename `dango-plugin-ui.d.ts`, because `host.d.ts` imports `./dango-plugin-ui`).
2. Set a unique reverse-DNS `id` in `nsh.json`:

   ```json
   {
     "id": "dev.yourname.my-plugin",
     "name": "My Plugin",
     "version": "0.1.0",
     "build": 1,
     "entry": "index.tsx"
   }
   ```

   `id` must be 1 to 128 ASCII characters from `[A-Za-z0-9._-]`, must not contain `..`, and must not end with `.`.

3. Run DangoFBT with your extension hot-loaded:

   ```bash
   nsh run . --extension /path/to/my-plugin
   ```

4. Type-check your plugin:

   ```bash
   nsh check /path/to/my-plugin
   ```

5. Package and sign for distribution (run inside your plugin directory):

   ```bash
   cd /path/to/my-plugin
   nsh publish --extension --app /path/to/DangoFBT \
     --key /path/to/author-release.secret \
     --cert /path/to/author-release.cert \
     -o my-plugin.nshpkg
   nsh verify my-plugin.nshpkg --root /path/to/root.pub
   ```

   Users install `.nshpkg` files in packaged desktop builds by dragging them onto
   **Settings → Plugins** (or clicking **Choose package…**). Installing, upgrading, and
   uninstalling an extension take effect live without restarting DangoFBT; return a
   cleanup disposer from `activate(host)` so hot-upgrades and uninstalls tear down every
   slot, catalog, and listener cleanly.

## Entry point and API versioning

Export a default `activate(host)` function (optionally returning a cleanup disposer):

```ts
import type { DangoFbtPluginApi } from "./host";

export default function activate(host: DangoFbtPluginApi) {
  // Check major and minor compatibility before calling newer APIs.
  // Host API 2.0 provides host.ui, host.i18n, host.devices, desktop host.devtools,
  // and all eight UI extension slots.
  const dispose = host.registerQuickCommand({
    id: "dev.yourname.my-plugin.hello",
    pluginId: "dev.yourname.my-plugin",
    title: "My Plugin Action",
    onSelect: () => {},
  });
  return () => dispose();
}
```

- DangoFBT declares `"extensions": { "api": "2.0", "roots": [...] }` in `nsh.json`.
- NSH accepts an extension when `host.major === ext.major && host.minor >= ext.minor`.
- Minor bumps add backwards-compatible fields or methods; breaking changes bump the major version.
- Do not start background timers, sockets, or hardware connections inside `activate()` unless the
  user explicitly interacts with your panel.
- Native `websocket`, `net`, and `openUrl` APIs are enabled in both `nsh run` and packaged desktop builds.

### Host API 2.0 surfaces

| Property | Purpose | Notes |
| --- | --- | --- |
| `host.store` | Read-only `PluginHostStore` facade (`locale()`, `themeId()`, `t()`, `dongles()`, `trackerKeys()`, `tracker()`, `trackingPaused()`) | Omits internal store mutators and unexposed tracker fields. |
| `host.ui` | Host-injected themed UI kit ([`sdk/dango-plugin-ui.d.ts`](../sdk/dango-plugin-ui.d.ts)) | Exposes DangoFBT's styled controls (`Button`, `Card`, `Badge`, `Input`, `Select`, `Tabs`, `AlertDialog`, `CalibrationPreview3D`, etc.) so plugins match the active theme without styling raw `nsh/base` controls. |
| `host.i18n` | Localized message lookup (`locale()`, `t()`, `pick()`) and `registerCatalog(pluginId, bundles)` | Resolves active locale through the full fallback chain (exact → regional/script alias → BCP-47 parent → same-language sibling → English → first available non-empty locale), falling back to host Fluent strings only when no registered catalog defines the key; supports `{ $var }` interpolation, preserves per-plugin precedence across hot-upgrades/rollbacks, and cleans up automatically on unload. |
| `host.devices` | Lease-protected device management & custom-command gateway (`snapshot()`, `inspect()`, `onSnapshot()`, `executeReceiverAction()`, `executeTrackerAction()`, `executeBatchTrackerActions()`, `invokeCustom()`, `calibration`, desktop-only `readDirectTcalDump()`) | Returns deeply frozen isolated snapshots and results. Destructive actions and non-`sharedRead` custom commands trigger a host confirmation dialog for Tier B/C plugins (active official `dev.dangovr.dangofbt.*` extensions and host-declared Tier B vendor namespaces for their own namespace bypass the prompt). |
| `host.devtools` | Desktop-only developer diagnostics gateway (`developerMode()`, `acquire(pluginId)`) | `undefined` on mobile; `acquire(pluginId)` is restricted to active official `dev.dangovr.dangofbt.*` extensions and returns frozen isolated data. |

> **Maintainer note (packaged desktop features).** Plugin authors can skip this note. Packaged Linux and macOS builds keep `websocket` via `"features": ["websocket"]` in `nsh.json`, while the packaged Windows runner uses the `nsh-windows-app` feature list in [`ext/dangofbt-native/Cargo.toml`](../ext/dangofbt-native/Cargo.toml). Keep `updater`, `net` (without both, `UpdaterOverNetwork::host` returns `None` and extension installation fails with `"this build runs no extension packages"`), and `websocket` (without it, `connect` rejects with `ERR_FEATURE_UNAVAILABLE_ON_PLATFORM`). After changing that feature list, run `cargo metadata --manifest-path ext/dangofbt-native/Cargo.toml --features windows-desktop` once to refresh `ext/dangofbt-native/Cargo.lock` before `scripts/package-windows.ps1` builds with `--locked`.

## UI extension points

Every registration returns a dispose function tied to that specific registration; you can also call `host.unregister(id)`.

| Method | Where it renders | Notes |
| --- | --- | --- |
| `registerNavPage(page)` | Desktop left rail (above Settings) and compact overflow menu, routed at `/plugin/<id>` | Supports optional `shortTitle` and `icon` (defaults to `"sliders"`, unknown names fall back to `"sliders"`). |
| `registerSettingsPanel(panel)` | **Settings → Plugins** | Best for plugin configuration and diagnostics. |
| `registerDonglePanel(panel)` | Receiver detail page | Receives `PluginDongleContext` (including optional read-only `capabilities` summary); filter with `matches(dongle)`. |
| `registerTrackerPanel(panel)` | Tracker detail page | Receives `PluginTrackerContext` (including canonical `persistentId` and optional read-only `capabilities` summary); filter with `matches(tracker)`. |
| `registerDevicesWorkspaceTab(tab)` | Devices workspace tab bar | Added in API `2.0`. `"overview"` and `"firmware"` are reserved by the host (throws if registered); cross-owner `value` conflicts throw; `"calibration"` and `"dev-tools"` are extension-provided tabs whose tabs and navigation entry points stay hidden when unavailable; hiding or uninstalling any active extension tab returns the workspace to `"overview"`. |
| `registerReceiverMenuAction(action)` | Receiver action menus (`DevicesOverviewTab`, `DongleDetailPage`) and `ReceiverBatchCommandsDialog` | Added in API `2.0`. `destructive` styles the item; `confirmMessage` adds a menu-level prompt (omit `confirmMessage` when delegating to a host-confirmed `host.devices` command to avoid double prompts). |
| `registerTrackerMenuAction(action)` | Tracker action menus (`DevicesOverviewTab` paired, standalone, and direct-USB rows with a live engine tracker; `TrackerDetailPage`) | Added in API `2.0`. Same `destructive` and `confirmMessage` semantics as receiver menu actions. |
| `registerQuickCommand(command)` | Quick Search (`Mod+K`) | Added in API `2.0`. Supports reactive `title`, `description`, `keywords`, and `visible`. |
| `registerPluginMetadata(meta)` | **Settings → Plugins** row name and description | Added in API `2.0`. Accepts `PluginLocalizedText` (`string`, `() => string`, or `Record<string, string>` locale map) for `name` and `description`, and automatically caches sanitized metadata in host storage so disabled extensions keep localized titles and descriptions across locale changes until uninstalled. |

All eight registries sort by ascending `order` (default `100`), breaking ties lexicographically by `id`.
Re-registering an existing `id` from the same `pluginId` replaces the previous entry; attempting to
overwrite an `id` owned by another plugin throws an error.

Each rendered panel, workspace tab, and menu item is wrapped in an `ErrorBoundary` (with a retry
control for panels and tabs). Throwing inside `render()` shows a contained error message without
crashing the rest of DangoFBT.

## Localization and plugin metadata

Extensions own their own strings instead of adding keys to DangoFBT's host `.ftl` catalogs:

- Register per-locale message bundles with `host.i18n.registerCatalog(pluginId, bundles)` and read
  them with `host.i18n.t(key, args)` (which interpolates Fluent-style `{ $var }` placeholders and
  falls back to host Fluent messages when no registered plugin catalog owns `key`).
- Use `host.i18n.pick(localized, args)` for inline `Record<string, string>` locale maps.
- Pass `PluginLocalizedText` (`string`, `() => string`, or `Record<string, string>`) to
  `host.registerPluginMetadata({ pluginId, name, description })`. Passing a locale map (like
  [`examples/plugin-template/index.tsx`](../examples/plugin-template/index.tsx)) is recommended
  because DangoFBT caches the static map in host storage and re-localizes your extension's row in
  **Settings → Plugins** dynamically even while the extension is disabled. Cache entries are cleared
  automatically when the extension is uninstalled.

Partial translations are supported safely. Both `host.i18n.t()` (for keys owned by a plugin
catalog) and `host.i18n.pick()` / `registerPluginMetadata()` resolve locales in this order:

1. Exact normalized locale tag (lowercased, `_` → `-`, e.g. `zh-hans`, `es-419`, `pt-br`).
2. Regional/script alias normalization (`zh-cn`/`zh-sg`/`zh-my` → `zh-hans`,
   `zh-tw`/`zh-hk`/`zh-mo` → `zh-hant`, `nb`/`no` → `nb-no`, `pt` → `pt-br`,
   `es` → `es-es`/`es-419`, `sv` → `sv-se`, `hr` → `hr-hr`).
3. BCP-47 parent prefixes (`zh-hans-cn` → `zh-hans` → `zh`, `es-419` → `es`, `en-us` → `en`).
4. Same primary-language sibling available in the map or catalog (deterministic order, e.g.
   `zh-Hant` → `zh-Hans`, `es-ES` → `es-419`, `en-GB` → `en-US`).
5. English fallback (`en`, or an `en-*` sibling if only regional English is provided).
6. First available non-empty locale in the map or catalog, so single-language plugins still display
   readable copy instead of blank strings or raw message keys.

## Reactivity rules

NSH component functions execute **once** (SolidJS-style fine-grained reactivity), not on every
state change:

- Read every `signal()` and `host.store.*()` getter (including `host.store.locale()`) **inside**
  JSX expressions or helper getter functions.
- Never capture reactive values in a top-level `const` inside `activate()` or a component body:

  ```tsx
  // Wrong: locks to the initial value forever.
  const ready = state() === "ready";
  return <Text>{ready ? "Ready" : "Idle"}</Text>;

  // Right: updates whenever state() changes.
  return <Text>{state() === "ready" ? "Ready" : "Idle"}</Text>;
  ```

## Styling controls

Prefer the themed components injected via `host.ui` (see
[`sdk/dango-plugin-ui.d.ts`](../sdk/dango-plugin-ui.d.ts)) so your plugin inherits DangoFBT's
theme tokens, focus rings, touch sizing, and motion automatically.

When composing custom `View` / `Text` layouts or raw controls from `nsh/base` (which are
**unstyled** by default), use DangoFBT's semantic theme tokens from [`theme.json`](../theme.json)
so your plugin adapts to both dark and light themes:

- Surfaces: `bg-card`, `bg-secondary`, `bg-muted`, `bg-primary`, `bg-accent`, `bg-destructive/20`
- Text: `text-foreground`, `text-muted-foreground`, `text-primary`, `text-primary-foreground`, `text-secondary-foreground`, `text-warning`, `text-destructive`
- Borders: `border border-border`, `border-destructive/40`

Check `nsh publish --extension` output for `unknown class` warnings (for example, prefer
`text-primary` over `text-success` if your NSH toolchain flags `text-success` as unknown).

## Persistent storage

Use `Storage` from `"nsh"` and prefix every key with your plugin id so extensions never collide:

```ts
const KEY = `${PLUGIN_ID}.settings`;
await Storage.setItem(KEY, JSON.stringify(data));
const raw = await Storage.getItem(KEY);
```

## Talking to a companion desktop app

If your plugin needs OS access (serial ports, DFU flashing, or vendor SDKs), pair it with a
companion desktop app. `openUrl`, `net`, and the native `websocket` client are available in both
`nsh run` and packaged desktop builds, whereas QuickJS has no portable direct access to serial
ports or USB.

1. Register a custom URL scheme (for example, `myapp://`) in the companion app.
2. Launch it on demand from the plugin via `openUrl("myapp://start?port=...")` from `"nsh"`.
3. Communicate over loopback WebSocket using `import { connect } from "websocket"`
   (the module name is `"websocket"`, not `"nsh/websocket"`).
4. **Security requirement.** In your companion app's WebSocket upgrade handler, **reject any
   request with a non-empty `Origin` header (`403 Forbidden`)** to block cross-site WebSocket
   hijacking from web browsers (native clients like NSH send no `Origin` header, while browsers
   always do). Bind strictly to `127.0.0.1` or `::1`.
