# SolarXR client RPC, data feed, and driver contract

This document defines the SolarXR FlatBuffers protocol contract implemented by `dangofbt-bridge-solarxr`, `dangofbt-host`, and `dangofbt-protocol`.

## Transports and parity

Both desktop IPC (`AF_UNIX` primary `DangoFBTRpc` plus optional non-fatal compatibility `SlimeVRRpc`, little-endian `u32` total-length framing) and SolarXR WebSocket (default `:21115` plus optional non-fatal compatibility `:21110`, RFC 6455 binary frames) share the same session and driver engines (`DriverRegistry`):

- **RPC requests and responses.** Supported on both `AF_UNIX` and WebSocket.
- **Data feeds (`PollDataFeed`, `StartDataFeed`, `CloseDataFeed`).** Periodic feeds and field masks work on both `AF_UNIX` and WebSocket.
- **Driver sessions (`driver_protocol`).** Driver handshakes, tracker registration and updates, `SkeletonUpdate`, `BoneBatteryUpdate`, and `BoneRoutingSettingsResponse` work on both `AF_UNIX` and WebSocket.
- **Disabling compatibility listeners.** Set `DANGOFBT_DISABLE_SLIMEVR_IPC_COMPAT=1` to bind only `DangoFBTRpc` (and `@DangoFBTRpc-<effective UID>` on Linux), or set `DANGOFBT_DISABLE_SLIMEVR_WS_COMPAT=1` (or pass `--no-compat` to `dangofbt-server`) to disable the `:21110` sibling WebSocket listener.

### Desktop IPC socket path resolution

1. `DANGOFBT_SOCKET_DIR` environment variable, falling back to `SLIMEVR_SOCKET_DIR` when set and non-empty.
2. **Windows.** `%TEMP%` (falling back to `std::env::temp_dir()`; if `%TEMP%\DangoFBTRpc` is blocked by an ordinary file, falls back to `%TEMP%\dangofbt\DangoFBTRpc`).
3. **Linux.**
   - Under Steam Pressure Vessel (`PRESSURE_VESSEL_RUNTIME` set): `$XDG_DATA_HOME/dev.dangovr.DangoFBT` or `$HOME/.local/share/dev.dangovr.DangoFBT`.
   - Otherwise `$XDG_RUNTIME_DIR` when set and non-empty.
   - Fallback when neither is set: `std::env::temp_dir()` (`/tmp`).
   - The host also listens on the Linux abstract socket `@DangoFBTRpc-<effective UID>` and, unless compatibility IPC is disabled, the non-fatal compatibility abstract socket `@SlimeVRRpc` so Steam Pressure Vessel and upstream drivers can reach it across mount namespaces. Both peers verify the other process's UID via `SO_PEERCRED`. If either abstract name is occupied, the remaining sockets still work.
   - The bundled driver tries `DangoFBTRpc` file paths first, then `@DangoFBTRpc-<effective UID>`, then `@SlimeVRRpc`, then `SlimeVRRpc` file paths. An explicit socket directory disables abstract IPC on both sides. An explicit driver socket path is tried alone.
4. **Other Unix.** `$XDG_RUNTIME_DIR`, falling back to `config_dir`.

## Wire versions

- **Rewrite** (`WireVersion::Rewrite`, `solarxr-protocol` `0cc2fc93f`). Primary schema for desktop IPC, driver sessions, bone routing, reset cancellation, and telemetry. Clients that read `TrackerInfo` or send `UpdateTrackerRequest` need this layout, where `force_manual_mounting` precedes `display_name` in both tables.
- **Legacy** (`WireVersion::Legacy`, SlimeVR v21 `00c38a6`). Supported for backwards-compatible RPC and data-feed clients.

## Supported client RPCs

