# SolarXR Client RPC, Data Feed & Driver Contract

This document defines the supported SolarXR FlatBuffers protocol contract implemented by `dangofbt-host` and `dangofbt-protocol`.

## Transports & Parity

Both desktop IPC (`AF_UNIX` primary `DangoFBTRpc` + optional non-fatal compatibility `SlimeVRRpc`, little-endian `u32` total-length framing) and SolarXR WebSocket (default `:21115` + optional non-fatal compatibility `:21110`, RFC 6455 binary frames) share the same session and driver engines (`DriverRegistry`):

- **RPC requests/responses**: Supported on both `AF_UNIX` and WebSocket.
- **Data feeds (`PollDataFeed`, `StartDataFeed`, `CloseDataFeed`)**: Periodic feeds and field masks are supported on both `AF_UNIX` and WebSocket.
- **Driver sessions (`driver_protocol`)**: Driver handshakes, tracker registration/updates, `SkeletonUpdate`, `BoneBatteryUpdate`, and `BoneRoutingSettingsResponse` are supported on both `AF_UNIX` and WebSocket.
- **Disabling compatibility listeners**: Set `DANGOFBT_DISABLE_SLIMEVR_IPC_COMPAT=1` to bind only `DangoFBTRpc` (and `@DangoFBTRpc-<effective UID>` on Linux), or `DANGOFBT_DISABLE_SLIMEVR_WS_COMPAT=1` (or `--no-compat` on `dangofbt-server`) to disable the `:21110` sibling WebSocket listener.

### Desktop IPC Socket Path Resolution

1. `DANGOFBT_SOCKET_DIR` environment variable, falling back to `SLIMEVR_SOCKET_DIR` (if set and non-empty).
2. **Windows**: `%TEMP%` (falling back to `std::env::temp_dir()`; if `%TEMP%\DangoFBTRpc` is blocked by an ordinary file, falls back to `%TEMP%\dangofbt\DangoFBTRpc`).
3. **Linux**:
   - Under Steam Pressure Vessel (`PRESSURE_VESSEL_RUNTIME` set): `$XDG_DATA_HOME/dev.slimevr.SlimeVR` or `$HOME/.local/share/dev.slimevr.SlimeVR`.
   - Otherwise `$XDG_RUNTIME_DIR` if set and non-empty.
   - Fallback when neither is set: `std::env::temp_dir()` (`/tmp`).
   - The host also listens on the Linux abstract socket `@DangoFBTRpc-<effective UID>` and, unless compatibility IPC is disabled, the non-fatal compatibility abstract socket `@SlimeVRRpc` so Steam Pressure Vessel and upstream drivers can reach it across mount namespaces. Both peers check the other process’s UID via `SO_PEERCRED`. If either abstract name is occupied, the remaining sockets still work.
   - The bundled driver tries `DangoFBTRpc` file paths first, then `@DangoFBTRpc-<effective UID>`, then `@SlimeVRRpc`, then `SlimeVRRpc` file paths. An explicit socket directory disables abstract IPC on both sides. An explicit driver socket path is tried alone.
4. **Other Unix**: `$XDG_RUNTIME_DIR`, falling back to `config_dir`.

## Wire Versions

- **Rewrite** (`WireVersion::Rewrite`, `solarxr-protocol` `0cc2fc93f`): Primary schema for desktop IPC, driver sessions, bone routing, reset cancellation, and telemetry. Clients that read `TrackerInfo` or send `UpdateTrackerRequest` need this layout: `force_manual_mounting` precedes `display_name` in both tables.
- **Legacy** (`WireVersion::Legacy`, SlimeVR v21 `00c38a6`): Supported for backwards-compatible RPC and data-feed clients.

## Supported Client RPCs

