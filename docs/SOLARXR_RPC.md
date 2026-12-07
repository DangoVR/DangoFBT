# SolarXR Client RPC, Data Feed & Driver Contract

This document defines the supported SolarXR FlatBuffers protocol contract implemented by `slimevr-host` and `slimevr-protocol`.

## Transports & Parity

Both desktop IPC (`AF_UNIX` `SlimeVRRpc`, little-endian `u32` total-length framing) and SolarXR WebSocket (`:21110`, RFC 6455 binary frames) share the same session and driver engines:

- **RPC requests/responses**: Supported on both `AF_UNIX` and WebSocket.
- **Data feeds (`PollDataFeed`, `StartDataFeed`, `CloseDataFeed`)**: Periodic feeds and field masks are supported on both `AF_UNIX` and WebSocket.
- **Driver sessions (`driver_protocol`)**: Driver handshakes, tracker registration/updates, `SkeletonUpdate`, `BoneBatteryUpdate`, and `BoneRoutingSettingsResponse` are supported on both `AF_UNIX` and WebSocket.

### Desktop IPC Socket Path Resolution

1. `SLIMEVR_SOCKET_DIR` environment variable (if set and non-empty).
2. **Windows**: `%TEMP%` (falling back to `std::env::temp_dir()`).
3. **Linux**:
   - Under Steam Pressure Vessel (`PRESSURE_VESSEL_RUNTIME` set): `$XDG_DATA_HOME/dev.slimevr.SlimeVR` or `$HOME/.local/share/dev.slimevr.SlimeVR`.
   - Otherwise `$XDG_RUNTIME_DIR` if set and non-empty.
   - Fallback when neither is set: `std::env::temp_dir()` (`/tmp`).
4. **Other Unix**: `$XDG_RUNTIME_DIR`, falling back to `config_dir`.

## Wire Versions

- **Rewrite** (`WireVersion::Rewrite`, `solarxr-protocol` `77cabf5`): Primary schema for desktop IPC, driver sessions, bone routing, reset cancellation, and telemetry.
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
| `AssignTrackerRequest` / `UpdateTrackerRequest` | Rewrite, Legacy | Updates bone assignment, optional manual mounting quaternion, and optional custom tracker name. |
| `ResetTrackerAssignments` | Rewrite | Clears bone assignments for all assigned trackers in the active profile epoch. |
| `AddUnknownDeviceRequest` | Rewrite | Allows (`add = true`) or dismisses (`add = false`) a pending Wi-Fi device by MAC/host. |
| `ForgetDeviceRequest` | Rewrite | Submits `Command::ForgetWifiDevice` for the given MAC/host. |
| `ServerInfosRequest` | Rewrite, Legacy | Replies `ServerInfosResponse` with local IP address when available. |
| `ResetsSettingsRequest` | Rewrite | Replies `ResetsSettingsResponse` with current reset settings and configured `mounting_method`. |
| `TrackingChecklistRequest` | Rewrite, Legacy | Replies `TrackingChecklistResponse` with active checklist steps and validity. |
| `StatusSystemRequest` | Legacy | Replies `StatusSystemResponse`. |
| `BoneRoutingSettingsRequest` | Rewrite | Replies `BoneRoutingSettingsResponse` and subscribes the session to live routing broadcasts whenever routing or output states change. |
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
