/// Availability of the reserved AutoBone recording and optimization workflow.
/// The server rewrite exposes no runnable optimizer or recording session.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AutoBoneAvailability {
    #[default]
    Unavailable,
}