| Request | Wire Version | Response / Effect |
| --- | --- | --- |
| `HeartbeatRequest` | Rewrite, Legacy | `HeartbeatResponse` |
| `ResetRequest` | Rewrite, Legacy | Immediate (`delay <= 0` or omitted): executes reset and replies `ResetStatus::Finished` (or `Failed` on Rewrite). Delayed (`delay > 0`): schedules nonblocking reset off the IPC loop, immediately replies `ResetStatus::Started`, and emits `ResetStatus::Finished`/`Failed` when due. For `ResetType::Mounting` with empty `body_parts`, selects `MountingStep` when configured `mounting_method == Step`, otherwise `MountingPose`. |
| `CancelResetRequest` | Rewrite | Cancels any pending delayed reset on the session and emits `ResetStatus::Canceled`. |
| `ClearMountingResetRequest` | Rewrite, Legacy | Submits `Command::Reset(ResetKind::ClearMounting)`. |
| `SetPauseTrackingRequest` | Rewrite, Legacy | Submits `Command::SetPauseTracking(paused)` and replies `TrackingPauseStateResponse(paused)`. |
| `TrackingPauseStateRequest` | Rewrite, Legacy | Replies `TrackingPauseStateResponse` with current `tracking_paused` state. |
| `AssignTrackerRequest` / `UpdateTrackerRequest` | Rewrite, Legacy | Updates the assignment, optional manual orientation and custom name together. Rewrite also sets `force_manual_mounting` (omitted means false) and accepts `bone_offset` for the assigned role. A Legacy edit to the same role preserves the existing lock. |
| `ResetTrackerAssignments` | Rewrite | Clears bone assignments for all assigned trackers in the active profile epoch. |
| `AddUnknownDeviceRequest` | Rewrite | Allows (`add = true`) or dismisses (`add = false`) a pending Wi-Fi device by MAC/host. |
| `ForgetDeviceRequest` | Rewrite | Submits `Command::ForgetWifiDevice` for the given MAC/host. |
| `ServerInfosRequest` | Rewrite, Legacy | Replies `ServerInfosResponse` with local IP address when available. |
| `ResetsSettingsRequest` | Rewrite | Replies `ResetsSettingsResponse` with current reset settings and configured `mounting_method`. |
| `TrackingChecklistRequest` | Rewrite, Legacy | Replies `TrackingChecklistResponse` with active checklist steps and validity. |
| `StatusSystemRequest` | Legacy | Replies `StatusSystemResponse`. |
| `BoneRoutingSettingsRequest` | Rewrite | Replies `BoneRoutingSettingsResponse` and subscribes the session to live routing broadcasts whenever routing or output states change. |
| `DriverSettingsRequest` (`114`) | Rewrite | Replies `DriverSettingsResponse` (`115`) and subscribes the session to live driver settings broadcasts. For un-negotiated driver peers, `controller_tracking_fallback` is projected as `false` for safety. |
| `ChangeDriverSettingsRequest` (`116`) | Rewrite | Atomically updates `driverConfig` settings with physical slot-presence decoding (legacy 2-field clients preserve fallback config; toggle-only clients preserve ranges; full snapshots validate `0.05..=2.0 m` deadzone, `0.10..=4.0 m` range, and `>= 0.05 m` gap) and broadcasts updated `DriverSettingsResponse` (`115`). |
| `StartTelemetryRequest` / `StopTelemetryRequest` | Rewrite | Toggles session telemetry and emits `TelemetryUpdateResponse` with live tracker counts. |
| `AutoBoneProcessRequest` (`RECORD` / `PROCESS`) | Rewrite | Starts AutoBone recording or advances recording to optimization, subscribing the session to live `AutoBoneProcessStatusResponse` progress and final `AutoBoneEpochResponse` proportion estimates (`SAVE`/`NONE` complete immediately with `success = false`). |
| `AutoBoneStopRecordingRequest` | Rewrite | Finishes an active AutoBone recording early and starts optimization. |
| `AutoBoneCancelRecordingRequest` | Rewrite | Cancels the active AutoBone job and replies `AutoBoneProcessStatusResponse` (`completed = true`, `success = false`). |
| `AutoBoneApplyRequest` | Rewrite | Atomically applies the ready AutoBone proportion estimates to the active user profile epoch. |

Decoded-but-unsupported legacy/GUI-only requests (`SettingsRequest`, `ChangeSettingsRequest`, `StartWifiProvisioningRequest`, `StopWifiProvisioningRequest`) are safely ignored without closing the session.

## Data Feeds & Field Masks

`PollDataFeed` and `StartDataFeed` decode `DataFeedConfig` (`minimum_time_since_last`, `data_mask: DeviceDataMask`, `bone_mask: BoneMask`) and honor field masks per feed:

- **Device metadata** (`DeviceDataMask.device_data`): Controls device-level `custom_name` and `hardware_status` (battery percentage and voltage).
- **Tracker measurements** (`DeviceDataMask.tracker_data: TrackerDataMask`): Independently gates `info`, `status`, `rotation` (sensor quaternion), `position`, `temp`, `linear_acceleration`, `rotation_reference_adjusted`, and `tps`.
- **Skeleton output** (`DataFeedConfig.bone_mask: BoneMask`): When absent, bones are omitted; when present, each bone is encoded with `BoneMask` fields (`body_part`, `bone_length`, `rotation`, `orientation`, `head_position`, `tail_position`, `linear_velocity`, `angular_velocity`).

## Bone Routing Output States

`BoneRoutingSettingsResponse` includes all bones (including rows with empty output lists) and distinguishes output lifecycle states:

- `Inactive`: Output is disabled in settings.
- `Enabled`: Output is enabled in settings, but has no active connection/target (e.g. driver disconnected, VRChat OSC has no active target, or VMC output has an error/no target).
- `Active`: Output is enabled and actively connected/routing.

## Driver Protocol & Hardware-ID Ownership

A shared `DriverRegistry` spans all `AF_UNIX` and WebSocket driver sessions in a `RunningServer`:

- Duplicate active `driver_name` handshakes are rejected with `HandshakeStatus::RejectedDuplicate`.
- Each registered `hardware_identifier` is owned exclusively by the claiming driver session; another driver session attempting to claim the same `hardware_identifier` receives `AddTrackerStatus::Error`.
- Closing or dropping a driver session releases its driver name and all owned hardware IDs.

### Tracker acceleration and pose timing

`UpdateTrackerPosition` (`8`) accepts the standard inline `linear_acceleration` (`Vec3f`, slot 5) without a handshake extension. A finite vector in m/s² takes precedence over the estimate from `linear_velocity`. The bundled OpenVR driver supplies velocity, so the host estimates acceleration for it.

Desktop peers negotiate `DRIVER_EXT_POSE_TIME_V2` (`1 << 5`) to send `retrieved_at_ns` and `reference_generation` as a pair of aligned `u64` fields in slots 6 and 7. A partial pair is invalid. Without negotiation or when both fields are absent, the host uses receive time. Bit 1 is retired because the v1 timestamp occupied slot 5.

### Controller finger tracking (Desktop IPC)

`DRIVER_EXT_SKELETAL_HANDS_V1` (`1 << 4`) enables `SkeletalHands` (`243`), which reports live hand coverage. Peers that also negotiate `DRIVER_EXT_NATIVE_HANDS_V1` (`1 << 6`) exchange two additional messages. Each carries a single `u8` mask in slot 0: bit 0 for left, bit 1 for right.

- `NativeHandConfig` (`244`, server → driver) reports hands with assigned finger sensors and SteamVR output. The server sends the initial configuration and changes, including zero to withdraw both hands. Live samples are not required.
- `NativeHandStatus` (`245`, driver → server) reports changes in which of those hands have a connected controller but no registered skeleton. Zero clears the reconnect notice.

### Negotiated `EXT_FALLBACK_V1` Extension (Desktop IPC)

Over desktop `AF_UNIX` (`DangoFBTRpc` / `SlimeVRRpc`), the bundled `dangofbt` OpenVR driver and `dangofbt-host` negotiate `EXT_FALLBACK_V1` (`DANGOFBT_EXTENSION_NAMESPACE = 0x4447_4642` / `"DGFB"`, `flag = 1 << 0`) via trailing slots on `HandshakeRequest` (`2`) and `HandshakeResponse` (`3`). The handshake also accepts the legacy `SLIMEVR_RUST_EXTENSION_NAMESPACE` (`0x534C_5253` / `"SLRS"`) for shared capabilities:

- `SkeletonUpdate` (`9`) carries trailing 8-byte-aligned `SkeletonSyncMeta` (`pose_sequence`, `calibration_generation`, `solved_at_ns`, `fallback_revision`) and substitutes un-leaded solved poses for eligible hand bones.
- `FallbackEligibilityUpdate` (`DriverMessage` `240`, Server → Driver) carries authoritative per-hand eligibility, `source_epoch`, circular-dependency filtering, bounded `Full`-reset calibration tickets, and effective fallback settings.
- `FallbackStatusUpdate` (`DriverMessage` `241`, Driver → Server) reports hook lifecycle status, per-hand runtime state/reason, bound controller serial, virtual-hand suppression state, and divergence at 2 Hz or on state transition.

