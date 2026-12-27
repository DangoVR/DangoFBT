# Writing DangoFBT plugins

DangoFBT supports UI and control-plane plugins via **NSH extensions** (Host API **`1.2`**).
The plugin contract is declared in [`sdk/dango-plugin-api.d.ts`](../sdk/dango-plugin-api.d.ts)
and a minimal starter template lives in [`examples/plugin-template/`](../examples/plugin-template/).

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
   The template already includes `host.d.ts`; copy [`sdk/dango-plugin-api.d.ts`](../sdk/dango-plugin-api.d.ts)
   as `host.d.ts` only when starting from scratch or upgrading the SDK types.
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
   **Settings → Plugins** (or clicking **Choose package…**). Installing, updating, enabling,
   disabling, or uninstalling an extension takes effect after DangoFBT restarts.

## Entry point and API versioning

Export a default `activate(host)` function:

```ts
import type { DangoFbtPluginApi } from "./host";

export default function activate(host: DangoFbtPluginApi) {
  // Check major and minor compatibility before calling newer APIs.
  // Host API 1.1 guarantees registerNavPage and registerTrackerPanel.
}
```

- DangoFBT declares `"extensions": { "api": "1.1", "roots": [...] }` in `nsh.json`.
- NSH accepts an extension when `host.major === ext.major && host.minor >= ext.minor`.
- Minor bumps add backwards-compatible fields or methods; breaking changes bump the major version.
- `host.store` exposes the read-only `PluginHostStore` facade declared in [`sdk/dango-plugin-api.d.ts`](../sdk/dango-plugin-api.d.ts), not DangoFBT's internal mutators.
- Do not start background timers, sockets, or hardware connections inside `activate()` unless the
  user explicitly interacts with your panel.
- Native `websocket`, `net`, and `openUrl` APIs are enabled in both `nsh run` and packaged desktop builds.

> **Maintainer note (packaged desktop features).** Plugin authors can skip this note. Packaged Linux and macOS builds keep `websocket` via `"features": ["websocket"]` in `nsh.json`, while the packaged Windows runner uses the `nsh-windows-app` feature list in [`ext/dangofbt-native/Cargo.toml`](../ext/dangofbt-native/Cargo.toml). Keep `updater`, `net` (without both, `UpdaterOverNetwork::host` returns `None` and extension installation fails with `"this build runs no extension packages"`), and `websocket` (without it, `connect` rejects with `ERR_FEATURE_UNAVAILABLE_ON_PLATFORM`). After changing that feature list, run `cargo metadata --manifest-path ext/dangofbt-native/Cargo.toml --features windows-desktop` once to refresh `ext/dangofbt-native/Cargo.lock` before `scripts/package-windows.ps1` builds with `--locked`.

## UI extension points

Every registration returns a dispose function tied to that specific registration; you can also call `host.unregister(id)`.

| Method | Where it renders | Notes |
| --- | --- | --- |
| `registerNavPage(page)` | Desktop left rail (above Settings) and compact overflow menu, routed at `/plugin/<id>` | Added in API `1.1`. Supports optional `shortTitle` and `icon` (defaults to `"sliders"`, unknown names fall back to `"sliders"`). |
| `registerSettingsPanel(panel)` | **Settings → Plugins** | Best for plugin configuration and diagnostics. |
| `registerDonglePanel(panel)` | Receiver detail page | Receives `PluginDongleContext` (including optional read-only `capabilities` summary added in API `1.2`); filter with `matches(dongle)`. |
| `registerTrackerPanel(panel)` | Tracker detail page | Receives `PluginTrackerContext` (including canonical `persistentId` and optional read-only `capabilities` summary added in API `1.2`); filter with `matches(tracker)`. |

All four lists sort by ascending `order` (default `100`), breaking ties lexicographically by `id`.
Re-registering an existing `id` from the same `pluginId` replaces the previous entry; attempting to
overwrite an `id` owned by another plugin throws an error.

Each rendered panel is wrapped in an `ErrorBoundary` with a retry control. Throwing inside
`render()` shows a contained error message without crashing the rest of DangoFBT.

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

Controls imported from `nsh/base` (such as `Button` and `Input`) are **unstyled** by default. Style
them with DangoFBT's semantic theme tokens from [`theme.json`](../theme.json) so your plugin
adapts to both dark and light themes:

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