| Request | Wire version | Response or effect |
| --- | --- | --- |
| `HeartbeatRequest` | Rewrite, Legacy | `HeartbeatResponse`. |
| `ResetRequest` | Rewrite, Legacy | Immediate (`delay <= 0` or omitted): runs reset and replies `ResetStatus::Finished` (or `Failed` on Rewrite). Delayed (`delay > 0`): schedules a nonblocking reset off the IPC loop, immediately replies `ResetStatus::Started`, and emits `ResetStatus::Finished` or `Failed` when due. For `ResetType::Mounting` with empty `body_parts`, selects `MountingStep` when configured `mounting_method == Step`, otherwise `MountingPose`. |
| `CancelResetRequest` | Rewrite | Cancels any pending delayed reset on the session and emits `ResetStatus::Canceled`. |
| `ClearMountingResetRequest` | Rewrite, Legacy | Submits `Command::Reset(ResetKind::ClearMounting)`. |
| `SetPauseTrackingRequest` | Rewrite, Legacy | Submits `Command::SetPauseTracking(paused)` and replies `TrackingPauseStateResponse(paused)`. |
| `TrackingPauseStateRequest` | Rewrite, Legacy | Replies `TrackingPauseStateResponse` with current `tracking_paused` state. |
| `AssignTrackerRequest` / `UpdateTrackerRequest` | Rewrite, Legacy | Updates assignment, optional manual orientation, and custom name together. Rewrite also sets `force_manual_mounting` (omitted means false) and accepts `bone_offset` for the assigned role. A Legacy edit to the same role preserves the existing lock. |
| `ResetTrackerAssignments` | Rewrite | Clears bone assignments for all assigned trackers in the active profile epoch. |
| `AddUnknownDeviceRequest` | Rewrite | Allows (`add = true`) or dismisses (`add = false`) a pending Wi-Fi device by MAC or host. |
| `ForgetDeviceRequest` | Rewrite | Submits `Command::ForgetWifiDevice` for the given MAC or host. |
| `ServerInfosRequest` | Rewrite, Legacy | Replies `ServerInfosResponse` with the local IP address when available. |
| `ResetsSettingsRequest` | Rewrite | Replies `ResetsSettingsResponse` with current reset settings and configured `mounting_method`. |
| `TrackingChecklistRequest` | Rewrite, Legacy | Replies `TrackingChecklistResponse` with active checklist steps and validity. |
| `StatusSystemRequest` | Legacy | Replies `StatusSystemResponse`. |
| `BoneRoutingSettingsRequest` | Rewrite | Replies `BoneRoutingSettingsResponse` and subscribes the session to live routing broadcasts whenever routing or output states change. |
| `DriverSettingsRequest` (`114`) | Rewrite | Replies `DriverSettingsResponse` (`115`) and subscribes the session to live driver settings broadcasts. For un-negotiated driver peers, `controller_tracking_fallback` is projected as `false` for safety. |
| `ChangeDriverSettingsRequest` (`116`) | Rewrite | Atomically updates `driverConfig` settings with physical slot-presence decoding (legacy 2-field clients preserve fallback config; toggle-only clients preserve ranges; full snapshots validate `0.05..=2.0 m` deadzone, `0.10..=4.0 m` range, and `>= 0.05 m` gap) and broadcasts updated `DriverSettingsResponse` (`115`). |
| `StartTelemetryRequest` / `StopTelemetryRequest` | Rewrite | Toggles session telemetry and emits `TelemetryUpdateResponse` with live tracker counts. |
| `AutoBoneProcessRequest` (`RECORD` / `PROCESS`) | Rewrite | Starts AutoBone recording or advances recording to optimization, subscribing the session to live `AutoBoneProcessStatusResponse` progress and final `AutoBoneEpochResponse` proportion estimates (`SAVE` and `NONE` complete immediately with `success = false`). |
| `AutoBoneStopRecordingRequest` | Rewrite | Finishes an active AutoBone recording early and starts optimization. |
| `AutoBoneCancelRecordingRequest` | Rewrite | Cancels the active AutoBone job and replies `AutoBoneProcessStatusResponse` (`completed = true`, `success = false`). |
| `AutoBoneApplyRequest` | Rewrite | Atomically applies the ready AutoBone proportion estimates to the active user profile epoch. |