## Raw HID Forwarding Frames (Desktop IPC)

While `dangofbt-host` owns a local or remote (`transport-hid-forward`) SlimeNRF HID receiver, other local tools read its input reports and write output reports through the same `DangoFBTRpc` / `SlimeVRRpc` stream. A frame whose payload starts with the four bytes `DFH1` (`44 46 48 31`) is a HID forwarding message; every other payload is SolarXR. The host interprets no report byte: a client states which reports it wants. The layout is specified by `dangofbt_protocol::ipc_hid` (`crates/dangofbt-protocol/src/ipc_hid.rs`).

- **Requests** (client → server): `LIST` (`0x01`), `SUBSCRIBE` (`0x02`: an echo `tag u32`, the receiver's USB serial number, and 1–16 byte tests of `offset u8, mask u8, value u8` over the 64-byte input report without Report ID), `UNSUBSCRIBE` (`0x03`: `id u32`), `SEND` (`0x04`: `tag u32`, USB serial number, then 1–64 output bytes to the end of the frame — either a short command or the pure 64-byte USB payload without Report ID; a 65-byte legacy frame with leading Report ID `0x00` is also accepted and stripped to its 64-byte payload). Integers are little-endian; a serial number is its byte length as `u8` followed by UTF-8 bytes.
- **Answers** (server → client): `DEVICES` (`0x81`: each open receiver with its USB serial number, announced dongle ID, USB IDs and protocol generation; `protocol` is `0` until the first report arrives so unpaired receivers can still be discovered and paired), `SUBSCRIBED` (`0x82`: the echoed tag and a connection-wide `id`), `UNSUBSCRIBED` (`0x83`), `SENT` (`0x84`: the echoed tag and whether the report was written, failed with an OS error code, or never written; input-only receivers return `FAILED` with detail `0` without issuing a USB write), `REJECTED` (`0x8F`: the echoed tag, the request's opcode and a static reason code).
- **Events**: `REPORTS` (`0x85`: `id`, a closed flag, the number of reports lost since the previous frame, and up to 64 input reports of up to 64 bytes each without Report ID). The frame carrying the closed flag is the last one of a subscription whose receiver closed or when the client stops sending (carrying any remaining dropped-report count). Silent unpaired receivers periodically reopen after ~3 s without input, ending active subscriptions with `REPORTS_CLOSED`; pairing tools should handle `REPORTS_CLOSED` and re-discover/re-subscribe after reopen.
- **Host coordination**: the host owns the receiver's sole legacy tracking-event subscription (`0xFE` command with `0xE0` op after the sequence byte); `SEND` rejects frames attempting to overwrite it with `INVALID_REPORT`. Forwarded writes are deferred during an internal firmware query or an OTA quiet period, except writes from the IPC connection whose recent write initiated the active OTA session.
- **Timing**: the receiver thread copies matching input reports into a preallocated per-subscription ring (256 reports, no heap allocation) and wakes the desktop IPC loop on delivered reports, completed `SENT` outcomes, and receiver closure, so an idle client receives them in a few milliseconds rather than waiting for the loop's 50 ms idle poll. Output reports wait in a 64-entry queue and are written by the receiver thread when its current read returns (within 100 ms on a silent device, at most 1 per poll); the transport prepends a synthetic Report ID `0` where HIDAPI requires one. `SENT` reports how the write ended.
- **Limits**: 256 subscriptions in all, 32 subscriptions and 32 sends awaiting their answer per connection; a connection's subscription IDs mean nothing on another connection. A client that falls behind pauses receiving extra `REPORTS` frames and loses reports (counted in the next or closing `REPORTS` frame) instead of stalling SolarXR traffic on the same stream or slowing the receiver. Half-closing the write side after `SEND` keeps the stream open (up to 5 s for deferred writes) until pending `SENT` answers are flushed; dropping or write-failing a client cancels queued writes that have not been written yet. Every client is still offered the driver handshake announcement; a forwarding-only client ignores frames without `DFH1`.
