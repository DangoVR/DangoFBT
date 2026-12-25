use std::ffi::{CString, c_char, c_void};
use std::mem::{offset_of, size_of};

use openvr_overlay::{Overlay, TRACKING_UNIVERSE_STANDING};
#[cfg(windows)]
use windows::core::Interface;

use super::{GetInterface, Transform, artwork, interface};

#[cfg(windows)]
mod images;
#[cfg(all(test, target_os = "linux"))]
mod tests;

#[cfg(windows)]
const TEXTURE_DIRECTX: i32 = 0;
#[cfg(windows)]
const COLOR_SPACE_GAMMA: i32 = 1;

#[cfg(windows)]
#[repr(C)]
struct Texture {
    handle: *mut c_void,
    kind: i32,
    color_space: i32,
}

const INPUT_NONE: i32 = 0;
const OVERLAY_LIMIT_EXCEEDED: i32 = 13;
const MOUNT_SITES: usize = dangofbt_domain::Bone::RightHand.index() + 1;
// Each foot adds heel, sole and toe to the ankle-to-ball segment.
const PHYSICAL: usize = MOUNT_SITES + 2 + 2 * 3;
const GAME: usize = 5 + 4 * 3 + 2 * 4;
const GAME_WITH_BINDINGS: usize = GAME + dangofbt_domain::GAME_OFFSET_BONES.len();
// Preview replaces game and bindings. Tape replaces target and mark, keeping the probe.
pub(super) const MAX_LAYERS: usize = PHYSICAL + GAME_WITH_BINDINGS + MOUNT_SITES + 4;

// OpenVR v2.12.14, openvr_capi.h: VR_IVROverlay_FnTable (028).
type Slot = *const c_void;

#[repr(C)]
struct OverlayTable {
    _find: Slot,
    create: unsafe extern "system" fn(*const c_char, *const c_char, *mut u64) -> i32,
    _create_subview: Slot,
    destroy: unsafe extern "system" fn(u64) -> i32,
    _before_sort_order: [Slot; 16],
    set_sort_order: unsafe extern "system" fn(u64, u32) -> i32,
    _get_sort_order: Slot,
    set_width: unsafe extern "system" fn(u64, f32) -> i32,
    _before_absolute: [Slot; 10],
    set_absolute: unsafe extern "system" fn(u64, i32, *const Transform) -> i32,
    _before_show: [Slot; 9],
    show: unsafe extern "system" fn(u64) -> i32,
    hide: unsafe extern "system" fn(u64) -> i32,
    _before_input: [Slot; 5],
    set_input: unsafe extern "system" fn(u64, i32) -> i32,
    #[cfg(windows)]
    _before_texture: [Slot; 9],
    #[cfg(windows)]
    set_texture: unsafe extern "system" fn(u64, *const Texture) -> i32,
    #[cfg(target_os = "linux")]
    _before_clear: [Slot; 10],
    clear_texture: unsafe extern "system" fn(u64) -> i32,
    #[cfg(target_os = "linux")]
    set_raw: unsafe extern "system" fn(u64, *mut c_void, u32, u32, u32) -> i32,
}

const _: () = {
    assert!(offset_of!(OverlayTable, create) == size_of::<Slot>());
    assert!(offset_of!(OverlayTable, destroy) == 3 * size_of::<Slot>());
    assert!(offset_of!(OverlayTable, set_sort_order) == 20 * size_of::<Slot>());
    assert!(offset_of!(OverlayTable, set_width) == 22 * size_of::<Slot>());
    assert!(offset_of!(OverlayTable, set_absolute) == 33 * size_of::<Slot>());
    assert!(offset_of!(OverlayTable, show) == 43 * size_of::<Slot>());
    assert!(offset_of!(OverlayTable, hide) == 44 * size_of::<Slot>());
    assert!(offset_of!(OverlayTable, set_input) == 50 * size_of::<Slot>());
    #[cfg(windows)]
    assert!(offset_of!(OverlayTable, set_texture) == 60 * size_of::<Slot>());
    assert!(offset_of!(OverlayTable, clear_texture) == 61 * size_of::<Slot>());
    #[cfg(target_os = "linux")]
    assert!(offset_of!(OverlayTable, set_raw) == 62 * size_of::<Slot>());
};

fn check(operation: &str, error: i32) -> Result<(), String> {
    if error == 0 {
        Ok(())
    } else {
        Err(format!(
            "OpenVR {operation} failed (EVROverlayError {error})"
        ))
    }
}

/// Static straight-alpha RGBA8 image, shared by quads with the same artwork.
pub(super) struct WorldTexture {
    pub(super) width: u32,
    pub(super) height: u32,
    pub(super) rgba: Vec<u8>,
}

