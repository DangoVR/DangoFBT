# DangoFBT release runbook

Operational guide for generating signing keys, configuring GitHub release environments, signing platform artifacts, hosting static update feeds, rolling back a faulty release, and rotating the Ed25519 manifest key.

## 1. Ed25519 manifest key generation

Generate the dedicated DangoFBT update manifest keypair offline, outside any git checkout:

```sh
nsh keygen dangofbt-updates
```

This creates two files:

- `dangofbt-updates.pub`: 32-byte base64 Ed25519 public key configured in `nsh.json` (`updater.publicKey`), embedded into packaged apps (`nsh/assets/nsh-updater.json`), and stored as repository variable `DANGOFBT_UPDATER_PUBLIC_KEY`.
- `dangofbt-updates.secret`: 32-byte base64 Ed25519 signing seed. Keep it outside any git repository (`0600`) and store an encrypted recovery copy offline. For CI signing, set `DANGOFBT_UPDATER_SECRET_KEY` only in the signing environments below.

If NSH `.nshpkg` or TSX OTA bundles (`updater.packages.roots`) are enabled later, keep that two-tier offline root and certified release keypair (`nsh keygen` and `nsh certify --apps dev.dangovr.dangofbt`) separate from the full-app manifest keypair.

Key hygiene rules:

- Never commit `.secret` files or production signing material into git.
- Do not share this key with other products, third-party plugins, or TSX extension authors.
- Use a separate test keypair, app ID, data directory, and test origin for local and staging verification.

## 2. GitHub environments, variables, and secrets

Before enabling Main previews, configure these environments under **Settings → Environments**. Protect `main` because the [Release workflow](../.github/workflows/release.yml) runs signing and promotion code from that branch without human approval for ordinary Main builds.

| Environment | Deployment branches and tags | Required reviewers | Use |
|---|---|---|---|
| `main-sign` | **Selected branches and tags**: add only the branch `main`. No tags. | None | Ordinary Main signing and staging, including retries |
| `main-promote` | **Selected branches and tags**: add only the branch `main`. No tags. | None | Every Main upload and promotion, including `promote_run_id` retries and key rotation |
| `release-sign` | Branch `main` and tags `v*` | Release owner | Beta and Stable signing and staging, plus any signing run with a nonempty `embedded_public_key` |
| `release-promote` | Branch `main` and tags `v*` | Release owner | Beta and Stable promotion, including retries |

Leave `embedded_public_key` empty for ordinary releases. Even on Main, supplying a value sends all signing jobs to `release-sign` for approval. A promotion-only retry does not sign again.

| Job | GitHub Environment | Trust boundary and access |
|---|---|---|
| `validate` | *(none)* | Uses trusted tooling from `github.sha` to read the requested source as data in a separate directory. Can read CI runs and write build reservations. No signing secrets. |
| `build-windows`, `build-linux`, `build-macos`, `build-android`, `build-server` | *(none)* | Build the validated source SHA with the same stamped manifests, lockfiles, UTC timestamp and public key. Read-only token, no signing secrets. |
| `sign-windows`, `sign-macos` | `main-sign` or `release-sign` | When enabled, build `dangofbt-release` from `github.sha` only, never `github.ref` or `inputs.ref`. Run Windows Authenticode signing or macOS Developer ID signing and notarization. |
| `stage-release` | `main-sign` or `release-sign` | Builds `dangofbt-release` from `github.sha` only. Downloads artifacts into isolated directories, aligns and signs the Android APK, inspects Windows and macOS archives, signs the Ed25519 update manifest, and assembles the candidate with an explicit allowlist. |
| `promote-channel` | `main-promote` or `release-promote` | Serializes promotions globally (`release-promote-production`). Checks out only `github.sha`, validates `promote_run_id` provenance via the GitHub API, derives version and build from the signed manifest and verified archives, and verifies anonymous HTTPS downloads before switching feeds. |

Configure repository variables under **Settings → Secrets and variables → Actions → Variables**:

