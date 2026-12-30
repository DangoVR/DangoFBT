# DangoFBT on iPadOS

The iPad-only app shares the NSH screens and Rust engine with desktop and Android. The app targets iPadOS 16 or later. [Apple requires an M-series iPad for DriverKit](https://developer.apple.com/documentation/driverkit/creating-drivers-for-ipados). The iPad device-family setting alone does not restrict the chip.

Use [scripts/package-ipados.sh](../scripts/package-ipados.sh) for both targets. A bare `nsh package` produces only the host app. The script adds [Settings.bundle](../ios/Settings.bundle/Root.plist), builds the hardware driver for devices, and signs the completed bundle when profiles are supplied. Separate output directories preserve the macOS app and keep simulator, unsigned, and signed products apart.

## Local simulator

On an Apple silicon Mac, select Xcode with an installed iPad runtime. Install the [NSH v0.11.1 macOS CLI and iOS runtime](https://github.com/longbridge/nsh/releases/tag/v0.11.1) into the same directory. Put `nsh/bin` and rustup Cargo on `PATH` as described in [Build from source](../README.md#build-from-source). Set `IPAD_UDID` to the booted iPad simulator's identifier.

```sh
rustup target add aarch64-apple-ios-sim aarch64-apple-ios
scripts/verify.sh --nsh
scripts/package-ipados.sh simulator
xcrun simctl install "$IPAD_UDID" .nsh/out/ios-simulator/DangoFBT.app
```

Open `dev.dangovr.dangofbt` normally for network tracking. For the HID smoke test, relaunch with the single process argument `dangofbt-sim-hid`:

```sh
xcrun simctl launch --terminate-running-process "$IPAD_UDID" dev.dangovr.dangofbt dangofbt-sim-hid
```

- Expect a v3 receiver named `SIM-HID` and one stationary tracker marked **OK** on Home. The fixture waits for the real server hello and tracker list request before returning registration and 50 Hz identity rotations.
- Fixture runs bind listeners to loopback, default to an ephemeral tracker port, and use a separate `sim-hid` profile directory. A normal launch uses UDP 6969 by default and stores profiles under the app container's `Library/Application Support/dev.dangovr.dangofbt`. Explicit config and port overrides still apply.
- Open **DangoFBT → Settings → Trackers → SlimeNRF USB HID**. **Open system settings** launches Settings. On the iOS 27 simulator it can land on General. Navigate to **Apps → DangoFBT** to see the read-only USB HID row and simulator explanation. The simulator excludes the driver and has no Apple driver approval switch.
- The simulator does not exercise DriverKit matching, USB transfers, code signing for devices, or hardware approval. The physical app excludes the simulator fixture.

For faster local packaging, set `CARGO_PROFILE_RUNNER_LTO=off`, `CARGO_PROFILE_RUNNER_CODEGEN_UNITS=16`, and `CARGO_PROFILE_RUNNER_OPT_LEVEL=1` on the package command. Release builds can use the NSH defaults.

## DriverKit user client

The [USBDriverKit extension](../ios/SlimeNRF/SlimeNRF.cpp) matches HID protocol 0 on configuration 1 for `1209:7690` receivers and `1209:7692` direct trackers. The [matching dictionaries](../ios/SlimeNRF/Info.plist) cover HID first (interface 0) and HID after the two CDC interfaces (interface 2). The driver validates the descriptor and opens the HID interface only. It requires interrupt IN and uses either interrupt OUT or a class SET_REPORT request. The [Rust adapter](../ext/dangofbt-native/src/ios_hid.rs) connects to the first eligible `dev.dangovr.dangofbt.SlimeNRF` service with user-client type 0. It skips direct trackers when **Trackers over USB** is off. One worker owns the connection.

| Selector | Request | Successful response |
|---|---|---|
| 0, describe | Empty | Version byte 1, little-endian u16 VID and PID, then 0 to 59 UTF-8 serial bytes without a terminator. Malformed or non-ASCII USB serial strings are omitted. |
| 1, read | Little-endian u32 timeout in milliseconds, capped at 100 | One 1 to 64 byte input report, or zero bytes on timeout. Preserve a leading zero in v3 payloads. |
| 2, write | Exactly 64 bytes containing the pure unnumbered USB output report payload | Empty. The driver sends all 64 bytes unchanged via interrupt OUT or control `SET_REPORT` (report ID 0 in `wValue = 0x0200`) and rejects short transfers (`kIOReturnUnderrun`). The write deadline is 250 ms. |

The driver uses CPU-writable DMA buffers and a reentrant completion queue so an interrupt can wake a sleeping client. One interrupt IN stays pending across idle polls within a session. On reconnect, the driver discards the previous session's read before the new handshake. A read deadline returns an explicit zero-length buffer. Otherwise the caller can see its original 64-byte capacity and mistake it for a report. After copying a report the driver immediately submits the next read. A timed-out interrupt OUT is aborted before the buffer can be reused.

A stalled control SET_REPORT during the initial hello permits passive v2 reads from input-only firmware. The host skips the v2 event probe and disables firmware queries in that case. V3 still requires a tracker list request. Other I/O failures close ingress and the worker retries after one second. Shutdown joins the worker before shutting down the engine. High-rate packets stay in native code.

## OSCQuery on the local network

Allow DangoFBT access to the local network on the iPad. The app declares `_oscjson._tcp` and `_osc._udp` in [nsh.json](../nsh.json). The iPad [Bonjour adapter](../crates/dangofbt-bridge-osc/src/oscquery_http/bonjour.rs) uses [Apple DNS-SD](../crates/dangofbt-host-core/src/mdns/bonjour.c) to publish these services and browse for VRChat clients. It resolves each client on the interface that found it, handles service removal, and retries after permission changes. OSCQuery clients supply the OSC port through `/?HOST_INFO`. OSC UDP services advertise their port directly. The app can discover clients while tracker output is disabled.

These declared Bonjour services work without a raw multicast grant. [Apple requires a separate entitlement](https://developer.apple.com/documentation/bundleresources/entitlements/com.apple.developer.networking.multicast) for raw IP multicast and UDP broadcast, including Wi-Fi trackers that rely on broadcast discovery. Packaging retains it when the app profile grants it. For other profiles configure a Wi-Fi tracker to send directly to the iPad's LAN address on UDP 6969 if its firmware supports this. Radio trackers paired to a USB receiver use DriverKit independently of LAN permissions.

To verify discovery from a Mac on the same LAN, run `dns-sd -Z _oscjson._tcp local.` and `dns-sd -Z _osc._udp local.` separately. Look up the DangoFBT instance, then request `http://<advertised-host>:<http-port>/?HOST_INFO`. Check that `OSC_PORT` agrees with the UDP service. For the reverse direction, enable VRChat OSC output and automatic discovery, advertise a test client whose name starts with `VRChat-Client`, and check its advertised UDP port for OSC bundles. The simulator HID fixture binds to loopback and skips these advertisements.

## Current hardware status

Verified on an M2 iPad Pro 12.9-inch (6th generation) running iPadOS 27.0.1 with a development build:

- **USB DriverKit.** Matched a `1209:7690` receiver through a dock, streamed 64-byte v2 reports, displayed six radio trackers with battery and signal readings, and rediscovered them after an app relaunch.
- **OSCQuery and OSC output.** Published both Bonjour services over Wi-Fi without a multicast entitlement, discovered a Mac test client, streamed OSC bundles from the active solver, and followed port re-advertisement and withdrawal. With no assigned inputs, the [engine](../crates/dangofbt-engine/src/core.rs) uses its 10 Hz idle tick.

On the M2 iPad Pro 12.9-inch (6th generation) with six radio trackers through one v2 receiver and one tracker assigned to the left thigh, the Mac test client received 1,158 valid OSC bundles in 20 seconds, then resumed from a 3.5-second suspension with 569 valid bundles in 10 seconds.

Still unverified on physical hardware:

- Direct USB trackers (`1209:7692`) and physical v3 receivers (v3 framing is currently covered only by the simulator fixture).
- Background operation and screen lock.
- Distribution signing and provisioning.

```sh
cargo clippy --manifest-path ext/dangofbt-native/Cargo.toml --target aarch64-apple-ios --lib -- -D warnings
cargo clippy --manifest-path ext/dangofbt-viewport-nshm/Cargo.toml --target aarch64-apple-ios --lib -- -D warnings
scripts/package-ipados.sh device
```

`dangofbt-steamvr-nshm` is omitted on iOS via `targets` in [nsh.json](../nsh.json). Without signing inputs, inspect `.nsh/out/ios-device/DangoFBT.app/SystemExtensions/dev.dangovr.dangofbt.SlimeNRF.dext`. The arm64 DriverKit 22 binary and the arm64 iOS app can be checked locally. Installation requires provisioning both targets for the same development team.

### Local development signing

Use an iPad development profile for `dev.dangovr.dangofbt` with DriverKit communication enabled and an installed Xcode development profile for `dev.dangovr.dangofbt.SlimeNRF` on the same team. Both profiles must cover the device. Set `IPAD_DEVICE` to the paired physical device identifier.

```sh
IPADOS_APP_PROFILE="/absolute/path/to/DangoFBT.mobileprovision" \
IPADOS_BUILD_NUMBER=8 scripts/package-ipados.sh development
xcrun devicectl device install app --device "$IPAD_DEVICE" .nsh/out/ios-development/DangoFBT.app
xcrun devicectl device process launch --device "$IPAD_DEVICE" dev.dangovr.dangofbt
```

The script uses local profiles without requesting portal updates. Xcode signs the driver and the script uses the same certificate for the app, verifies the nested signatures, and writes `.nsh/out/ios-development/DangoFBT.ipa`. The [development USB entitlement](../ios/SlimeNRF/SlimeNRF-Development.entitlements) matches Xcode's wildcard vendor grant. Matching dictionaries and runtime descriptor checks still limit the driver to the two SlimeNRF products. Keep the wildcard out of distribution builds.

`IPADOS_BUILD_NUMBER` defaults to `build` in `nsh.json`. Set it to an integer from 1 to 65535 to override the build shown in About, the app and driver bundle versions, and the build used for update checks. For a `-main.B` preview, the build must equal `B`.

Enable SlimeNRF under **Settings → General → Drivers** or **Settings → Apps → DangoFBT → Drivers**. Connect the receiver and check Home for the individual wireless trackers. During development an older driver can stay loaded across an app install while USB is attached. Disconnect and reconnect the receiver to load the new extension. For direct trackers enable **Trackers over USB** in **Settings → Trackers → Advanced settings** inside DangoFBT.

### Manual signing

1. Provision `dev.dangovr.dangofbt` for the driver communication entitlement in [nsh.json](../nsh.json).
2. Install an Xcode DriverKit provisioning profile for `dev.dangovr.dangofbt.SlimeNRF` that grants the [driver and USB transport entitlements](../ios/SlimeNRF/SlimeNRF.entitlements). See [Apple's USB transport entitlement](https://developer.apple.com/documentation/bundleresources/entitlements/com.apple.developer.driverkit.transport.usb).
3. Supply all three signing inputs. The app profile is a file path. The driver profile is the installed profile's name or UUID.

```sh
IPADOS_SIGN_IDENTITY="Apple Distribution: ..." \
IPADOS_APP_PROFILE="/absolute/path/to/DangoFBT.mobileprovision" \
IPADOS_DRIVER_PROFILE="..." \
scripts/package-ipados.sh device
```

Setting `IPADOS_ALLOW_DEV_SIGN=1` relaxes `get-task-allow` verification for the host application only. The device-signed DriverKit extension still rejects `get-task-allow` unconditionally. To sign both bundles with development profiles, use the [Local development signing](#local-development-signing) workflow (`scripts/package-ipados.sh development`).

Xcode signs the extension. The script then re-signs the app with its NSH-generated entitlements and verifies the signatures before producing `.nsh/out/ios-device-signed/DangoFBT.ipa`.

Only distribution builds check for updates. Simulator, unsigned device, development, and `IPADOS_ALLOW_DEV_SIGN=1` builds omit the update feed.

Verify each signed variant on hardware. Check disconnect and reconnect, idle reads, suspend and resume, local network permission, and OSCQuery discovery. See [Apple's local network privacy guidance](https://developer.apple.com/documentation/technotes/tn3179-understanding-local-network-privacy).