Decoded-but-unsupported legacy or GUI-only requests (`SettingsRequest`, `ChangeSettingsRequest`, `StartWifiProvisioningRequest`, `StopWifiProvisioningRequest`) are ignored without closing the session.

## Data feeds and field masks

`PollDataFeed` and `StartDataFeed` decode `DataFeedConfig` (`minimum_time_since_last`, `data_mask: DeviceDataMask`, `bone_mask: BoneMask`) and honor field masks per feed:

- **Device metadata (`DeviceDataMask.device_data`).** Controls device-level `custom_name` and `hardware_status` (battery percentage and voltage).
- **Tracker measurements (`DeviceDataMask.tracker_data: TrackerDataMask`).** Independently gates `info`, `status`, `rotation` (sensor quaternion), `position`, `temp`, `linear_acceleration`, `rotation_reference_adjusted`, and `tps`.
- **Skeleton output (`DataFeedConfig.bone_mask: BoneMask`).** When absent, bones are omitted. When present, each bone encodes the requested `BoneMask` fields (`body_part`, `bone_length`, `rotation`, `orientation`, `head_position`, `tail_position`, `linear_velocity`, `angular_velocity`).

## Bone routing output states

`BoneRoutingSettingsResponse` includes all bones (including rows with empty output lists) and distinguishes three output lifecycle states:

- `Inactive`: Output is disabled in settings.
- `Enabled`: Output is enabled in settings, with no active connection or target (for example, driver disconnected, VRChat OSC without an active target, or VMC output with an error or no target).
- `Active`: Output is enabled and actively connected and routing.

## Driver protocol and hardware-ID ownership

A shared `DriverRegistry` spans all `AF_UNIX` and WebSocket driver sessions in a `RunningServer`:

- Duplicate active `driver_name` handshakes are rejected with `HandshakeStatus::RejectedDuplicate`.
- Each registered `hardware_identifier` is owned exclusively by the claiming driver session. Another driver session attempting to claim the same `hardware_identifier` receives `AddTrackerStatus::Error`.
- Closing or dropping a driver session releases its driver name and all owned hardware IDs.

### Negotiated driver extensions (desktop IPC)

Over desktop `AF_UNIX` (`DangoFBTRpc` and `SlimeVRRpc`), the bundled `dangofbt` OpenVR driver and `dangofbt-host` negotiate extension flags via trailing slots on `HandshakeRequest` (`2`) and `HandshakeResponse` (`3`) under `DANGOFBT_EXTENSION_NAMESPACE` (`0x4447_4642`, `"DGFB"`). The handshake also accepts legacy `SLIMEVR_RUST_EXTENSION_NAMESPACE` (`0x534C_5253`, `"SLRS"`) for shared capabilities. Constants are defined in `crates/dangofbt-protocol/src/solarxr.rs`.