| Variable | Example or default | Purpose |
|---|---|---|
| `DANGOFBT_MAIN_PREVIEWS` | unset | Set to `true` to automatically build, sign, and publish eligible `main` pushes after CI passes. Manual releases use the same build ledger and lock even while previews are off. |
| `DANGOFBT_UPDATER_PUBLIC_KEY` | `<base64 32-byte key>` | Embedded in `nsh-updater.json` and verified against the signing key |
| `DANGOFBT_UPDATER_URL` | `https://updates.dangovr.dev/dangofbt/stable/latest.json` | Default stable manifest URL embedded in packages |
| `DANGOFBT_UPDATER_BETA_URL` | `https://updates.dangovr.dev/dangofbt/beta/latest.json` | Beta channel manifest URL embedded in packages |
| `DANGOFBT_UPDATER_NIGHTLY_URL` | `https://updates.dangovr.dev/dangofbt/nightly/latest.json` | Main preview manifest URL embedded in packages |
| `DANGOFBT_UPDATES_ORIGIN` | `https://updates.dangovr.dev/dangofbt` | Base origin for immutable asset URLs and live verification |
| `DANGOFBT_PROMOTION_URL` | HTTPS endpoint without credentials, query, fragment or redirects | Receives Main ZIP uploads and promotion requests by `POST`. Returns promotion status by `GET`. |
| `DANGOFBT_WIN_SIGN_ENABLED` | `true` *(or unset)* | Enable `sign-windows` across channels. Otherwise `stage-release` inspects and stages the unsigned Windows ZIP and installer directly. |
| `DANGOFBT_WIN_SIGN_TIMESTAMP_URL` | `http://timestamp.digicert.com` | Optional RFC 3161 timestamp server for Windows signing |
| `DANGOFBT_WIN_SIGN_PUBLISHER` | `DangoVR` | Optional expected leaf Authenticode signer CN or O verified after signing |
| `DANGOFBT_PREVIOUS_SIGNED_DRIVER_DIR` | *(optional)* | Directory containing the previous signed `driver_dangofbt.dll` for unchanged-driver reuse. Supported locally by `scripts/package-windows.ps1`. In `.github/workflows/release.yml`, `sign-windows` does not wire reuse; when `DANGOFBT_WIN_SIGN_ENABLED=true`, it signs a fresh `driver_dangofbt.dll`, and otherwise `stage-release` stages unsigned Windows artifacts. |
| `DANGOFBT_MACOS_SIGN_ENABLED` | `true` *(or unset)* | Enable `sign-macos` across channels for Developer ID signing and notarization. Otherwise `stage-release` inspects and stages the ad-hoc signed `.app` ZIP from `build-macos`. |

Set these as **environment secrets**, not repository secrets. Use the same Ed25519 seed and Android signing identity in both signing environments. Main builds include Android by default. Configure each enabled platform signer in both environments before enabling previews.

| Environment | Secret | Purpose |
|---|---|---|
| `main-sign`, `release-sign` | `DANGOFBT_UPDATER_SECRET_KEY` | Ed25519 seed matching `DANGOFBT_UPDATER_PUBLIC_KEY` |
| `main-sign`, `release-sign` | `DANGOFBT_ANDROID_KEYSTORE_B64`, `DANGOFBT_ANDROID_KEY_ALIAS`, `NSH_KEYSTORE_PASSWORD` | Android release keystore (base64 JKS or PKCS12), alias, and password |
| `main-sign`, `release-sign` | `DANGOFBT_WIN_SIGN_TOOL` | Authenticode command when `DANGOFBT_WIN_SIGN_ENABLED=true` |
| `main-sign`, `release-sign` | `MACOS_CERT_P12_BASE64`, `MACOS_CERT_PASSWORD`, `DANGOFBT_MACOS_SIGN_IDENTITY`, `DANGOFBT_APPLE_ID`, `DANGOFBT_APPLE_TEAM_ID`, `DANGOFBT_APPLE_APP_SPECIFIC_PASSWORD` | Developer ID and notarization credentials when `DANGOFBT_MACOS_SIGN_ENABLED=true` |
| `main-promote` | `DANGOFBT_PROMOTION_SECRET` | Match the service's `DANGOFBT_MAIN_PROMOTION_SECRET` for Main only. |
| `release-promote` | `DANGOFBT_PROMOTION_SECRET` | Match the service's `DANGOFBT_PROMOTION_SECRET` for Beta and Stable only. |