/// Either a cached static texture or a lightweight dynamic VR tape readout badge.
#[derive(Clone, Copy)]
pub(super) enum QuadImage {
    Static(&'static WorldTexture),
    TapeLabel { mm: i32 },
}

impl QuadImage {
    fn same(self, other: Self) -> bool {
        match (self, other) {
            (Self::Static(a), Self::Static(b)) => std::ptr::eq(a, b),
            (Self::TapeLabel { mm: a }, Self::TapeLabel { mm: b }) => a == b,
            _ => false,
        }
    }
}

// Equal sort orders are depth-sorted by SteamVR, which can obscure the dashed comparison.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Order {
    Physical,
    Game,
    Tracker,
    Binding,
    Tool,
}

#[derive(Clone, Copy)]
pub(super) struct WorldQuad {
    pub(super) transform: Transform,
    pub(super) width_m: f32,
    pub(super) image: QuadImage,
    pub(super) order: Order,
}

impl WorldQuad {
    pub(super) fn height_m(&self) -> f32 {
        let (width, height) = match self.image {
            QuadImage::Static(image) => (image.width, image.height),
            QuadImage::TapeLabel { .. } => (artwork::TAPE_LABEL_WIDTH, artwork::TAPE_LABEL_HEIGHT),
        };
        self.width_m * height as f32 / width as f32
    }
}

struct Layer {
    api: *const OverlayTable,
    handle: u64,
    current: Option<WorldQuad>,
    shown: bool,
}

impl Drop for Layer {
    fn drop(&mut self) {
        // SAFETY: The presentation loop drops World before the session and OpenVR library.
        unsafe {
            let api = &*self.api;
            if self.shown {
                (api.hide)(self.handle);
            }
            (api.clear_texture)(self.handle);
            (api.destroy)(self.handle);
        }
    }
}

impl Layer {
    fn hide(&mut self) -> Result<(), String> {
        if self.shown {
            // SAFETY: The layer owns this handle until Drop.
            check("HideOverlay", unsafe { ((*self.api).hide)(self.handle) })?;
            self.shown = false;
        }
        Ok(())
    }

    fn present(
        &mut self,
        quad: WorldQuad,
        #[cfg(windows)] images: &mut images::WorldImages,
    ) -> Result<(), String> {
        let handle = self.handle;
        if !(quad.width_m > 0.0 && quad.width_m.is_finite())
            || !quad.transform.iter().flatten().all(|v| v.is_finite())
        {
            return Err("invalid standing overlay geometry".into());
        }
        // SAFETY: This layer owns its handle. The transform matches HmdMatrix34_t and
        // the image byte count is checked before passing its pixels to the runtime.
        unsafe {
            let api = &*self.api;
            if self.current.is_none() {
                check("SetOverlayInputMethod", (api.set_input)(handle, INPUT_NONE))?;
            }
            if self.current.is_none_or(|q| q.order != quad.order) {
                check(
                    "SetOverlaySortOrder",
                    (api.set_sort_order)(handle, quad.order as u32),
                )?;
            }
            if self.current.is_none_or(|q| !q.image.same(quad.image)) {
                match quad.image {
                    QuadImage::Static(image) => {
                        let WorldTexture {
                            width,
                            height,
                            rgba,
                        } = image;
                        let bytes = width.checked_mul(*height).and_then(|n| n.checked_mul(4));
                        if rgba.is_empty() || bytes.map(|n| n as usize) != Some(rgba.len()) {
                            return Err("invalid standing overlay texture".into());
                        }
                        // SteamVR can exhaust its SetOverlayRaw shared blocks across repeated shows.
                        #[cfg(windows)]
                        {
                            let texture = Texture {
                                handle: images.get(image)?.as_raw(),
                                kind: TEXTURE_DIRECTX,
                                color_space: COLOR_SPACE_GAMMA,
                            };
                            check("SetOverlayTexture", (api.set_texture)(handle, &texture))?;
                        }
                        #[cfg(target_os = "linux")]
                        check(
                            "SetOverlayRaw",
                            (api.set_raw)(
                                handle,
                                rgba.as_ptr().cast_mut().cast(),
                                *width,
                                *height,
                                4,
                            ),
                        )?;
                    }
                    QuadImage::TapeLabel { mm } => {
                        #[cfg(windows)]
                        {
                            let texture = Texture {
                                handle: images.get_tape_label(mm)?.as_raw(),
                                kind: TEXTURE_DIRECTX,
                                color_space: COLOR_SPACE_GAMMA,
                            };
                            check("SetOverlayTexture", (api.set_texture)(handle, &texture))?;
                        }
                        #[cfg(target_os = "linux")]
                        {
                            let label = artwork::tape_label(mm);
                            let bytes = label
                                .width
                                .checked_mul(label.height)
                                .and_then(|n| n.checked_mul(4));
                            if label.rgba.is_empty()
                                || bytes.map(|n| n as usize) != Some(label.rgba.len())
                            {
                                return Err("invalid standing overlay tape label texture".into());
                            }
                            check(
                                "SetOverlayRaw",
                                (api.set_raw)(
                                    handle,
                                    label.rgba.as_ptr().cast_mut().cast(),
                                    label.width,
                                    label.height,
                                    4,
                                ),
                            )?;
                        }
                    }
                }
            }
            if self.current.is_none_or(|q| q.width_m != quad.width_m) {
                check(
                    "SetOverlayWidthInMeters",
                    (api.set_width)(handle, quad.width_m),
                )?;
            }
            if self.current.is_none_or(|q| q.transform != quad.transform) {
                check(
                    "SetOverlayTransformAbsolute",
                    (api.set_absolute)(handle, TRACKING_UNIVERSE_STANDING, &quad.transform),
                )?;
            }
            if !self.shown {
                check("ShowOverlay", (api.show)(handle))?;
                self.shown = true;
            }
        }
        self.current = Some(quad);
        Ok(())
    }
}

