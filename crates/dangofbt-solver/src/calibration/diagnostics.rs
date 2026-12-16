use super::{
    Bone, BoneSpace, MonoTime, Movement, Rotation, StepIssue, StepMotion, StepMounting, StepPose,
    WorldSpace, functional,
};

/// A fit over a recorded action window, independent of live assignment and commit checks.
#[derive(Debug, Clone, Copy)]
pub struct StepAxisReport {
    pub issue: StepIssue,
    pub reason: &'static str,
    pub correction_deg: Option<f32>,
    pub purity: Option<f32>,
    pub twist_deg: Option<f32>,
    pub closure_deg: Option<f32>,
    pub rest_rms_deg: Option<f32>,
}

impl StepAxisReport {
    pub(super) fn new(issue: StepIssue, reason: &'static str) -> Self {
        Self {
            issue,
            reason,
            correction_deg: None,
            purity: None,
            twist_deg: None,
            closure_deg: None,
            rest_rms_deg: None,
        }
    }
}

/// One tracker's poses between two recorded prompts. The free replay can choose different prompts.
#[derive(Debug, Default)]
pub struct StepMotionWindow(Movement);

impl StepMotionWindow {
    pub fn observe(&mut self, at: MonoTime, rotation: Rotation<BoneSpace, WorldSpace>) {
        self.0.observe_pose(StepPose { at, rotation });
    }

    pub fn gap(&mut self) {
        self.0.gap = true;
    }

    pub fn begin_action(&mut self, at: MonoTime) {
        self.0.begin_action(at);
    }

    /// Returns `None` for a bone the recorded action cannot calibrate.
    #[must_use]
    pub fn analyze(
        &self,
        session: &StepMounting,
        bone: Bone,
        motion: StepMotion,
        at: MonoTime,
    ) -> Option<StepAxisReport> {
        if !functional::supports(bone, motion) || motion == StepMotion::Step {
            return None;
        }
        let Some(reference) = session.reference_yaw else {
            return Some(StepAxisReport::new(StepIssue::Missing, "no_head_reference"));
        };
        let movement = &self.0;
        if movement.gap || !movement.pose_available(at) {
            return Some(StepAxisReport::new(
                StepIssue::Gap,
                if movement.gap {
                    "tracker_gap"
                } else {
                    "stale_pose"
                },
            ));
        }
        let mut report = functional::diagnose_axis(&movement.poses, bone, motion, reference);
        if matches!(report.issue, StepIssue::Ready | StepIssue::ReadyEstimate)
            && (!movement.pose_settled(at) || !movement.returned(bone, motion, at))
        {
            report.issue = StepIssue::Moving;
            report.reason = "unsettled_return";
        }
        Some(report)
    }
}