Use two different HMAC keys for promotion. Neither may match the GitHub webhook secret. The service must reject Main requests signed with the Beta and Stable key and vice versa.

All third-party GitHub Actions in `.github/workflows/release.yml` are pinned by full commit SHA. NSH `v0.11.1` downloads verify both upstream `.sha256` files and pinned SHA-256 constants.

## 3. Preparing, staging, and promoting a release

### Main previews

The app and download page show `main#` followed by the first eight characters of the source commit SHA. Main packages and signed manifests use `YY.M.PATCH-main.B`, where `B` is the reserved build number. Main publishes only to the update server. It uses the `nightly` feed and creates no Git tag, GitHub draft or GitHub Release.

1. Update the webhook service and its release verifier together. Configure the environments, promotion URL, and both HMAC keys as described above. Allow ZIP uploads as large as the complete set of platform packages on the webhook route. Keep the public download routes read-only. On a staging origin, test cross-channel key rejection, a rejected PR, a superseded build, a duplicate delivery, and an interrupted promotion.
2. Allow Actions to dispatch Release and write the `release-builds` branch. Prevent force pushes and deletion of that branch.
3. For the one-time cutover, keep automatic previews off. Record the highest build ever issued across all channels, including Nightly. With approval, retire the old `nightly` feed pointer under the shared promotion lock. Confirm `nightly/latest.json` returns HTTP 404 after the cache expires. Keeping historical Nightly files is optional. Deletion requires explicit approval.
4. Confirm the highest build across the remaining live feeds and `release-builds` is at least the historical maximum. The first Main build must exceed it. Use an existing published Beta or Stable ancestor of the target commit for the first comparison. No new Beta is required.
5. Set `DANGOFBT_MAIN_PREVIEWS=true`. After `ci.yml` succeeds for a push to `main` in `DangoVR/DangoFBT`, [Main preview](../.github/workflows/nightly.yml) dispatches Release with `ci_run_id` and the exact source SHA as `ref`. Only the latest successful commit on the current first-parent history qualifies. Failed or pending newer runs do not displace it. Forks, PRs, and manual CI runs cannot qualify. A merge qualifies only after the resulting push passes CI.

Release builds fresh packages from that SHA, signs them in `main-sign`, and publishes through `main-promote` without waiting for a reviewer. It generates English and Simplified Chinese notes from the original commit titles since the previous preview, or the nearest published Beta or Stable ancestor on first use. No version commit or hand-written changelog section is needed.

If a legacy Beta or Stable manifest lacks a signed `commitSha`, the planner resolves `refs/tags/v<version>^{commit}` using the version from the verified manifest. This commit is for comparison only. Never use the unsigned `metadata.json` SHA or substitute the tag for the source of a new build.

