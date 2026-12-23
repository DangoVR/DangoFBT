//! Native Shell 3D viewport module for DangoFBT.
//!
//! Exports `SoftwareViewport` for projected software fallback rendering and registers
//! the `"dangofbt.viewport3d"` native GPU surface (`nsh-gpu` on non-Windows, Direct3D 11 /
//! Direct2D on Windows). Pose frames are staged in Rust via `dangofbt-native-core`;
//! joint transforms never cross QuickJS.

mod gpu_viewport;
mod viewport_scene;
#[cfg(windows)]
mod windows_viewport;

#[cfg(not(windows))]
use nsh_gpu::GpuRegistry;

/// Native Shell import specifier for the 3D viewport module.
pub const MODULE_SPECIFIER: &str = "dangofbt-viewport-nshm";
/// Platform component name for the native 3D viewport.
pub const VIEWPORT_COMPONENT: &str = "dangofbt.viewport3d";

/// Registers the `dangofbt-viewport-nshm` exports and GPU viewport renderer.
#[nsh_core::element::native_module("dangofbt-viewport-nshm")]
fn native(registry: &mut nsh_core::element::Registry) {
    registry.register::<gpu_viewport::SoftwareViewport>();
    #[cfg(not(windows))]
    registry.gpu_renderer(VIEWPORT_COMPONENT, gpu_viewport::Viewport::default);
}

/// Registers the Windows Direct3D 11 / Direct2D native viewport component.
#[cfg(windows)]
pub fn register_windows_components(components: &nsh_platform_windows::Components) {
    components.register(
        VIEWPORT_COMPONENT,
        std::rc::Rc::new(windows_viewport::create),
    );
}

#[cfg(windows)]
#[nsh_core::element::native_components(windows)]
fn windows_components(components: &nsh_platform_windows::Components) {
    register_windows_components(components);
}
