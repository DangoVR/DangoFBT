# DangoFBT release runbook

Operational guide for generating signing keys, configuring GitHub release environments, signing platform artifacts, hosting static update feeds, rolling back a faulty release, and rotating the Ed25519 manifest key.

## 1. Ed25519 manifest key generation

Generate the dedicated DangoFBT update manifest keypair offline, outside any git checkout:

```sh
nsh keygen dangofbt-updates
```

This creates two files:

- `dangofbt-updates.pub`: 32-byte base64 Ed25519 public key configured in `nsh.json` (`updater.publicKey`), embedded into packaged apps (`nsh/assets/nsh-updater.json`), and stored as repository variable `DANGOFBT_UPDATER_PUBLIC_KEY`.
- `dangofbt-updates.secret`: 32-byte base64 Ed25519 signing seed. Keep it outside any git repository (`0600`), store an encrypted recovery copy offline (password manager or encrypted USB), and upload it only to the protected `release-sign` GitHub Environment as `DANGOFBT_UPDATER_SECRET_KEY` when CI signing is enabled.

If NSH `.nshpkg` or TSX OTA bundles (`updater.packages.roots`) are enabled later, keep that two-tier offline root and certified release keypair (`nsh keygen` and `nsh certify --apps dev.dangovr.dangofbt`) separate from the full-app manifest keypair.

Key hygiene rules:

- Never commit `.secret` files or production signing material into git.
- Do not share this key with other products, third-party plugins, or TSX extension authors.
- Use a separate test keypair, app ID, data directory, and test origin for local and staging verification.

## 2. GitHub environments, variables, and secrets

The release workflow ([`.github/workflows/release.yml`](../.github/workflows/release.yml)) separates untrusted compilation, protected signing, and production promotion:

| Job | GitHub Environment | Trust boundary and access |
|---|---|---|
| `validate`, `build-windows`, `build-linux`, `build-macos`, `build-android`, `build-server` | *(none)* | Checks out reviewed `inputs.ref` or tag. Receives the public key variable only and zero signing secrets. |
| `sign-windows`, `sign-macos` | `release-sign` | Optional protected jobs (**require reviewer approval**), enabled only when repository variable `DANGOFBT_WIN_SIGN_ENABLED=true` or `DANGOFBT_MACOS_SIGN_ENABLED=true`. Check out only the immutable trusted commit (`github.sha`, never `github.ref` or `inputs.ref`), build `dangofbt-release` locally from that commit, and run native Windows Authenticode / macOS Developer ID signing and notarization. |
| `stage-release` | `release-sign` | Protected environment (**require reviewer approval**). Checks out only `github.sha`, builds `dangofbt-release`, downloads per-job artifacts into isolated directories, aligns and signs the Android APK (`zipalign` and `apksigner`), inspects Windows and macOS archives, signs the Ed25519 update manifest, and assembles the candidate with an explicit allowlist. When neither `DANGOFBT_WIN_SIGN_ENABLED` nor `DANGOFBT_MACOS_SIGN_ENABLED` is `true`, this is the only `release-sign` job in the workflow. |
| `promote-channel` | `release-promote` | Protected environment (**require release-owner approval**), globally serialized (`release-promote-production`). Checks out only `github.sha`, validates `promote_run_id` provenance via the GitHub API, derives version and build solely from the verified signed manifest and verified archives, supports idempotent retries, and verifies anonymous HTTPS downloads before switching channel feeds. |

Configure repository variables under **Settings → Secrets and variables → Actions → Variables**:

| Variable | Example or default | Purpose |
|---|---|---|
| `DANGOFBT_UPDATER_PUBLIC_KEY` | `<base64 32-byte key>` | Embedded in `nsh-updater.json` and verified against the signing key |
| `DANGOFBT_UPDATER_URL` | `https://updates.dangovr.dev/dangofbt/stable/latest.json` | Default stable manifest URL embedded in packages |
| `DANGOFBT_UPDATER_BETA_URL` | `https://updates.dangovr.dev/dangofbt/beta/latest.json` | Beta channel manifest URL embedded in packages |
| `DANGOFBT_UPDATER_NIGHTLY_URL` | `https://updates.dangovr.dev/dangofbt/nightly/latest.json` | Nightly channel manifest URL embedded in packages by `.github/workflows/release.yml`, `scripts/package.sh`, and `scripts/package-windows.ps1` |
| `DANGOFBT_UPDATES_ORIGIN` | `https://updates.dangovr.dev/dangofbt` | Base origin for immutable asset URLs and live verification |
| `DANGOFBT_UPDATES_S3_BUCKET` | `dangovr-updates` | Target object storage bucket (R2 or S3) for `promote-channel` |
| `DANGOFBT_UPDATES_S3_PREFIX` | `dangofbt` | Key prefix within the bucket |
| `DANGOFBT_UPDATES_S3_REGION` | `auto` | Region passed to AWS CLI |
| `DANGOFBT_UPDATES_S3_ENDPOINT_URL` | `https://<account>.r2.cloudflarestorage.com` | Custom S3-compatible endpoint (leave empty for AWS S3) |
| `DANGOFBT_WIN_SIGN_ENABLED` | `true` *(or unset)* | Enable the `sign-windows` job (`release-sign`); when unset or not `true`, `sign-windows` is skipped and `stage-release` inspects and stages the unsigned Windows ZIP and installer directly |
| `DANGOFBT_WIN_SIGN_TIMESTAMP_URL` | `http://timestamp.digicert.com` | Optional RFC 3161 timestamp server for Windows signing |
| `DANGOFBT_WIN_SIGN_PUBLISHER` | `DangoVR` | Optional expected leaf Authenticode signer CN or O verified after signing |
| `DANGOFBT_PREVIOUS_SIGNED_DRIVER_DIR` | *(optional)* | Directory containing the previous signed `driver_dangofbt.dll` for unchanged-driver reuse. Supported locally by `scripts/package-windows.ps1`. In `.github/workflows/release.yml`, `sign-windows` does not wire reuse; when `DANGOFBT_WIN_SIGN_ENABLED=true`, it signs a fresh `driver_dangofbt.dll`, and otherwise `stage-release` stages unsigned Windows artifacts. |
| `DANGOFBT_MACOS_SIGN_ENABLED` | `true` *(or unset)* | Enable the `sign-macos` job (`release-sign`) for Developer ID signing and notarization; when unset or not `true`, `sign-macos` is skipped and `stage-release` inspects and stages the ad-hoc signed `.app` ZIP from `build-macos` |

Configure protected secrets only in their target GitHub Environments:

| Environment | Secret | Purpose |
|---|---|---|
| `release-sign` | `DANGOFBT_UPDATER_SECRET_KEY` | Ed25519 manifest signing seed (`nsh keygen`'s `.secret`) |
| `release-sign` | `DANGOFBT_WIN_SIGN_TOOL` | Authenticode signing command executed inside `sign-windows` (required when `DANGOFBT_WIN_SIGN_ENABLED=true`) |
| `release-sign` | `MACOS_CERT_P12_BASE64`, `MACOS_CERT_PASSWORD`, `DANGOFBT_MACOS_SIGN_IDENTITY`, `DANGOFBT_APPLE_ID`, `DANGOFBT_APPLE_TEAM_ID`, `DANGOFBT_APPLE_APP_SPECIFIC_PASSWORD` | Developer ID certificate imported into an ephemeral keychain and explicit Apple notarization credentials inside `sign-macos` (required when `DANGOFBT_MACOS_SIGN_ENABLED=true`) |
| `release-sign` | `DANGOFBT_ANDROID_KEYSTORE_B64`, `DANGOFBT_ANDROID_KEY_ALIAS`, `NSH_KEYSTORE_PASSWORD` | Release Android signing keystore (base64 JKS or PKCS12) used inside `stage-release` when `build-android` runs |
| `release-promote` | `DANGOFBT_UPDATES_AWS_ACCESS_KEY_ID`, `DANGOFBT_UPDATES_AWS_SECRET_ACCESS_KEY` | Object-storage credentials limited to `<prefix>/releases/` and `<prefix>/<channel>/` |

Require release-owner reviewer approval on **both** `release-sign` and `release-promote`, and restrict both environments to protected branches (`main`) and `v*` tags. All third-party GitHub Actions in `.github/workflows/release.yml` are pinned by full commit SHA. NSH `v0.11.1` downloads verify both upstream `.sha256` files and pinned SHA-256 constants.

## 3. Preparing, staging, and promoting a release

1. Assign the CalVer version at release time following [CHANGELOG.md](../CHANGELOG.md):
   - Stable: `YY.M.PATCH` (two-digit UTC year, unpadded UTC month `1` to `12`, monthly counter from `0`, such as `27.1.0`).
   - Beta: `YY.M.PATCH-beta.N` (`N >= 1`, continues increasing across month boundaries such as `26.12.0-beta.2` to `27.1.0-beta.3`, resets only after a stable release).
   - Nightly: `YY.M.PATCH-nightly.N` (`N >= 1`, continues increasing across snapshots such as `26.12.0-nightly.1` to `26.12.0-nightly.2`, or date counters like `20261221`). Under SemVer precedence, `YY.M.PATCH-beta.N < YY.M.PATCH-nightly.N < YY.M.PATCH`. `stable` rejects prereleases. `beta` accepts `beta` and `stable` and rejects `nightly`. `nightly` accepts `nightly` and `stable` and rejects `beta`. Paired same-core `beta` and `nightly` builds cut from the same commit may share one integer `build` number.
2. Increment integer `build` in `nsh.json` (`1..=65535` for Windows `FILEVERSION`).
3. Keep exact version agreement across `nsh.json` (`version` and every `ext/*` dependency, with `dependencies.<name>.version` set to `"=<version>"` for `dangofbt-native`, `dangofbt-viewport-nshm`, and `dangofbt-steamvr-nshm`), `nsh.lock`, root `Cargo.toml` (`[workspace.package].version`), root `Cargo.lock`, and each `ext/*/Cargo.toml` and `ext/*/Cargo.lock` (including declared sibling entries inside `ext/dangofbt-native/Cargo.lock`).
4. Keep independent crates (`crates/dangofbt-domain`, `crates/dangofbt-protocol`, `crates/dangofbt-openvr-driver`) on explicit string versions (never `version.workspace = true`), and bump them only when those crates or the driver change.
5. Add matching `## [<version>] - YYYY-MM-DD` sections to both `CHANGELOG.md` and `CHANGELOG.zh.md`. For nightly snapshots without a dedicated section, `--allow-unreleased` falls back to `## [Unreleased]` and `## [未发布]`.
6. Verify locally before tagging:

```sh
# Set PREVIOUS_VERSION and PREVIOUS_BUILD to the latest live release on the target channel.
PREVIOUS_VERSION="26.12.0-beta.3"
PREVIOUS_BUILD="11"

cargo run --locked --manifest-path tools/dangofbt-release/Cargo.toml -- check-inputs \
  --repo-root . \
  --channel beta \
  --previous-version "$PREVIOUS_VERSION" \
  --previous-build "$PREVIOUS_BUILD" \
  --require-notes
```

7. Stage the signed candidate in one of two ways:
   - Push tag `v<version>`. This builds, signs after `release-sign` approval, stages `staged-release-candidate`, and creates a GitHub Draft Release without auto-promoting.
   - Run `workflow_dispatch` with `promote=true`. This pauses at `release-promote` approval after staging.
8. Test the staged Windows Setup, Windows portable ZIP, and Linux `tar.gz` upgrade paths on isolated test installations, and run the [SteamVR release acceptance](#steamvr-release-acceptance) checks on each shipped SteamVR target.
9. Promote the exact verified candidate **without rebuilding**:
   - If you dispatched with `promote=true`, approve the waiting `release-promote` gate on that same run.
   - If you staged from a `v*` tag push or a `promote=false` run, dispatch `workflow_dispatch` with `channel=<nightly|beta|stable>`, `promote=true`, and `promote_run_id=<staged_run_id>`. All build and sign jobs are skipped. `promote-channel` downloads `staged-release-candidate` from `<staged_run_id>`, verifies live channel monotonicity and anonymous HTTPS downloads of every asset and localized note, and switches `<channel>/`. Promoting `stable` advances strictly older live `beta/` and `nightly/` feeds with the exact same signed pair. `beta` and `nightly` remain independent prerelease channels and do not cascade into each other.

## 4. Platform code signing

### Windows Authenticode and SignPath

- Windows and Linux releases work without commercial OS code-signing certificates. The Ed25519 manifest signature authenticates in-app updates end-to-end, while initial Windows installations show the SmartScreen unknown-publisher warning until Authenticode is active. Disclose this warning on the download page until Authenticode is enabled.
- After opening the source repository, evaluate [SignPath Foundation](https://signpath.org/terms) eligibility (bundled components, CI provenance, and approver roles).
- `build-windows` runs without signing secrets and uploads only unsigned staged data (never an `.iss` script).
- `sign-windows` runs inside `environment: release-sign` at trusted `github.sha` only when repository variable `DANGOFBT_WIN_SIGN_ENABLED` is `true` (failing fast if `DANGOFBT_WIN_SIGN_TOOL` is unset). It inspects the staging tree first, signs a fresh `DangoFBT.exe`, `dangofbt_native.dll`, `driver_dangofbt.dll` (preserving third-party `openvr_api.dll`), and `dangofbt-updater-helper.exe`, and rebuilds the portable ZIP. It then generates `DangoFBT.iss` fresh from trusted `github.sha` templates and translations, compiles Inno Setup with `SignTool=dangofbt` and `SignedUninstaller=yes`, and verifies every signed binary and the installer with `signtool verify /pa /v` (plus leaf signer CN or O when `DANGOFBT_WIN_SIGN_PUBLISHER` is set).
- When `DANGOFBT_WIN_SIGN_ENABLED` is unset or not `true`, `sign-windows` is skipped and `stage-release` copies the unsigned Windows ZIP and installer from `build-windows` directly. Both signed and unsigned runs finish with `dangofbt-release inspect-archive`. For local Windows packaging, `scripts/package-windows.ps1` also supports unchanged-driver reuse via `DANGOFBT_PREVIOUS_SIGNED_DRIVER_DIR`.
- `DangoFBT-<version>-windows-x86_64-setup.exe` is always published as the separate `windows-x86_64-setup` manifest entry. Never rename an installer to `.zip`.

### macOS Developer ID, notarization, and ad-hoc fallback

- `build-macos` produces an ad-hoc `.app` without secrets, verifies the ad-hoc signature (`codesign --verify --deep --strict`), and archives `DangoFBT.app` with `ditto`.
- `sign-macos` runs inside `environment: release-sign` at trusted `github.sha` only when repository variable `DANGOFBT_MACOS_SIGN_ENABLED` is `true` (failing fast if `MACOS_CERT_P12_BASE64` is unset). It extracts the bundle with `ditto`, imports the certificate into an ephemeral keychain (`security create-keychain`, `import`, and `set-key-partition-list`, deleted in `if: always()`), signs `DangoFBT.app` with `--options runtime --timestamp`, submits to `xcrun notarytool submit --apple-id ... --team-id ... --password ... --wait`, staples it with `xcrun stapler staple`, verifies Gatekeeper (`spctl --assess --type exec -vv`), re-archives with `ditto`, and runs `dangofbt-release inspect-archive`.
- When `DANGOFBT_MACOS_SIGN_ENABLED` is unset or not `true`, `sign-macos` is skipped and `stage-release` inspects and stages the ad-hoc `.app` archive from `build-macos`. Users launching an ad-hoc build on macOS must allow it through Gatekeeper on first run.

### Linux Flatpak

- Linux standalone archives (`DangoFBT-<version>-linux-x86_64.tar.gz`) carry `nsh/assets/standalone-inventory.json`.
- Managed Linux formats (`flatpak`, `deb`, `rpm`, `appimage`) must never contain `standalone-inventory.json`. `build-linux` verifies this with `dangofbt-release inspect-archive --managed`.
- Keep repository GPG keys outside untrusted build jobs when publishing to a signed Flatpak remote.

### Android keystore

- Use one persistent release keystore and strictly increasing `versionCode` (`nsh.json` `build`). Android rejects in-place upgrades signed by a different certificate.
- If any Java file under `android/java/src/` changed, rebuild `android/libs/dangofbt-android-glue.jar` with `scripts/build-android-glue.sh` before packaging.
- `build-android` builds an unsigned APK without keystore secrets. `stage-release` runs inside `environment: release-sign`, aligns the APK with `zipalign`, signs it with `apksigner sign --ks-pass env:NSH_KEYSTORE_PASSWORD`, and verifies it with `apksigner verify` before assembling the candidate bundle.

### iPadOS distribution provisioning

- Follow [docs/IPADOS.md](IPADOS.md) for local and manual signing.
- Distribution builds require two Apple Developer profiles on the same team:
  1. App profile for `dev.dangovr.dangofbt` with `com.apple.developer.driverkit.communicates-with-drivers`.
  2. Installed DriverKit profile for `dev.dangovr.dangofbt.SlimeNRF` granting `ios/SlimeNRF/SlimeNRF.entitlements` (explicit SlimeNRF VID `0x1209` and PIDs `0x7690`, `0x7692`, never the development `*` wildcard in `SlimeNRF-Development.entitlements`).
- Pass `IPADOS_SIGN_IDENTITY`, `IPADOS_APP_PROFILE`, `IPADOS_DRIVER_PROFILE`, and `IPADOS_BUILD_NUMBER` to `scripts/package-ipados.sh device`.

## 5. Static HTTPS layout on `updates.dangovr.dev`

Serve static files over HTTPS with anonymous public GET access (no auth headers or GitHub tokens):

```text
https://updates.dangovr.dev/dangofbt/
├── releases/
│   └── v27.1.0/
│       ├── DangoFBT-27.1.0-windows-x86_64.zip
│       ├── DangoFBT-27.1.0-windows-x86_64-setup.exe
│       ├── DangoFBT-27.1.0-linux-x86_64.tar.gz
│       ├── notes.zh-Hans.md
│       ├── SHA256SUMS.txt
│       ├── metadata.json
│       ├── latest.json
│       └── latest.json.sig
├── nightly/
│   ├── latest.json
│   └── latest.json.sig
├── beta/
│   ├── latest.json
│   └── latest.json.sig
└── stable/
    ├── latest.json
    └── latest.json.sig
```

Publishing invariants:

- **Explicit allowlist and idempotent immutable uploads.** `promote-channel` validates `promote_run_id` provenance via the GitHub API, derives `version` and `build` solely from the verified signed `latest.json` and SHA-256-verified archives, and regenerates `metadata.json` from those values. It uploads only an explicit allowlist of verified files to `/releases/v<version>/` with `Cache-Control: public, max-age=31536000, immutable`. On retries after a partial upload or failed channel switch, promotion rejects any foreign key or SHA-256 mismatch, skips identical objects, and uploads missing allowlisted files. Older versions are never deleted so in-flight client downloads succeed after a newer release ships.
- **Strict live build-number progression.** Whenever a live `/<channel>/latest.json` exists, `promote-channel` requires its matching `/releases/v<live_ver>/metadata.json` and fails if it is missing or inconsistent. It enforces strictly increasing version and build via `dangofbt-release check-promotion`.
- **Full anonymous verification before channel switch.** Before touching `/<channel>/`, `promote-channel` downloads every allowlisted file anonymously from its HTTPS URL (manifest, signature, localized notes, desktop archives, optional `.apk`, `.flatpak`, `dangofbt-server-*.tar.gz`, `SHA256SUMS.txt`, and `metadata.json`). It verifies exact SHA-256 equality on every file and validates the feed via `dangofbt-release verify-feed --assets-dir`.
- **Identical signed bytes everywhere.** Copy the exact `latest.json` and `latest.json.sig` bytes from `/releases/v<version>/` to `/<channel>/`. Both asset URLs and `localizedNotes` URLs point to `/releases/v<version>/...`, preventing cross-generation mismatches during promotion.
- **Revalidated channel pointers.** Serve `/<channel>/latest.json` and `/<channel>/latest.json.sig` with `Cache-Control: public, max-age=60, must-revalidate`.
- **Channel cascade progression.** Unreleased channels remain absent (HTTP 404) until published. `dangofbt-release check-promotion` compares against live `stable`, `beta`, and `nightly` feeds and outputs `advance_beta` and `advance_nightly`. In `.github/workflows/release.yml`, `promote-channel` supports all three channels and applies both flags when promoting `stable`. Promoting `stable` advances strictly older live `beta/` and `nightly/` feeds with the exact same signed `latest.json` and `latest.json.sig` pair without rebuilding or re-signing. `beta` and `nightly` remain independent prerelease channels and do not cascade into each other.

### Signed announcement feeds

Sign and verify in-app announcement feeds (`announcements/latest.json` and `announcements/latest.json.sig`) with the same Ed25519 keypair:

```sh
cargo run --locked --manifest-path tools/dangofbt-release/Cargo.toml -- sign-announcements \
  --input announcements-draft.json \
  --expected-id dev.dangovr.dangofbt \
  --expected-public-key "$DANGOFBT_UPDATER_PUBLIC_KEY" \
  --secret-key-env DANGOFBT_UPDATER_SECRET_KEY \
  --out dist/announcements

cargo run --locked --manifest-path tools/dangofbt-release/Cargo.toml -- verify-announcements \
  --feed-dir dist/announcements \
  --expected-id dev.dangovr.dangofbt \
  --expected-public-key "$DANGOFBT_UPDATER_PUBLIC_KEY"
```

`sign-announcements` also accepts `--secret-key-file <path>` instead of `--secret-key-env <ENV>`. It validates and canonicalizes the draft JSON, signs `latest.json` into `latest.json.sig`, and runs `verify-announcements` against the written output.

## 6. Bad-release rollback

If a promoted release has a critical defect:

1. Halt any in-progress promotion.
2. Restore the previous known-good signed pair from immutable storage back onto `/<channel>/`:

```sh
aws s3 cp "s3://${BUCKET}/dangofbt/releases/v${GOOD_VERSION}/latest.json" \
  "s3://${BUCKET}/dangofbt/${CHANNEL}/latest.json" \
  --content-type "application/json; charset=utf-8" \
  --cache-control "public, max-age=60, must-revalidate"
aws s3 cp "s3://${BUCKET}/dangofbt/releases/v${GOOD_VERSION}/latest.json.sig" \
  "s3://${BUCKET}/dangofbt/${CHANNEL}/latest.json.sig" \
  --content-type "text/plain; charset=utf-8" \
  --cache-control "public, max-age=60, must-revalidate"
```

3. Verify the restored channel anonymously with `dangofbt-release verify-feed`.
4. Never attempt an automatic downgrade of already-updated installations (NSH rejects versions `<=` the running SemVer). Keep the previous manual installer available for recovery, protect user profiles before any incompatible migration, and ship the fix under a strictly higher version and `build`.

## 7. Ed25519 key rotation

### Planned rotation

1. Generate the successor keypair offline (`nsh keygen dangofbt-updates-v2`).
2. Prepare a bridge release whose embedded `nsh/assets/nsh-updater.json` points to the new channel paths (for example, `/dangofbt/v2/stable/latest.json`, `/dangofbt/v2/beta/latest.json`, and `/dangofbt/v2/nightly/latest.json`). `.github/workflows/release.yml`, the packaging scripts, and `dangofbt-release` all support `stable`, `beta`, and `nightly`.
3. Run `workflow_dispatch` with `embedded_public_key=<new_public_key>` while keeping `DANGOFBT_UPDATER_PUBLIC_KEY` and `DANGOFBT_UPDATER_SECRET_KEY` on the **old** key. The build jobs embed the successor public key inside the archives. `stage-release` passes `--embedded-public-key` to `dangofbt-release build-manifest` so archive inspection checks the successor key while signing `latest.json` with the old secret key.
4. Promote the bridge release onto the **old** channel paths.
5. Update `DANGOFBT_UPDATER_PUBLIC_KEY`, `DANGOFBT_UPDATER_SECRET_KEY`, `DANGOFBT_UPDATES_ORIGIN`, and channel URLs to the new key and path for all subsequent releases.
6. Keep the old channel paths serving the signed bridge release so older installations that skipped intermediate versions upgrade onto the new key.

### Emergency rotation (lost or compromised key)

A compromised key cannot authenticate its own replacement.

1. Immediately remove or halt the compromised channel feeds (`/nightly/latest.json*`, `/beta/latest.json*`, and `/stable/latest.json*`) and revoke access to the leaked secret.
2. Generate a fresh Ed25519 keypair offline and update `DANGOFBT_UPDATER_PUBLIC_KEY` and `DANGOFBT_UPDATER_SECRET_KEY`.
3. Build a new higher-version release embedding the new public key and publish it through an independent trusted channel (GitHub Releases, signed Windows Setup, Flatpak, or the official download page) with clear user upgrade instructions.
4. Keep the compromised channel offline permanently.

## SteamVR release acceptance

Validate all six checks on each shipped SteamVR target (Windows and Linux) before marking that target supported or promoting a release:

1. **Clean SteamVR installation.** Start from a clean SteamVR installation and install the staged DangoFBT package.
2. **Virtual tracker poses.** Confirm that SteamVR receives valid virtual tracker poses from DangoFBT.
3. **Controller bindings.** Bind and trigger all five SteamVR controller actions (yaw reset, full reset, mounting calibration, feet-only mounting calibration, and pause or resume tracking).
4. **Process restarts.** Restart both SteamVR and DangoFBT and verify that tracker poses and controller bindings reconnect cleanly.
5. **In-place upgrade.** Upgrade to the new package without losing SteamVR tracker role assignments or controller binding assignments.
6. **Clean uninstall.** Uninstall DangoFBT without removing a separately installed upstream SlimeVR driver.
