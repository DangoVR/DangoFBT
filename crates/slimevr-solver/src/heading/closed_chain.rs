use slimevr_domain::{Bone, Point, SkeletonProportions, Vector, WorldSpace};

use super::Orientation;
use super::filter::{HeadingFilter, MAX_SLOTS, SPARSE_MAX_STEP_RAD};

const MIN_HEAD_DISPLACEMENT_M: f64 = 0.12;
const PEAK_EMIT_DISPLACEMENT_M: f64 = 0.20;
const MAX_HEAD_OMEGA_RAD_S: f64 = 1.5;
const MIN_H_NORM_M_PER_RAD: f64 = 0.05;
const HUBER_C: f64 = 2.0;
const TORSO_LYING_MAX_UP_Y: f32 = 0.50;

const CHAIN_MAX: usize = 9;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EndpointKind {
    LeftFoot,
    RightFoot,
    Pelvis,
}

impl EndpointKind {
    // Visit Pelvis first so pelvis_updated accurately gates foot endpoints on the same tick.
    const ALL: [Self; 3] = [Self::Pelvis, Self::LeftFoot, Self::RightFoot];

    const fn index(self) -> usize {
        self as usize
    }
}

#[derive(Debug, Clone, Copy)]
struct EndpointAnchor {
    head_pos: [f64; 3],
    bone_vecs_base: [[f64; 3]; CHAIN_MAX],
    owner_slots: [Option<usize>; CHAIN_MAX],
    len: usize,
    endpoint_bone: Bone,
    max_dp_norm: f64,
}

/// Factor E: Stationary-endpoint closed-chain anchoring against 6DoF optical HMD position.
#[derive(Debug, Clone, Default)]
pub(super) struct ClosedChainManager {
    anchors: [Option<EndpointAnchor>; 3],
    prev_head_rot: Option<[f64; 4]>,
}

impl ClosedChainManager {
    pub(super) fn reset_all(&mut self) {
        self.anchors = [None; 3];
        self.prev_head_rot = None;
    }

    pub(super) fn reset_bone(&mut self, bone: Bone) {
        if bone == Bone::Head {
            self.reset_all();
            return;
        }
        // Clear any anchor whose chain contains or could be affected by `bone`.
        for anchor in &mut self.anchors {
            if let Some(a) = anchor
                && (a.endpoint_bone == bone || is_torso_bone(bone))
            {
                *anchor = None;
            }
        }
        if matches!(
            bone,
            Bone::LeftUpperLeg | Bone::LeftLowerLeg | Bone::LeftFoot
        ) {
            self.anchors[EndpointKind::LeftFoot.index()] = None;
        }
        if matches!(
            bone,
            Bone::RightUpperLeg | Bone::RightLowerLeg | Bone::RightFoot
        ) {
            self.anchors[EndpointKind::RightFoot.index()] = None;
        }
    }