| Flag | Bit | Messages and fields | Purpose and prerequisites |
| --- | --- | --- | --- |
| `DRIVER_EXT_FALLBACK_V1` | `1 << 0` | `SkeletonUpdate` (`9`) trailing `SkeletonSyncMeta`; `FallbackEligibilityUpdate` (`240`, server to driver); `FallbackStatusUpdate` (`241`, driver to server) | Enables 3-IMU controller tracking fallback lifecycle, authoritative per-hand eligibility, and runtime status reporting. |
| *(retired)* | `1 << 1` | None | Retired `pose_time_v1` bit whose timestamp collided with inline `linear_acceleration` in slot 5. |
| `DRIVER_EXT_TRACKER_MODELS_V1` | `1 << 2` | `TrackerModels` (`242`, server to driver) | Sends `wifi: u64` and `hid: u64` body-part bitmasks so the driver selects Wi-Fi, HID, or generic tracker models. |
| `DRIVER_EXT_FALLBACK_SHORT_OCCLUSION` | `1 << 3` | Reduced-chain fields inside `FallbackEligibilityUpdate` (`240`) | Enables anchored 2-IMU short-occlusion controller fallback. Requires `DRIVER_EXT_FALLBACK_V1`. |
| `DRIVER_EXT_SKELETAL_HANDS_V1` | `1 << 4` | `SkeletalHands` (`243`, server to driver) | Reports live hand coverage (`sides: u8`, per-hand `u16` coverage masks) for skeletal hand injection. |
| `DRIVER_EXT_POSE_TIME_V2` | `1 << 5` | `UpdateTrackerPosition` (`8`) slots 6 and 7 | Sends same-host `retrieved_at_ns` and `reference_generation` as aligned `u64` fields. |
| `DRIVER_EXT_NATIVE_HANDS_V1` | `1 << 6` | `NativeHandConfig` (`244`, server to driver); `NativeHandStatus` (`245`, driver to server) | Coordinates native controller skeleton integration per hand. Requires `DRIVER_EXT_SKELETAL_HANDS_V1`. |
| `DRIVER_EXT_HAND_ROTATION_V1` | `1 << 7` | `AddTrackerRequest` (`4`, driver to server) slot 4 | Optional inline `device_from_hand` quaternion (`x, y, z, w`) for physical hand controllers. The host computes `world_from_hand = world_from_device * device_from_hand` without changing raw poses. The driver uses `openxr_handmodel * Rx(+90°)` from the controller model, or `openxr_grip` directly if the palm pose is absent. If the peers did not negotiate this flag or the model provides neither pose, the driver sends only slots 0–3. |

#### Tracker acceleration and pose timing

`UpdateTrackerPosition` (`8`) accepts the standard inline `linear_acceleration` (`Vec3f`, slot 5) without a handshake extension. A finite vector in m/s² takes precedence over the estimate from `linear_velocity`. The bundled OpenVR driver supplies velocity, so the host estimates acceleration for it.

Desktop peers negotiate `DRIVER_EXT_POSE_TIME_V2` (`1 << 5`) to send `retrieved_at_ns` and `reference_generation` as a pair of aligned `u64` fields in slots 6 and 7. A partial pair is invalid. Without negotiation or when both fields are absent, the host uses receive time.

#### Controller fallback

When `DRIVER_EXT_FALLBACK_V1` (`1 << 0`) is negotiated:

- `SkeletonUpdate` (`9`) carries trailing 8-byte-aligned `SkeletonSyncMeta` (`pose_sequence`, `calibration_generation`, `solved_at_ns`, `fallback_revision`) and substitutes un-leaded solved poses for eligible hand bones.
- `FallbackEligibilityUpdate` (`240`, server to driver) carries authoritative per-hand eligibility, `source_epoch`, circular-dependency filtering, bounded `Full`-reset calibration tickets, effective fallback settings, and (when `DRIVER_EXT_FALLBACK_SHORT_OCCLUSION` is also negotiated) reduced-chain short-occlusion state.
- `FallbackStatusUpdate` (`241`, driver to server) reports hook lifecycle status, per-hand runtime state and reason, bound controller serial, virtual-hand suppression state, and divergence at 2 Hz or on state transition.

#### Controller finger tracking

`DRIVER_EXT_SKELETAL_HANDS_V1` (`1 << 4`) enables `SkeletalHands` (`243`), which reports live hand coverage. Peers that also negotiate `DRIVER_EXT_NATIVE_HANDS_V1` (`1 << 6`) exchange two `u8` side-mask messages (bit 0 left, bit 1 right):

- `NativeHandConfig` (`244`, server to driver) reports hands with assigned finger sensors and SteamVR output. The server sends the initial configuration and updates, including zero to withdraw both hands. Live samples are not required.
- `NativeHandStatus` (`245`, driver to server) reports changes in which configured hands have a connected controller without a registered skeleton. Zero clears the reconnect notice.

## Raw HID forwarding frames (desktop IPC)