pub(super) struct World {
    api: *const OverlayTable,
    layers: Vec<Layer>,
    limit: usize,
    pending: Vec<WorldQuad>,
    // Handles must release their textures before the cache drops.
    #[cfg(windows)]
    images: Option<images::WorldImages>,
}

impl World {
    pub(super) fn new(get: GetInterface) -> Result<Self, String> {
        Ok(Self {
            api: interface(get, c"FnTable:IVROverlay_028")?.cast(),
            layers: Vec::new(),
            limit: MAX_LAYERS,
            pending: Vec::new(),
            #[cfg(windows)]
            images: None,
        })
    }

    pub(super) fn clear(&mut self) {
        self.layers.clear();
        self.limit = MAX_LAYERS;
        #[cfg(windows)]
        {
            self.images = None;
        }
    }

    /// Quads arrive in retention order, independent of their compositor sort order.
    pub(super) fn submit(
        &mut self,
        _overlay: &Overlay,
        quads: impl IntoIterator<Item = WorldQuad>,
    ) -> Result<(), String> {
        self.pending.clear();
        self.pending.extend(quads.into_iter().take(self.limit));
        let result = self.present(
            #[cfg(windows)]
            _overlay,
        );
        if result.is_err() {
            self.clear();
        }
        result
    }

    fn present(&mut self, #[cfg(windows)] overlay: &Overlay) -> Result<(), String> {
        let visible = fit_layers(&mut self.limit, &self.pending, self.layers.len(), |index| {
            let key = CString::new(format!("world.{}.{}", std::process::id(), index)).unwrap();
            let mut handle = 0;
            // SAFETY: CreateOverlay borrows both strings and writes one handle on success.
            let error = unsafe {
                ((*self.api).create)(key.as_ptr(), c"Standing overlay".as_ptr(), &mut handle)
            };
            if error == 0 {
                self.layers.push(Layer {
                    api: self.api,
                    handle,
                    current: None,
                    shown: false,
                });
            }
            error
        })?;
        let count = visible.len();
        let visible = &mut self.pending[..count];
        // Reserve cached artwork before assigning new images to the remaining handles.
        let mut matched = 0;
        for slot in 0..self.layers.len() {
            if matched == visible.len() {
                break;
            }
            let Some(current) = self.layers[slot].current.as_ref() else {
                continue;
            };
            let Some(offset) = visible[matched..].iter().position(|quad| {
                // All tape readings share one mutable D3D11 texture.
                matches!(
                    (current.image, quad.image),
                    (QuadImage::TapeLabel { .. }, QuadImage::TapeLabel { .. })
                ) || current.image.same(quad.image)
            }) else {
                continue;
            };
            if slot != matched {
                self.layers.swap(matched, slot);
            }
            if offset != 0 {
                visible.swap(matched, matched + offset);
            }
            matched += 1;
        }
        let (active, idle) = self.layers.split_at_mut(visible.len());
        for layer in idle {
            layer.hide()?;
        }
        if active.is_empty() {
            return Ok(());
        }
        #[cfg(windows)]
        let images = match self.images.as_mut() {
            Some(images) => images,
            None => {
                let (device, context) =
                    openvr_overlay::create_d3d11_device(overlay.adapter_index()?)?;
                self.images
                    .insert(images::WorldImages::new(device, context))
            }
        };
        for (layer, quad) in active.iter_mut().zip(visible) {
            layer.present(
                *quad,
                #[cfg(windows)]
                images,
            )?;
        }
        Ok(())
    }
}

// OpenVR's limit is shared with other processes and can only be discovered by creating a layer.
pub(super) fn fit_layers<'a>(
    limit: &mut usize,
    quads: &'a [WorldQuad],
    existing: usize,
    mut create: impl FnMut(usize) -> i32,
) -> Result<&'a [WorldQuad], String> {
    for index in existing..quads.len().min(*limit) {
        let error = create(index);
        if error == OVERLAY_LIMIT_EXCEEDED && index != 0 {
            *limit = index;
            eprintln!(
                "OpenVR standing overlay limit reached (EVROverlayError 13), keeping {index} layers"
            );
            break;
        }
        check("CreateOverlay", error)?;
    }
    Ok(&quads[..quads.len().min(*limit)])
}