Users whose clients lack channel switching can install a compatible version from [Releases](https://github.com/DangoVR/DangoFBT/releases) when ready.

The workflow checks the source before and after upload. The webhook independently checks the CI run, then verifies the packages, download page, and signed feed before switching `nightly`.

**Retries.** The `release-builds` branch records the highest reserved build and each release identity. Non-force updates reserve the next free build across channels, at least the requested manual build, up to `65535`. Re-run failed jobs on the original Release run to keep its identity, timestamp and comparison range. A manual reservation takes priority over a preview of the same SHA. If a newer build went live before an unpublished beta or stable candidate, start a fresh Release run to reserve a higher build. Never reuse a published version for different files.

If staging succeeded and promotion failed, dispatch **Release** on `main` with `promote_run_id=<Release run ID>`, `channel=nightly`, and `promote=true`. Never use the CI run ID for promotion. This retries `main-promote` without rebuilding or signing. Neither this retry nor a rerun of ordinary Main jobs needs reviewer approval.

Local and Actions publishers serialize feed changes through `promotion.json` on `release-builds`. If the holder crashed, confirm that the named job or local process has stopped and check which signed pair is live. A release owner can then run `python3 tools/dangofbt-release/release_plan.py unlock --owner <recorded-owner>` and resume the original candidate. For rollback, restore the last verified manifest and signature together. Clients already on the newer version need a higher fixed build.

### Manual beta and stable releases

1. Assign the CalVer version at release time following [CHANGELOG.md](../CHANGELOG.md):
   - Stable: `YY.M.PATCH` (two-digit UTC year, unpadded UTC month `1` to `12`, monthly counter from `0`, such as `27.1.0`).
   - Beta: `YY.M.PATCH-beta.N` (`N >= 1`, continues increasing across month boundaries such as `26.12.0-beta.2` to `27.1.0-beta.3`, resets only after a stable release).
2. Increment integer `build` in `nsh.json` (`1..=65535` for Windows `FILEVERSION`). With shared reservations, the source value is a minimum. Check the final build in the signed `latest.json`.
3. Keep exact version agreement across `nsh.json` (`version` and every `ext/*` dependency, with `dependencies.<name>.version` set to `"=<version>"` for `dangofbt-native`, `dangofbt-viewport-nshm`, and `dangofbt-steamvr-nshm`), `nsh.lock`, root `Cargo.toml` (`[workspace.package].version`), root `Cargo.lock`, and each `ext/*/Cargo.toml` and `ext/*/Cargo.lock` (including declared sibling entries inside `ext/dangofbt-native/Cargo.lock`).
4. Keep independent crates (`crates/dangofbt-domain`, `crates/dangofbt-protocol`, `crates/dangofbt-openvr-driver`) on explicit string versions (never `version.workspace = true`), and bump them only when those crates or the driver change.
5. Add matching `## [<version>] - YYYY-MM-DD` sections to both `CHANGELOG.md` and `CHANGELOG.zh.md`.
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
9. Check the draft against the candidate and the commit you reviewed. Leave it as a draft. Approval publishes the release and verifies its public tag and attachments before requesting the feed change. Publishing a GitHub release by itself does not change a feed.
10. Promote the exact verified candidate **without rebuilding**:
   - If you dispatched with `promote=true`, approve the waiting `release-promote` gate on that same run.
   - If you staged from a `v*` tag push or a `promote=false` run, dispatch `workflow_dispatch` with `channel=<beta|stable>`, `promote=true`, and `promote_run_id=<staged_run_id>`. `promote-channel` downloads `staged-release-candidate` from that run, checks version and build progression, verifies anonymous HTTPS downloads of the files, and switches the channel. Stable can advance an older Beta feed with the same signed pair. Neither release changes Main.

### Signing the release identity

Pass `--expected-build <build>` and `--commit-sha <full-sha>` to `dangofbt-release build-manifest`. Use `git rev-parse HEAD` in the checkout that built the packages, also used for `DANGOFBT_BUILD_GIT_SHA`. The workflow revision can differ when you set `ref`. The tool checks the archives against the build number and signs `build` and `commitSha` in `latest.json`.

For Beta and Stable, pass `--release-page https://github.com/DangoVR/DangoFBT/releases/tag/v<version>`. If you disable draft creation, supply the matching release before promotion. Without a signed release page the app opens the [Releases list](https://github.com/DangoVR/DangoFBT/releases).

For Main, set `--base-url` to `<updates-origin>/releases/v<version>` and omit `--release-page`. The tool signs `<base-url>/index.html` as the download page. Configure `DANGOFBT_UPDATER_NIGHTLY_URL` as `<updates-origin>/nightly/latest.json` so the app can verify the address against its configured feed.

`verify-feed` accepts older signed manifests without these fields. To promote a candidate that predates signed build identities, stage it again from the reviewed source. Never fill in missing fields from `metadata.json` or edit `latest.json` after signing.

## 4. Platform code signing

### Windows Authenticode and SignPath

- Windows and Linux releases work without commercial OS code-signing certificates. The Ed25519 manifest signature authenticates in-app updates end-to-end, while initial Windows installations show the SmartScreen unknown-publisher warning until Authenticode is active. Disclose this warning on the download page until Authenticode is enabled.
- After opening the source repository, evaluate [SignPath Foundation](https://signpath.org/terms) eligibility (bundled components, CI provenance, and approver roles).
- `build-windows` runs without signing secrets and uploads only unsigned staged data (never an `.iss` script).
- `sign-windows` runs at trusted `github.sha` only when repository variable `DANGOFBT_WIN_SIGN_ENABLED` is `true` (failing fast if `DANGOFBT_WIN_SIGN_TOOL` is unset). It inspects the staging tree first, signs a fresh `DangoFBT.exe`, `dangofbt_native.dll`, `driver_dangofbt.dll` (preserving third-party `openvr_api.dll`), and `dangofbt-updater-helper.exe`, and rebuilds the portable ZIP. It then generates `DangoFBT.iss` fresh from trusted `github.sha` templates and translations, compiles Inno Setup with `SignTool=dangofbt` and `SignedUninstaller=yes`, and verifies every signed binary and the installer with `signtool verify /pa /v` (plus leaf signer CN or O when `DANGOFBT_WIN_SIGN_PUBLISHER` is set).
- When `DANGOFBT_WIN_SIGN_ENABLED` is unset or not `true`, `sign-windows` is skipped and `stage-release` copies the unsigned Windows ZIP and installer from `build-windows` directly. Both signed and unsigned runs finish with `dangofbt-release inspect-archive`. For local Windows packaging, `scripts/package-windows.ps1` also supports unchanged-driver reuse via `DANGOFBT_PREVIOUS_SIGNED_DRIVER_DIR`.
- `DangoFBT-<version>-windows-x86_64-setup.exe` is always published as the separate `windows-x86_64-setup` manifest entry. Never rename an installer to `.zip`.

### macOS Developer ID, notarization, and ad-hoc fallback

- `build-macos` produces an ad-hoc `.app` without secrets, verifies the ad-hoc signature (`codesign --verify --deep --strict`), and archives `DangoFBT.app` with `ditto`.
- `sign-macos` runs at trusted `github.sha` only when repository variable `DANGOFBT_MACOS_SIGN_ENABLED` is `true` (failing fast if `MACOS_CERT_P12_BASE64` is unset). It extracts the bundle with `ditto`, imports the certificate into an ephemeral keychain (`security create-keychain`, `import`, and `set-key-partition-list`, deleted in `if: always()`), signs `DangoFBT.app` with `--options runtime --timestamp`, submits to `xcrun notarytool submit --apple-id ... --team-id ... --password ... --wait`, staples it with `xcrun stapler staple`, verifies Gatekeeper (`spctl --assess --type exec -vv`), re-archives with `ditto`, and runs `dangofbt-release inspect-archive`.
- When `DANGOFBT_MACOS_SIGN_ENABLED` is unset or not `true`, `sign-macos` is skipped and `stage-release` inspects and stages the ad-hoc `.app` archive from `build-macos`. Users launching an ad-hoc build on macOS must allow it through Gatekeeper on first run.

### Linux Flatpak

- Linux standalone archives (`DangoFBT-<version>-linux-x86_64.tar.gz`) carry `nsh/assets/standalone-inventory.json`.
- Managed Linux formats (`flatpak`, `deb`, `rpm`, `appimage`) must never contain `standalone-inventory.json`. `build-linux` verifies this with `dangofbt-release inspect-archive --managed`.
- Keep repository GPG keys outside untrusted build jobs when publishing to a signed Flatpak remote.

### Android keystore

- Use one persistent release keystore and strictly increasing `versionCode` (`nsh.json` `build`). Android rejects in-place upgrades signed by a different certificate.
- If any Java file under `android/java/src/` changed, rebuild `android/libs/dangofbt-android-glue.jar` with `scripts/build-android-glue.sh` before packaging.
- `build-android` passes `-ReleaseUpdates` to enable update notices in the APK destined for signing. Debug packages do not subscribe to production releases. `stage-release` aligns the APK with `zipalign`, signs it with `apksigner sign --ks-pass env:NSH_KEYSTORE_PASSWORD`, and verifies it with `apksigner verify` before assembling the candidate bundle.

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

- **Main upload.** Send `X-GitHub-Event: dangofbt-stage` and a ZIP of the candidate files, stored without compression. `X-DangoFBT-Stage` holds base64-encoded JSON with the promotion fields and `stage: true`. Sign the decoded JSON bytes with HMAC-SHA256 in `X-Hub-Signature-256`. HTTP 201 means staged only. The service must not change a feed on this request.
- **Promotion.** Under the shared lock, `promote-channel` sends a `dangofbt-promote` JSON event with the repository, version directory (`tag`), channel, build, full commit SHA, lock owner and detached manifest signature. Sign the JSON body with the same HMAC scheme. The service verifies the active owner and signed candidate. For Beta and Stable it also checks the public Git tag and release attachments.
- **Main provenance.** Both requests include the original `ciRunId` and `archiveSha256`. The service checks the ZIP against the approval and queries the CI run by ID. Require `DangoVR/DangoFBT` as both repository and head repository, `.github/workflows/ci.yml`, `push`, `main`, `completed`, `success` and the signed source SHA. Reject any mismatch. A raw GitHub webhook cannot promote a candidate.
- **Completion.** HTTP 202 means queued. The workflow queries the same endpoint with `?owner=<owner>&tag=v<version>` and waits up to 600 seconds for `success` and the expected signed files on every advancing channel. A `failure` result or timeout fails promotion. Check the active pointers before retrying.
- **Immutable releases.** `metadata.json` contains only `id`, `version`, `build` and `commitSha`, in that order, from the signed manifest (two-space indentation, trailing newline). The same build can serve multiple channels. Keep the verified release files at `/releases/v<version>/` with `Cache-Control: public, max-age=31536000, immutable`. A retry can reuse identical files but must never overwrite different content. Keep previous releases available for downloads already in progress.
- **Live build numbers.** For `check-promotion`, place each live signature next to its manifest as `<manifest>.sig`. The tool uses the signed build when available. Only legacy feeds need the matching `/releases/v<live_ver>/metadata.json` to supply the previous build. Promotion stops if this record is missing or inconsistent.
- **Anonymous verification.** The service checks the candidate against the signed manifest, verifies the hosted files over HTTPS, and switches each channel to its complete feed directory in one atomic operation. Never upload a live manifest and its signature separately. Assets, localized notes and the Main download page are served from `/releases/v<version>/`.
- **Revalidated channel pointers.** Serve `/<channel>/latest.json` and `/<channel>/latest.json.sig` with `Cache-Control: public, max-age=60, must-revalidate`.
- **Channel isolation.** Unreleased channels return HTTP 404. `check-promotion` checks the build numbers on all three feeds. `advance_beta` allows Stable to advance an older published Beta feed. Only a verified Main build can change `nightly`.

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

1. Pause new releases. Wait for active publishers to finish and acquire the same `promotion.json` lock as a normal promotion.
2. Select a verified release previously served on the affected channel. For `nightly`, select a Main build only. Merely having files under `releases/` does not establish that a release was ever live.
3. Verify the immutable release, then restore its signed pair by switching the channel directory atomically. Verify the public feed with `dangofbt-release verify-feed` and confirm the expected version before unlocking.
4. Ship the fix with a higher version and build. Restoring a feed stops distribution of a bad release but never forces installed clients to downgrade.

### Switching channels

In **Settings → About**, select Stable, Beta or Main. Changing the subscription alone never installs software. When the target is the current binary, there is nothing to reinstall. Within a channel, Stable and Beta advance by version, and Main advances by signed build number. To change channels, confirm installation of the complete target package even if its version is lower. The client still checks the signed manifest and the package size and digest.

Windows Setup and writable standalone copies save the current configuration under `channel-backups/<timestamp>-<version>/` in the configuration directory before switching. To recover settings, close DangoFBT, keep a copy of the current configuration, and restore the saved files and profile directories with the matching application version. An older version may not understand newer profile fields.

Managed packages use their package manager. On mobile, follow the release link. Android requires a compatible signing certificate and a non-decreasing `versionCode`. Keep the subscription and wait for a compatible release rather than uninstalling and losing data.

## 7. Ed25519 key rotation

### Planned rotation

1. Generate the successor keypair offline (`nsh keygen dangofbt-updates-v2`).
2. Prepare a bridge release whose embedded `nsh/assets/nsh-updater.json` points to the new channel paths (for example, `/dangofbt/v2/stable/latest.json`, `/dangofbt/v2/beta/latest.json`, and `/dangofbt/v2/nightly/latest.json`). `.github/workflows/release.yml`, the packaging scripts, and `dangofbt-release` all support `stable`, `beta`, and `nightly`.
3. Run `workflow_dispatch` with `embedded_public_key=<new_public_key>` while keeping `DANGOFBT_UPDATER_PUBLIC_KEY` and `DANGOFBT_UPDATER_SECRET_KEY` on the **old** key. Approve signing in `release-sign` even for Main. The build jobs embed the successor public key inside the archives. `stage-release` passes `--embedded-public-key` to `dangofbt-release build-manifest` so archive inspection checks the successor key while signing `latest.json` with the old secret key.
4. Promote the bridge release onto the **old** channel paths. For Main, use a separate eligible `main` push and its successful `ci_run_id` and `ref`. A Stable bridge cannot advance `nightly`. For a separate promotion run, supply the same `embedded_public_key`. The approval includes this key for archive inspection only. The service still verifies the manifest with the old public key.
5. Set `DANGOFBT_UPDATER_SECRET_KEY` in both `main-sign` and `release-sign` to the new seed. Update `DANGOFBT_UPDATER_PUBLIC_KEY`, `DANGOFBT_UPDATES_ORIGIN`, and channel URLs for subsequent releases.
6. Keep the old channel paths serving the signed bridge release so older installations that skipped intermediate versions upgrade onto the new key.

### Emergency rotation (lost or compromised key)

A compromised key cannot authenticate its own replacement.

1. Immediately remove or halt the compromised channel feeds (`/nightly/latest.json*`, `/beta/latest.json*`, and `/stable/latest.json*`) and revoke access to the leaked secret.
2. Generate a fresh Ed25519 keypair offline and update `DANGOFBT_UPDATER_PUBLIC_KEY` and `DANGOFBT_UPDATER_SECRET_KEY`.
3. Build a new higher-version release embedding the new public key and publish it through an independent trusted channel (GitHub Releases, signed Windows Setup, Flatpak, or the official download page) with clear user upgrade instructions.
4. Keep the compromised channel offline permanently.

## SteamVR release acceptance

Validate all six checks on each shipped SteamVR target (Windows and Linux) before marking that target supported or promoting a Beta or Stable release:

1. **Clean SteamVR installation.** Start from a clean SteamVR installation and install the staged DangoFBT package.
2. **Virtual tracker poses.** Confirm that SteamVR receives valid virtual tracker poses from DangoFBT.
3. **Controller bindings.** Bind and trigger all five SteamVR controller actions (yaw reset, full reset, mounting calibration, feet-only mounting calibration, and pause or resume tracking).
4. **Process restarts.** Restart both SteamVR and DangoFBT and verify that tracker poses and controller bindings reconnect cleanly.
5. **In-place upgrade.** Upgrade to the new package without losing SteamVR tracker role assignments or controller binding assignments.
6. **Clean uninstall.** Uninstall DangoFBT without removing a separately installed upstream SlimeVR driver.