While `dangofbt-host` owns a local or remote (`transport-hid-forward`) SlimeNRF HID receiver, local tools can read input reports and write output reports over the same `DangoFBTRpc` or `SlimeVRRpc` stream. A frame whose payload starts with `DFH1` (`44 46 48 31`) is a HID forwarding message; every other payload is SolarXR. The host does not interpret report bytes. The wire layout lives in `dangofbt_protocol::ipc_hid` (`crates/dangofbt-protocol/src/ipc_hid.rs`). All integers are little-endian, and strings encode as a `u8` byte length followed by UTF-8 bytes.

| Kind | Opcode | Hex | Payload and behavior |
| --- | --- | --- | --- |
| Request (client to server) | `LIST` | `0x01` | Requests all open receivers. |
| Request (client to server) | `SUBSCRIBE` | `0x02` | Echo `tag u32`, receiver USB `serial`, and `1` to `16` byte tests (`offset u8, mask u8, value u8`) over the 64-byte input report without Report ID. |
| Request (client to server) | `UNSUBSCRIBE` | `0x03` | Subscription `id u32`. |
| Request (client to server) | `SEND` | `0x04` | Echo `tag u32`, USB `serial`, and `1` to `64` pure output bytes without Report ID. A 65-byte legacy frame with leading Report ID `0x00` is also accepted and stripped to 64 bytes. |
| Answer (server to client) | `DEVICES` | `0x81` | Open receivers with USB `serial`, announced `dongle` ID, USB `vendor_id`/`product_id`, and `protocol` generation (`0` until the first report arrives, allowing unpaired receivers to be discovered). |
| Answer (server to client) | `SUBSCRIBED` | `0x82` | Echoed `tag u32` and connection-scoped subscription `id u32`. |
| Answer (server to client) | `UNSUBSCRIBED` | `0x83` | Closed subscription `id u32`. |
| Answer (server to client) | `SENT` | `0x84` | Echoed `tag u32`, status (`WRITTEN=1`, `FAILED=2`, `NOT_WRITTEN=3`), and `detail u32` (byte count or OS error code). Input-only receivers return `FAILED` with detail `0` without issuing a USB write. |
| Event (server to client) | `REPORTS` | `0x85` | Subscription `id u32`, `flags u8` (`REPORTS_CLOSED=1`), `lost u32` count since the previous frame, and up to 64 input reports (each up to 64 bytes without Report ID). |
| Answer (server to client) | `REJECTED` | `0x8F` | Echoed `tag u32`, rejected request opcode, and static error code (`MALFORMED=1` through `TOO_MANY_SENDS=7`). |

Operational rules and limits:

- **Receiver reopen.** Silent unpaired receivers reopen after about 3 s without input, ending active subscriptions with `REPORTS_CLOSED` and any remaining dropped-report count. Pairing tools should handle `REPORTS_CLOSED` and re-discover and re-subscribe after reopen.
- **Host coordination.** The host owns the receiver's sole legacy tracking-event subscription (`0xFE` command with `0xE0` op after the sequence byte). `SEND` rejects frames attempting to overwrite it with `INVALID_REPORT`. Forwarded writes pause during internal firmware queries or an OTA quiet period, except writes from the IPC connection that started the active OTA session.
- **Timing.** The receiver thread copies matching input reports into a preallocated 256-report ring per subscription with no heap allocation, then wakes the IPC loop on delivered reports, `SENT` outcomes, or receiver closure (delivering in a few milliseconds rather than waiting for the 50 ms idle poll). Output reports queue in a 64-entry buffer and flush when the receiver read returns (within 100 ms on a silent device, at most one per poll), prepending Report ID `0` where HIDAPI requires it.
- **Capacity and backpressure.** The server allows 256 subscriptions total, with 32 subscriptions and 32 in-flight sends per connection. Subscription IDs are local to one connection. A slow client pauses receiving new `REPORTS` frames and counts dropped reports in the next or closing `REPORTS` frame rather than stalling SolarXR traffic or the receiver thread. Half-closing the write side after `SEND` keeps the stream open for up to 5 s to flush pending `SENT` answers; dropping or write-failing a client cancels queued unwritten sends. Every client still receives the driver handshake announcement, which forwarding-only clients ignore.