    #[allow(
        clippy::too_many_arguments,
        reason = "closed-chain update reads read-only solver snapshots without intermediate heap state"
    )]
    pub(super) fn step(
        &mut self,
        dt_s: f64,
        head_pos: Option<Point<WorldSpace>>,
        head_rot: Option<Orientation>,
        proportions: SkeletonProportions,
        base_rots: &[Option<Orientation>; slimevr_domain::BONE_COUNT],
        bone_slots: &[Option<usize>; slimevr_domain::BONE_COUNT],
        obs_fresh: &[bool; slimevr_domain::BONE_COUNT],
        resting_bones: &[bool; slimevr_domain::BONE_COUNT],
        filter: &mut HeadingFilter,
    ) {
        let (Some(head_pos), Some(head_rot)) = (head_pos, head_rot) else {
            self.reset_all();
            return;
        };
        if !obs_fresh[Bone::Head.index()] || is_torso_lying(base_rots, obs_fresh) {
            self.reset_all();
            return;
        }

        let head_q = head_rot.xyzw().map(f64::from);
        let head_omega = self
            .prev_head_rot
            .map_or(0.0, |prev| quat_angle(prev, head_q) / dt_s.max(1e-3));
        self.prev_head_rot = Some(head_q);
        let head_xyz = head_pos.0.map(f64::from);

        let pelvis_resting = obs_fresh[Bone::Hip.index()] && resting_bones[Bone::Hip.index()];
        let left_ep = resolve_leg_endpoint(
            Bone::LeftFoot,
            Bone::LeftLowerLeg,
            base_rots,
            obs_fresh,
            resting_bones,
        );
        let right_ep = resolve_leg_endpoint(
            Bone::RightFoot,
            Bone::RightLowerLeg,
            base_rots,
            obs_fresh,
            resting_bones,
        );

        // When pelvis endpoint actually emits a torso-to-HMD update on this tick, suppress
        // leg endpoints to avoid double-counting torso segments.
        let active_foot_count = usize::from(left_ep.is_some()) + usize::from(right_ep.is_some());
        let mut pelvis_updated = false;

        for kind in EndpointKind::ALL {
            let endpoint_bone = match kind {
                EndpointKind::Pelvis => pelvis_resting
                    .then_some(Bone::Hip)
                    .filter(|b| base_rots[b.index()].is_some()),
                EndpointKind::LeftFoot
                    if !pelvis_updated
                        && !(pelvis_resting && resting_bones[Bone::LeftUpperLeg.index()]) =>
                {
                    left_ep
                }
                EndpointKind::RightFoot
                    if !pelvis_updated
                        && !(pelvis_resting && resting_bones[Bone::RightUpperLeg.index()]) =>
                {
                    right_ep
                }
                _ => None,
            };

            let Some(ep_bone) = endpoint_bone else {
                self.anchors[kind.index()] = None;
                continue;
            };

            let Some(current) = build_snapshot(
                kind,
                ep_bone,
                head_xyz,
                head_rot,
                proportions,
                base_rots,
                bone_slots,
                obs_fresh,
            ) else {
                self.anchors[kind.index()] = None;
                continue;
            };

            // Reset anchor when head is whipping rapidly (untracked neck whip guard).
            if head_omega >= MAX_HEAD_OMEGA_RAD_S {
                self.anchors[kind.index()] = Some(current);
                continue;
            }

            let Some(ref mut anchor) = self.anchors[kind.index()] else {
                self.anchors[kind.index()] = Some(current);
                continue;
            };

            // If endpoint bone or chain ownership changed, rebase anchor cleanly.
            if anchor.endpoint_bone != current.endpoint_bone
                || anchor.len != current.len
                || anchor.owner_slots[..current.len] != current.owner_slots[..current.len]
            {
                self.anchors[kind.index()] = Some(current);
                continue;
            }

            let dp_x = current.head_pos[0] - anchor.head_pos[0];
            let dp_z = current.head_pos[2] - anchor.head_pos[2];
            let dp_norm = dp_x.hypot(dp_z);
            anchor.max_dp_norm = anchor.max_dp_norm.max(dp_norm);
            let at_turnaround = anchor.max_dp_norm >= MIN_HEAD_DISPLACEMENT_M
                && dp_norm + 0.004 < anchor.max_dp_norm;
            if dp_norm < PEAK_EMIT_DISPLACEMENT_M && !at_turnaround {
                continue;
            }
            if dp_norm < MIN_HEAD_DISPLACEMENT_M {
                continue;
            }

            let (rx, rz, hx, hz) = eval_chain_xz(dp_x, dp_z, anchor, &current, filter);

            let h_frob_sq: f64 = hx.iter().zip(hz.iter()).map(|(a, b)| a * a + b * b).sum();
            if h_frob_sq.sqrt() < MIN_H_NORM_M_PER_RAD {
                continue;
            }

            // Length & direction consistency gate: a pure yaw rotation preserves horizontal
            // chain displacement length (`||dv_chain|| ≈ ||dp_hmd||`). Reject proportion mismatch,
            // untracked spine slouch, or chair-support artifacts instead of converting them into yaw.
            let dv_sum_x = rx - dp_x;
            let dv_sum_z = rz - dp_z;
            let dv_norm = dv_sum_x.hypot(dv_sum_z);
            let length_ok = dv_norm >= 0.75 * dp_norm && dv_norm <= 1.33 * dp_norm;
            let cos_align = if dv_norm > 1e-6 && dp_norm > 1e-6 {
                -(dp_x * dv_sum_x + dp_z * dv_sum_z) / (dp_norm * dv_norm)
            } else {
                0.0
            };
            if !length_ok || cos_align < 0.50 {
                self.anchors[kind.index()] = Some(current);
                continue;
            }

            let sigma_pos = 0.05 + 0.14 * dp_norm;
            let foot_scale = if kind == EndpointKind::Pelvis || active_foot_count <= 1 {
                1.0
            } else {
                active_foot_count as f64
            };
            let meas_var = sigma_pos * sigma_pos * foot_scale;

            let ux = filter.update_scalar(&hx, rx, meas_var, HUBER_C, SPARSE_MAX_STEP_RAD);
            // Re-linearize Z residual & Jacobian after the X scalar update so sequential 2D
            // updates stay consistent across correlated slots.
            let (_, rz_post, _, hz_post) = if ux {
                eval_chain_xz(dp_x, dp_z, anchor, &current, filter)
            } else {
                (rx, rz, hx, hz)
            };
            let uz =
                filter.update_scalar(&hz_post, rz_post, meas_var, HUBER_C, SPARSE_MAX_STEP_RAD);
            if kind == EndpointKind::Pelvis && (ux || uz) {
                pelvis_updated = true;
            }

            // Reset baseline immediately after emission so displacement is counted strictly once.
            self.anchors[kind.index()] = Some(current);
        }
    }
}

