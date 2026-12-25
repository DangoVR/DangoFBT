use std::cell::RefCell;
use std::ptr::null;

use super::*;
use artwork::BoneStyle;

#[derive(Default)]
struct Calls {
    creates: usize,
    destroys: usize,
    shows: usize,
    hides: usize,
    uploads: Vec<u64>,
    transforms: usize,
    orders: usize,
    widths: usize,
}

thread_local! {
    static CALLS: RefCell<Calls> = RefCell::default();
}

extern "system" fn create(_: *const c_char, _: *const c_char, handle: *mut u64) -> i32 {
    CALLS.with_borrow_mut(|calls| {
        calls.creates += 1;
        if calls.creates > 4 {
            return OVERLAY_LIMIT_EXCEEDED;
        }
        // SAFETY: World passes a writable handle slot to CreateOverlay.
        unsafe { *handle = calls.creates as u64 };
        0
    })
}

extern "system" fn destroy(_: u64) -> i32 {
    CALLS.with_borrow_mut(|calls| calls.destroys += 1);
    0
}

extern "system" fn show(_: u64) -> i32 {
    CALLS.with_borrow_mut(|calls| calls.shows += 1);
    0
}

extern "system" fn hide(_: u64) -> i32 {
    CALLS.with_borrow_mut(|calls| calls.hides += 1);
    0
}

extern "system" fn set_raw(handle: u64, _: *mut c_void, _: u32, _: u32, _: u32) -> i32 {
    CALLS.with_borrow_mut(|calls| calls.uploads.push(handle));
    0
}

extern "system" fn set_absolute(_: u64, _: i32, _: *const Transform) -> i32 {
    CALLS.with_borrow_mut(|calls| calls.transforms += 1);
    0
}

extern "system" fn set_sort_order(_: u64, _: u32) -> i32 {
    CALLS.with_borrow_mut(|calls| calls.orders += 1);
    0
}

extern "system" fn set_width(_: u64, _: f32) -> i32 {
    CALLS.with_borrow_mut(|calls| calls.widths += 1);
    0
}

extern "system" fn set_input(_: u64, _: i32) -> i32 {
    0
}

extern "system" fn clear_texture(_: u64) -> i32 {
    0
}

const API: &OverlayTable = &OverlayTable {
    _find: null(),
    create,
    _create_subview: null(),
    destroy,
    _before_sort_order: [null(); 16],
    set_sort_order,
    _get_sort_order: null(),
    set_width,
    _before_absolute: [null(); 10],
    set_absolute,
    _before_show: [null(); 9],
    show,
    hide,
    _before_input: [null(); 5],
    set_input,
    _before_clear: [null(); 10],
    clear_texture,
    set_raw,
};

fn world() -> World {
    CALLS.set(Calls::default());
    World {
        api: API,
        layers: Vec::new(),
        limit: MAX_LAYERS,
        pending: Vec::new(),
    }
}

fn bone(x: f32, style: BoneStyle) -> WorldQuad {
    WorldQuad {
        transform: [[1., 0., 0., x], [0., 1., 0., 0.], [0., 0., 1., -1.]],
        width_m: 0.3,
        image: QuadImage::Static(artwork::bone(0.3, style, None).1),
        order: Order::Physical,
    }
}

fn frame(world: &mut World, quads: &[WorldQuad]) {
    world.pending.clear();
    world.pending.extend_from_slice(quads);
    world.present().unwrap();
    let mut shown: Vec<_> = world.layers.iter().filter(|layer| layer.shown).collect();
    for quad in quads.iter().take(4) {
        let index = shown
            .iter()
            .position(|layer| {
                let q = layer.current.unwrap();
                q.image.same(quad.image)
                    && q.transform == quad.transform
                    && q.order == quad.order
                    && q.width_m == quad.width_m
            })
            .expect("missing visible quad");
        shown.swap_remove(index);
    }
    assert!(shown.is_empty(), "stale overlay");
}

#[test]
fn culling_and_return_reuse_handles_and_cached_state_at_the_shared_limit() {
    let mut world = world();
    let a = bone(1., BoneStyle::Physical);
    let b = bone(2., BoneStyle::Game);
    let c = bone(3., BoneStyle::Both);
    let d = bone(4., BoneStyle::Game);
    let full = [a, b, c, d, bone(5., BoneStyle::Tape)];
    frame(&mut world, &[]);
    frame(&mut world, &full);
    frame(&mut world, &[b, d]);
    frame(&mut world, &[b, d]);
    frame(&mut world, &[]);
    frame(&mut world, &[]);
    frame(&mut world, &full);
    CALLS.with_borrow(|calls| {
        assert_eq!((calls.creates, calls.destroys), (5, 0));
        assert_eq!((calls.shows, calls.hides), (8, 4));
        assert_eq!(calls.uploads.len(), 4);
        assert_eq!((calls.orders, calls.widths, calls.transforms), (4, 4, 4));
    });
    frame(&mut world, &[a, c]);
    frame(&mut world, &[b, d]);
    frame(&mut world, &[a, c]);
    world.clear();
    CALLS.with_borrow(|calls| {
        assert_eq!((calls.creates, calls.destroys), (5, 4));
        assert_eq!(calls.uploads.len(), 4);
        assert_eq!(calls.hides, calls.shows);
    });
    assert_eq!(world.limit, MAX_LAYERS);
}

#[test]
fn new_artwork_cannot_displace_a_later_match_or_leave_a_stale_tape_reading() {
    let mut world = world();
    let a = bone(1., BoneStyle::Physical);
    let b = bone(2., BoneStyle::Game);
    let replacement = bone(3., BoneStyle::Both);
    let tape = |mm| WorldQuad {
        image: QuadImage::TapeLabel { mm },
        order: Order::Tool,
        ..a
    };
    frame(&mut world, &[a, b, tape(240)]);
    frame(&mut world, &[a]);
    frame(&mut world, &[replacement, a, tape(420)]);
    frame(&mut world, &[]);
    let moved = WorldQuad {
        transform: b.transform,
        width_m: 0.5,
        order: Order::Game,
        ..a
    };
    frame(&mut world, &[tape(240), moved, replacement]);
    CALLS.with_borrow(|calls| {
        assert_eq!(calls.creates, 3);
        assert_eq!(calls.uploads, [1, 2, 3, 3, 2, 3]);
        assert_eq!((calls.orders, calls.widths, calls.transforms), (4, 4, 5));
    });
}
