use std::borrow::Cow;

use slimevr_domain::{
    ActiveStatus, Command, HardwareTrackerId, ResetKind, TrackerIdentity, TrackerStatus,
};
use slimevr_protocol::solarxr::{
    self, FeedRequest, Request, Requests, ResetStatus, ResetType, Response, RpcResponse,
    TrackerData, WireVersion,
};

use crate::EngineHandle;

/// Remembers the schema for subsequent feed-only bundles, whose headers are identical.
#[derive(Default)]
pub(crate) struct Session {
    version: WireVersion,
}

impl Session {
    pub(crate) fn handle_bundle(&mut self, payload: &[u8], engine: &EngineHandle) -> Vec<u8> {
        match solarxr::wire_version(payload) {
            Ok(Some(version)) => {
                self.version = version;
                handle_bundle(payload, engine)
            }
            Ok(None) if self.version == WireVersion::Legacy => {
                let Ok(requests) = solarxr::decode_requests(payload) else {
                    return Vec::new();
                };
                dispatch(requests, engine, self.version)
            }
            Ok(None) => handle_bundle(payload, engine),
            Err(_) => Vec::new(),
        }
    }
}

/// Handles a standalone bundle, using the rewrite schema if it has no RPC header.
pub(crate) fn handle_bundle(payload: &[u8], engine: &EngineHandle) -> Vec<u8> {
    let Ok(requests) = solarxr::decode_requests(payload) else {
        return Vec::new();
    };
    let version = requests.version.unwrap_or_default();
    dispatch(requests, engine, version)
}

fn dispatch(requests: Requests<'_>, engine: &EngineHandle, version: WireVersion) -> Vec<u8> {
    let mut replies = Vec::with_capacity(requests.rpc.len());
    for request in requests.rpc {
        let message = match request.message {
            Request::Heartbeat => Response::Heartbeat,
            Request::Reset {
                kind, body_parts, ..
            } => {
                let command = match kind {
                    ResetType::Yaw => ResetKind::Yaw,
                    ResetType::Full => ResetKind::Full,
                    ResetType::Mounting => {
                        let parts = if body_parts.is_empty() {
                            None
                        } else {
                            let Some(parts) = body_parts
                                .iter()
                                .map(|&body_part| version.bone(body_part))
                                .collect()
                            else {
                                continue;
                            };
                            Some(parts)
                        };
                        ResetKind::MountingPose { parts }
                    }
                };
                let result = engine
                    .submit_command(Command::Reset(command))
                    .and_then(|ticket| ticket.wait_blocking());
                let status = if result.is_ok() {
                    ResetStatus::Finished
                } else if version == WireVersion::Rewrite {
                    ResetStatus::Failed
                } else {
                    continue;
                };
                Response::Reset {
                    kind,
                    status,
                    body_parts,
                }
            }
            Request::SetPauseTracking(paused) => {
                let _ = engine.submit_command(Command::SetPauseTracking(paused));
                continue;
            }
            Request::ClearMountingReset => {
                let _ = engine.submit_command(Command::Reset(ResetKind::ClearMounting));
                continue;
            }
            Request::StatusSystem => Response::StatusSystem,
            _ => continue,
        };
        replies.push(RpcResponse {
            reply_to: request.tx_id,
            message,
        });
    }
    let mut feeds = Vec::new();
    for request in requests.feeds {
        match request {
            FeedRequest::PollDataFeed => feeds.push(0),
            FeedRequest::StartDataFeed { count } => feeds.extend((0..count).map(|i| i as u8)),
            FeedRequest::CloseDataFeed => {}
        }
    }
    if feeds.is_empty() {
        return if replies.is_empty() {
            Vec::new()
        } else {
            solarxr::encode_responses(version, &replies, &[], [], None)
        };
    }

    let overview = engine.latest_overview();
    engine.with_latest_pose(|pose| {
        let trackers = overview.trackers.iter().filter_map(|tracker| {
            let id = u16::try_from(tracker.key.slot).ok()?;
            let bone = pose
                .zip(tracker.assigned_bone)
                .filter(|_| tracker.status.is_present())
                .map(|(pose, bone)| &pose.bones[bone.index()]);
            Some(TrackerData {
                id,
                status: match tracker.status {
                    TrackerStatus::Active(ActiveStatus::Ok) => 2,
                    TrackerStatus::Active(ActiveStatus::Sleeping)
                        if version == WireVersion::Rewrite =>
                    {
                        7
                    }
                    TrackerStatus::Active(ActiveStatus::Sleeping | ActiveStatus::TimedOut) => 6,
                    TrackerStatus::Occluded => 5,
                    TrackerStatus::Disconnected => 1,
                    TrackerStatus::Busy => 3,
                    TrackerStatus::Error => 4,
                },
                is_imu: matches!(
                    tracker.identity,
                    TrackerIdentity::Persistent(
                        HardwareTrackerId::Udp { .. }
                            | HardwareTrackerId::HidRadio { .. }
                            | HardwareTrackerId::HidRadioV3 { .. }
                    )
                ),
                name: match &tracker.identity {
                    TrackerIdentity::Persistent(id) => Cow::Owned(id.to_string()),
                    TrackerIdentity::Ephemeral { name, .. } => Cow::Borrowed(name.as_ref()),
                },
                assigned_bone: tracker.assigned_bone,
                tps: tracker.tps,
                temperature: tracker.temp_c,
                position: bone.map(|bone| bone.head.0),
                adjusted_rotation: bone.map(|bone| bone.output_orientation.xyzw()),
            })
        });
        solarxr::encode_responses(version, &replies, &feeds, trackers, pose)
    })
}