fn eval_chain_xz(
    dp_x: f64,
    dp_z: f64,
    anchor: &EndpointAnchor,
    current: &EndpointAnchor,
    filter: &HeadingFilter,
) -> (f64, f64, [f64; MAX_SLOTS], [f64; MAX_SLOTS]) {
    let mut rx = dp_x;
    let mut rz = dp_z;
    let mut hx = [0.0_f64; MAX_SLOTS];
    let mut hz = [0.0_f64; MAX_SLOTS];

    for i in 0..current.len {
        let dv = [
            current.bone_vecs_base[i][0] - anchor.bone_vecs_base[i][0],
            current.bone_vecs_base[i][1] - anchor.bone_vecs_base[i][1],
            current.bone_vecs_base[i][2] - anchor.bone_vecs_base[i][2],
        ];
        let slot = current.owner_slots[i];
        let delta = slot.map_or(0.0, |s| f64::from(filter.delta_rad(s)));
        let u = rotate_y(delta, dv);
        rx += u[0];
        rz += u[2];
        if let Some(s) = slot {
            // d(R_y(delta) * dv) / d(delta) = y_hat x u = [u_z, 0, -u_x]
            hx[s] += u[2];
            hz[s] -= u[0];
        }
    }
    (rx, rz, hx, hz)
}

fn is_torso_lying(
    base_rots: &[Option<Orientation>; slimevr_domain::BONE_COUNT],
    obs_fresh: &[bool; slimevr_domain::BONE_COUNT],
) -> bool {
    const TORSO: [Bone; 5] = [
        Bone::UpperChest,
        Bone::LowerChest,
        Bone::UpperWaist,
        Bone::LowerWaist,
        Bone::Hip,
    ];
    let mut saw_torso = false;
    for bone in TORSO {
        let idx = bone.index();
        if obs_fresh[idx]
            && let Some(rot) = base_rots[idx]
        {
            saw_torso = true;
            if rot.to_mat3()[1][1].abs() >= TORSO_LYING_MAX_UP_Y {
                return false;
            }
        }
    }
    saw_torso
}

fn resolve_leg_endpoint(
    foot: Bone,
    shin: Bone,
    base_rots: &[Option<Orientation>; slimevr_domain::BONE_COUNT],
    obs_fresh: &[bool; slimevr_domain::BONE_COUNT],
    resting_bones: &[bool; slimevr_domain::BONE_COUNT],
) -> Option<Bone> {
    if obs_fresh[foot.index()] && base_rots[foot.index()].is_some() && resting_bones[foot.index()] {
        Some(foot)
    } else if obs_fresh[shin.index()]
        && base_rots[shin.index()].is_some()
        && resting_bones[shin.index()]
    {
        Some(shin)
    } else {
        None
    }
}

fn is_torso_bone(bone: Bone) -> bool {
    matches!(
        bone,
        Bone::Neck
            | Bone::UpperChest
            | Bone::LowerChest
            | Bone::UpperWaist
            | Bone::LowerWaist
            | Bone::Hip
    )
}

#[allow(
    clippy::too_many_arguments,
    reason = "builds zero-allocation closed-chain snapshot from pre-built solver slices"
)]
fn build_snapshot(
    kind: EndpointKind,
    endpoint_bone: Bone,
    head_pos: [f64; 3],
    head_rot: Orientation,
    proportions: SkeletonProportions,
    base_rots: &[Option<Orientation>; slimevr_domain::BONE_COUNT],
    bone_slots: &[Option<usize>; slimevr_domain::BONE_COUNT],
    obs_fresh: &[bool; slimevr_domain::BONE_COUNT],
) -> Option<EndpointAnchor> {
    const TORSO: [Bone; 6] = [
        Bone::Neck,
        Bone::UpperChest,
        Bone::LowerChest,
        Bone::UpperWaist,
        Bone::LowerWaist,
        Bone::Hip,
    ];
    let mut chain = [Bone::Head; CHAIN_MAX];
    let mut len = 0_usize;
    for b in TORSO {
        chain[len] = b;
        len += 1;
    }
    match kind {
        EndpointKind::Pelvis => {}
        EndpointKind::LeftFoot => {
            chain[len] = Bone::LeftUpperLeg;
            len += 1;
            chain[len] = Bone::LeftLowerLeg;
            len += 1;
            if endpoint_bone == Bone::LeftFoot {
                chain[len] = Bone::LeftFoot;
                len += 1;
            }
        }
        EndpointKind::RightFoot => {
            chain[len] = Bone::RightUpperLeg;
            len += 1;
            chain[len] = Bone::RightLowerLeg;
            len += 1;
            if endpoint_bone == Bone::RightFoot {
                chain[len] = Bone::RightFoot;
                len += 1;
            }
        }
    }

    let mut bone_vecs_base = [[0.0_f64; 3]; CHAIN_MAX];
    let mut owner_slots = [None; CHAIN_MAX];

    for i in 0..len {
        let bone = chain[i];
        let (rot, slot) = resolve_chain_bone(bone, head_rot, base_rots, bone_slots, obs_fresh)?;
        let mut local_vec = proportions.tail_offset(bone);
        if bone == Bone::Hip && i + 1 < len {
            let next_leg = chain[i + 1];
            let ho = proportions.head_offset(next_leg);
            local_vec = local_vec + Vector::new(ho.0[0], ho.0[1], ho.0[2]);
        }
        let world_vec = rot.rotate_vector(local_vec);
        bone_vecs_base[i] = world_vec.0.map(f64::from);
        owner_slots[i] = slot;
    }

    Some(EndpointAnchor {
        head_pos,
        bone_vecs_base,
        owner_slots,
        len,
        endpoint_bone,
        max_dp_norm: 0.0,
    })
}

fn resolve_chain_bone(
    bone: Bone,
    head_rot: Orientation,
    base_rots: &[Option<Orientation>; slimevr_domain::BONE_COUNT],
    bone_slots: &[Option<usize>; slimevr_domain::BONE_COUNT],
    obs_fresh: &[bool; slimevr_domain::BONE_COUNT],
) -> Option<(Orientation, Option<usize>)> {
    if obs_fresh[bone.index()]
        && let Some(rot) = base_rots[bone.index()]
    {
        return Some((rot, bone_slots[bone.index()]));
    }
    match bone {
        Bone::Neck => Some((head_rot, None)),
        Bone::UpperChest | Bone::LowerChest | Bone::UpperWaist | Bone::LowerWaist | Bone::Hip => {
            const SPINE: [Bone; 5] = [
                Bone::UpperChest,
                Bone::LowerChest,
                Bone::UpperWaist,
                Bone::LowerWaist,
                Bone::Hip,
            ];
            let idx = SPINE.iter().position(|&b| b == bone)?;
            for dist in 1..SPINE.len() {
                if let Some(below) = idx.checked_add(dist).and_then(|j| SPINE.get(j))
                    && obs_fresh[below.index()]
                    && let Some(rot) = base_rots[below.index()]
                {
                    return Some((rot, bone_slots[below.index()]));
                }
                if let Some(above) = idx.checked_sub(dist).and_then(|j| SPINE.get(j))
                    && obs_fresh[above.index()]
                    && let Some(rot) = base_rots[above.index()]
                {
                    return Some((rot, bone_slots[above.index()]));
                }
            }
            Some((head_rot, None))
        }
        Bone::LeftFoot => obs_fresh[Bone::LeftLowerLeg.index()]
            .then_some(Bone::LeftLowerLeg.index())
            .and_then(|i| base_rots[i].map(|rot| (rot, bone_slots[i]))),
        Bone::RightFoot => obs_fresh[Bone::RightLowerLeg.index()]
            .then_some(Bone::RightLowerLeg.index())
            .and_then(|i| base_rots[i].map(|rot| (rot, bone_slots[i]))),
        _ => None,
    }
}

fn rotate_y(angle: f64, v: [f64; 3]) -> [f64; 3] {
    let (s, c) = angle.sin_cos();
    [v[0] * c + v[2] * s, v[1], -v[0] * s + v[2] * c]
}

fn quat_angle(a: [f64; 4], b: [f64; 4]) -> f64 {
    let dot = (a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3])
        .abs()
        .clamp(0.0, 1.0);
    2.0 * dot.acos()
}
