//! Space-tagged geometry and periodic angles for tracking and pose solving.

use std::f32::consts::{FRAC_PI_2, PI, TAU};
use std::fmt;
use std::marker::PhantomData;
use std::ops::{Add, Div, Mul, Neg, Sub};

/// Raw tracker sensor frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SensorSpace {}
/// Tracking frame before mounting and world alignment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrackingSpace {}
/// Local frame of an anatomical bone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoneSpace {}
/// Local frame of a bone's parent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParentSpace {}
/// Canonical SlimeVR world frame: right-handed, metres, `+Y` up, `-Z` forward.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorldSpace {}
/// Unity/VRChat world coordinates: left-handed, `+Y` up, `+Z` forward.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnitySpace {}
/// OpenVR tracking coordinates, with the same axes as SlimeVR.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpenVrSpace {}
/// glTF scene coordinates as used by SlimeVR's three.js viewport, with no basis change.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GltfSpace {}

/// An invalid input to a domain value constructor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ValidationError(pub &'static str);

impl fmt::Display for ValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid domain value: {}", self.0)
    }
}

impl std::error::Error for ValidationError {}

/// Position in coordinate space `S`.
#[derive(Debug, Clone, Copy, PartialEq, bincode::Encode, bincode::Decode)]
#[bincode(bounds = "")]
pub struct Point<S>(pub [f32; 3], pub PhantomData<S>);

/// Displacement or direction in coordinate space `S`.
#[derive(Debug, Clone, Copy, PartialEq, bincode::Encode, bincode::Decode)]
#[bincode(bounds = "")]
pub struct Vector<S>(pub [f32; 3], pub PhantomData<S>);

/// A length measured in metres.
#[derive(Debug, Clone, Copy, PartialEq, bincode::Encode, bincode::Decode)]
pub struct Metres(pub f32);

impl<S> Point<S> {
    pub const ORIGIN: Self = Self::new(0.0, 0.0, 0.0);

    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Self([x, y, z], PhantomData)
    }

    /// Translates this point without changing its coordinate space.
    #[allow(
        clippy::should_implement_trait,
        reason = "inherent convenience method mirrors std::ops::Add"
    )]
    pub fn add(self, displacement: Vector<S>) -> Self {
        Self(add_xyz(self.0, displacement.0), PhantomData)
    }

    /// Displacement from `other` to this point.
    #[allow(
        clippy::should_implement_trait,
        reason = "inherent convenience method mirrors std::ops::Sub"
    )]
    pub fn sub(self, other: Self) -> Vector<S> {
        Vector(sub_xyz(self.0, other.0), PhantomData)
    }

    pub fn lerp(self, other: Self, t: f32) -> Self {
        Self(lerp_xyz(self.0, other.0, t), PhantomData)
    }

    pub fn distance(self, other: Self) -> f32 {
        self.sub(other).length()
    }

    /// Re-tags the same coordinates; does not perform a basis change.
    pub const fn into_space<D>(self) -> Point<D> {
        Point(self.0, PhantomData)
    }
}

impl<S> Vector<S> {
    pub const ZERO: Self = Self::new(0.0, 0.0, 0.0);
    pub const X: Self = Self::new(1.0, 0.0, 0.0);
    pub const Y: Self = Self::new(0.0, 1.0, 0.0);
    pub const Z: Self = Self::new(0.0, 0.0, 1.0);

    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Self([x, y, z], PhantomData)
    }

    #[allow(
        clippy::should_implement_trait,
        reason = "inherent convenience method mirrors std::ops::Add"
    )]
    pub fn add(self, other: Self) -> Self {
        Self(add_xyz(self.0, other.0), PhantomData)
    }

    #[allow(
        clippy::should_implement_trait,
        reason = "inherent convenience method mirrors std::ops::Sub"
    )]
    pub fn sub(self, other: Self) -> Self {
        Self(sub_xyz(self.0, other.0), PhantomData)
    }

    pub fn scale(self, scale: f32) -> Self {
        Self(self.0.map(|x| x * scale), PhantomData)
    }

    pub fn dot(self, other: Self) -> f32 {
        dot_xyz(self.0, other.0)
    }

    pub fn cross(self, other: Self) -> Self {
        Self(cross_xyz(self.0, other.0), PhantomData)
    }

    pub fn length(self) -> f32 {
        self.length_sq().sqrt()
    }

    pub fn length_sq(self) -> f32 {
        dot_xyz(self.0, self.0)
    }

    /// Returns a unit vector, or zero if the input is zero or non-finite.
    pub fn normalize_or_zero(self) -> Self {
        let len_sq = dot_xyz(self.0, self.0);
        if len_sq.is_finite() && len_sq >= f32::MIN_POSITIVE {
            return self.scale(len_sq.sqrt().recip());
        }
        if self.0.iter().any(|x| !x.is_finite()) {
            return Self::ZERO;
        }
        let max = self.0.into_iter().map(f32::abs).fold(0.0, f32::max);
        if max == 0.0 {
            return Self::ZERO;
        }
        let scaled = self.0.map(|x| x / max);
        let inv = dot_xyz(scaled, scaled).sqrt().recip();
        Self(scaled.map(|x| x * inv), PhantomData)
    }

    pub fn lerp(self, other: Self, t: f32) -> Self {
        Self(lerp_xyz(self.0, other.0, t), PhantomData)
    }

    pub fn distance(self, other: Self) -> f32 {
        self.sub(other).length()
    }

    /// Orthogonal projection onto the horizontal plane; Y becomes zero.
    pub const fn project_xz(self) -> Self {
        Self::new(self.0[0], 0.0, self.0[2])
    }

    /// Re-tags the same coordinates; does not perform a basis change.
    pub const fn into_space<D>(self) -> Vector<D> {
        Vector(self.0, PhantomData)
    }
}

impl<S> Add<Vector<S>> for Point<S> {
    type Output = Self;

    fn add(self, rhs: Vector<S>) -> Self {
        self.add(rhs)
    }
}

impl<S> Sub for Point<S> {
    type Output = Vector<S>;

    fn sub(self, rhs: Self) -> Vector<S> {
        self.sub(rhs)
    }
}

impl<S> Add for Vector<S> {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        self.add(rhs)
    }
}

impl<S> Sub for Vector<S> {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self {
        self.sub(rhs)
    }
}

fn add_xyz([x, y, z]: [f32; 3], [a, b, c]: [f32; 3]) -> [f32; 3] {
    [x + a, y + b, z + c]
}

fn sub_xyz([x, y, z]: [f32; 3], [a, b, c]: [f32; 3]) -> [f32; 3] {
    [x - a, y - b, z - c]
}

fn dot_xyz([x, y, z]: [f32; 3], [a, b, c]: [f32; 3]) -> f32 {
    x * a + y * b + z * c
}

fn cross_xyz([x, y, z]: [f32; 3], [a, b, c]: [f32; 3]) -> [f32; 3] {
    [y * c - z * b, z * a - x * c, x * b - y * a]
}

fn lerp_xyz([x, y, z]: [f32; 3], [a, b, c]: [f32; 3], t: f32) -> [f32; 3] {
    let s = 1.0 - t;
    [s * x + t * a, s * y + t * b, s * z + t * c]
}

/// Periodic angle in radians. Like upstream `math/angle/angle.kt`, a half turn is `+π`.
///
/// Use the plain radians returned by [`Angle::radians`] or [`Angle::signed_radians_to`]
/// for non-periodic quantities such as a weighted residual or correction budget.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Default, bincode::Encode, bincode::Decode)]
pub struct Angle(f32);

impl Angle {
    pub const ZERO: Self = Self(0.0);

    /// Wraps radians to `(-π, π]`.
    pub fn from_radians(radians: f32) -> Self {
        if radians.abs() < PI {
            return Self(radians);
        }
        let r = radians % TAU;
        Self(if r > PI {
            r - TAU
        } else if r <= -PI {
            r + TAU
        } else {
            r
        })
    }

    /// Wraps degrees to `(-180°, 180°]` and stores them in radians.
    pub fn from_degrees(degrees: f32) -> Self {
        Self::from_radians((degrees % 360.0).to_radians())
    }

    pub const fn radians(self) -> f32 {
        self.0
    }

    pub fn degrees(self) -> f32 {
        self.0.to_degrees()
    }

    /// Shortest signed turn that takes this angle to `other`.
    pub fn shortest_delta_to(self, other: Self) -> Self {
        other - self
    }

    /// Shortest signed turn as a non-periodic scalar suitable for weighted math.
    pub fn signed_radians_to(self, other: Self) -> f32 {
        self.shortest_delta_to(other).radians()
    }

    /// Multiplies radians without wrapping the result.
    pub fn scaled_radians(self, scale: f32) -> f32 {
        self.0 * scale
    }
}

impl Neg for Angle {
    type Output = Self;

    fn neg(self) -> Self {
        Self::from_radians(-self.0)
    }
}

impl Add for Angle {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        Self::from_radians(self.0 + rhs.0)
    }
}

impl Sub for Angle {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self {
        Self::from_radians(self.0 - rhs.0)
    }
}

impl Mul<f32> for Angle {
    type Output = Self;

    fn mul(self, rhs: f32) -> Self {
        Self::from_radians(self.scaled_radians(rhs))
    }
}

impl Div<f32> for Angle {
    type Output = Self;

    fn div(self, rhs: f32) -> Self {
        Self::from_radians(self.0 / rhs)
    }
}

/// Unit quaternion `[x, y, z, w]` mapping from `From` to `To`.
#[derive(Debug, Clone, Copy, PartialEq, bincode::Encode, bincode::Decode)]
#[bincode(bounds = "")]
pub struct Rotation<From, To>([f32; 4], PhantomData<(From, To)>);

impl<From, To> Rotation<From, To> {
    pub const IDENTITY: Self = Self([0.0, 0.0, 0.0, 1.0], PhantomData);

    /// Unitizes the input while retaining its polarity. Near-zero input becomes identity.
    ///
    /// # Errors
    /// Returns an error when any component is non-finite.
    pub fn try_from_xyzw(xyzw: [f32; 4]) -> Result<Self, ValidationError> {
        if xyzw.iter().any(|x| !x.is_finite()) {
            return Err(ValidationError("non-finite quaternion component"));
        }
        let norm_sq = dot_quat(xyzw, xyzw);
        if norm_sq <= f32::EPSILON {
            return Ok(Self::IDENTITY);
        }
        if !norm_sq.is_finite() {
            let max = xyzw.into_iter().map(f32::abs).fold(0.0, f32::max);
            return Ok(Self::unitize(xyzw.map(|x| x / max)));
        }
        let inv = norm_sq.sqrt().recip();
        Ok(Self(xyzw.map(|x| x * inv), PhantomData))
    }

    #[inline]
    #[must_use]
    pub const fn xyzw(self) -> [f32; 4] {
        self.0
    }

    /// Re-tags both frames without modifying the quaternion or changing basis.
    pub const fn into_space<A, B>(self) -> Rotation<A, B> {
        Rotation(self.0, PhantomData)
    }

    /// Right-handed rotation around an axis, in radians. A zero axis yields identity.
    pub fn from_axis_angle(axis: Vector<From>, radians: f32) -> Self {
        let [x, y, z] = axis.normalize_or_zero().0;
        if [x, y, z] == [0.0; 3] {
            return Self::IDENTITY;
        }
        let (s, c) = (0.5 * radians).sin_cos();
        Self([x * s, y * s, z * s, c], PhantomData)
    }

    /// Intrinsic YXZ Euler rotation (`Ry * Rx * Rz`), with radians supplied as X, Y, Z.
    pub fn from_euler_yxz(x: f32, y: f32, z: f32) -> Self {
        let (sx, cx) = (0.5 * x).sin_cos();
        let (sy, cy) = (0.5 * y).sin_cos();
        let (sz, cz) = (0.5 * z).sin_cos();
        Self(
            [
                cy * cz * sx + cx * sy * sz,
                cx * cz * sy - cy * sx * sz,
                cx * cy * sz - cz * sx * sy,
                cx * cy * cz + sx * sy * sz,
            ],
            PhantomData,
        )
    }

    /// Intrinsic ZXY Euler rotation (`Rz * Rx * Ry`), with radians supplied as X, Y, Z.
    pub fn from_euler_zxy(x: f32, y: f32, z: f32) -> Self {
        let (sx, cx) = (0.5 * x).sin_cos();
        let (sy, cy) = (0.5 * y).sin_cos();
        let (sz, cz) = (0.5 * z).sin_cos();
        Self(
            [
                cy * cz * sx - cx * sy * sz,
                cx * cz * sy + cy * sx * sz,
                cz * sx * sy + cx * cy * sz,
                cx * cy * cz - sx * sy * sz,
            ],
            PhantomData,
        )
    }

    // Vendored ktmath `Matrix3.kt`: use atan2 rather than asin and solve the unused
    // axis from 2×2 minors so the extracted angles still compose near gimbal lock.
    const GIMBAL_EPSILON: f32 = 1e-7;

    /// Extracts intrinsic YXZ Euler angles, as `[x, y, z]` radians. At gimbal lock Z is zero.
    pub fn to_euler_yxz(self) -> [f32; 3] {
        let [[xx, yx, zx], [_, _, zy], [xz, yz, zz]] = self.to_mat3();
        let cos_x = (zx * zx + zz * zz).sqrt();
        if cos_x < Self::GIMBAL_EPSILON {
            [FRAC_PI_2.copysign(-zy), (-xz).atan2(xx), 0.0]
        } else {
            [
                (-zy).atan2(cos_x),
                zx.atan2(zz),
                (yz * zx - yx * zz).atan2(xx * zz - xz * zx),
            ]
        }
    }

    /// Extracts intrinsic ZXY Euler angles, as `[x, y, z]` radians. At gimbal lock Y is zero.
    pub fn to_euler_zxy(self) -> [f32; 3] {
        let [[xx, yx, zx], [xy, yy, zy], [_, yz, _]] = self.to_mat3();
        let cos_x = (yy * yy + yx * yx).sqrt();
        if cos_x < Self::GIMBAL_EPSILON {
            [FRAC_PI_2.copysign(yz), 0.0, xy.atan2(xx)]
        } else {
            [
                yz.atan2(cos_x),
                (yy * zx - yx * zy).atan2(yy * xx - yx * xy),
                (-yx).atan2(yy),
            ]
        }
    }

    /// Composes two rotations, applying `rhs` first and `self` second.
    #[allow(
        clippy::should_implement_trait,
        reason = "inherent convenience method mirrors std::ops::Mul"
    )]
    pub fn mul<A>(self, rhs: Rotation<A, From>) -> Rotation<A, To> {
        let q = mul_quat(self.0, rhs.0);
        Rotation::unitize(q)
    }

    /// Reverses the rotation and swaps its coordinate spaces.
    pub const fn inverse(self) -> Rotation<To, From> {
        let [x, y, z, w] = self.0;
        Rotation([-x, -y, -z, w], PhantomData)
    }

    pub fn rotate_vector(self, vector: Vector<From>) -> Vector<To> {
        Vector(self.rotate_xyz(vector.0), PhantomData)
    }

    /// Rotates a point about the origin.
    pub fn rotate_point(self, point: Point<From>) -> Point<To> {
        Point(self.rotate_xyz(point.0), PhantomData)
    }

    /// Spherical interpolation along the shortest rotational path (ktmath `interpR`).
    pub fn slerp(self, other: Self, t: f32) -> Self {
        if t == 0.0 {
            return self;
        }
        let (b, cosine) = nearest_twin(self.0, other.0);
        if t == 1.0 {
            return Self(b, PhantomData);
        }
        if cosine >= 0.9995 {
            return Self::unitize(blend_quat(self.0, b, 1.0 - t, t));
        }
        let theta = cosine.acos();
        // Unitizing the blend cancels the common spherical weight denominator.
        Self::unitize(blend_quat(
            self.0,
            b,
            ((1.0 - t) * theta).sin(),
            (t * theta).sin(),
        ))
    }

    /// Normalized linear interpolation after matching the target quaternion's polarity.
    pub fn nlerp(self, other: Self, t: f32) -> Self {
        let (b, _) = nearest_twin(self.0, other.0);
        Self::unitize(blend_quat(self.0, b, 1.0 - t, t))
    }

    /// Non-negative shortest rotational distance in radians, independent of quaternion polarity.
    pub fn angle_between(self, other: Self) -> f32 {
        let relative = self.mul(other.inverse());
        let [x, y, z, w] = relative.0;
        2.0 * (x * x + y * y + z * z).sqrt().atan2(w.abs())
    }

    /// Closest rotation about local `+Y`, not an Euler heading. An undefined twist is identity.
    pub fn project_yaw(self) -> Rotation<From, From> {
        let [_, y, _, w] = self.0;
        let len = y.hypot(w);
        if len == 0.0 {
            return Rotation::IDENTITY;
        }
        Rotation([0.0, y / len, 0.0, w / len], PhantomData)
    }

    /// Isolates the local `+Y` twist; equivalent to [`Self::project_yaw`].
    pub fn isolate_yaw(self) -> Rotation<From, From> {
        self.project_yaw()
    }

    /// Returns `(swing, twist)` such that `swing * twist == self` as rotations.
    pub fn swing_twist_y(self) -> (Self, Rotation<From, From>) {
        let twist = Self(self.0, PhantomData).project_yaw();
        let swing = self.mul(Rotation(twist.0, PhantomData).inverse());
        (swing, twist)
    }

    /// Upstream ktmath `eulerHeading`: YZX Euler heading, keeping the nearest quaternion twin.
    pub fn euler_heading(self) -> Rotation<From, From> {
        let [[xx, _, zx], _, [xz, _, zz]] = Self(self.0, PhantomData).to_mat3();
        let heading = if (xx * xx + xz * xz).sqrt() < Self::GIMBAL_EPSILON {
            zx.atan2(zz)
        } else {
            (-xz).atan2(xx)
        };
        let (y, w) = (0.5 * heading).sin_cos();
        Rotation(nearest_twin(self.0, [0.0, y, 0.0, w]).0, PhantomData)
    }

    /// Shortest rotation from the `from` direction to `to`, ignoring their magnitudes.
    /// A zero direction gives identity; opposite directions use a deterministic perpendicular axis.
    pub fn from_two_vectors(from: Vector<From>, to: Vector<To>) -> Self {
        let a = from.normalize_or_zero().0;
        let b = to.normalize_or_zero().0;
        if a == [0.0; 3] || b == [0.0; 3] {
            return Self::IDENTITY;
        }
        let dot = dot_xyz(a, b);
        let [x, y, z] = cross_xyz(a, b);
        if dot >= 0.0 {
            return Self::unitize([x, y, z, 1.0 + dot]);
        }
        let sin = x.hypot(y).hypot(z);
        if sin > 0.0 {
            // Scale out sin before normalizing. For near-antiparallel inputs, 1 + dot
            // loses precision, but sin / (1 - dot) is the same half-angle cotangent.
            return Self::unitize([x / sin, y / sin, z / sin, sin / (1.0 - dot)]);
        }
        let [ax, ay, az] = a.map(f32::abs);
        let axis = if ax <= ay && ax <= az {
            [1.0, 0.0, 0.0]
        } else if ay <= az {
            [0.0, 1.0, 0.0]
        } else {
            [0.0, 0.0, 1.0]
        };
        let [x, y, z] = cross_xyz(a, axis);
        Self::unitize([x, y, z, 0.0])
    }

    /// The 3×3 rotation matrix as `[row][column]`, acting on column vectors.
    pub fn to_mat3(self) -> [[f32; 3]; 3] {
        let [x, y, z, w] = self.0;
        let [xx, yy, zz, ww] = [x * x, y * y, z * z, w * w];
        let [xy, xz, yz] = [x * y, x * z, y * z];
        let [wx, wy, wz] = [w * x, w * y, w * z];
        let inv = (xx + yy + zz + ww).recip();
        let scale = 2.0 * inv;
        // Subtract paired components before summing so equal terms cancel at gimbal lock.
        [
            [
                ((ww - yy) + (xx - zz)) * inv,
                (xy - wz) * scale,
                (xz + wy) * scale,
            ],
            [
                (xy + wz) * scale,
                ((ww - xx) + (yy - zz)) * inv,
                (yz - wx) * scale,
            ],
            [
                (xz - wy) * scale,
                (yz + wx) * scale,
                ((ww - xx) + (zz - yy)) * inv,
            ],
        ]
    }

    /// The homogeneous rotation matrix as `[row][column]`, with no translation.
    pub fn to_mat4(self) -> [[f32; 4]; 4] {
        let [[a, b, c], [d, e, f], [g, h, i]] = self.to_mat3();
        [
            [a, b, c, 0.0],
            [d, e, f, 0.0],
            [g, h, i, 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ]
    }

    fn rotate_xyz(self, v: [f32; 3]) -> [f32; 3] {
        let [x, y, z, w] = self.0;
        let q = [x, y, z];
        let t = cross_xyz(q, v).map(|x| x * 2.0);
        add_xyz(add_xyz(v, t.map(|x| x * w)), cross_xyz(q, t))
    }

    fn unitize(q: [f32; 4]) -> Self {
        let norm_sq = dot_quat(q, q);
        if !norm_sq.is_finite() || norm_sq <= f32::EPSILON * f32::EPSILON {
            return Self::IDENTITY;
        }
        let inv = norm_sq.sqrt().recip();
        Self(q.map(|x| x * inv), PhantomData)
    }
}

impl<A, From, To> Mul<Rotation<A, From>> for Rotation<From, To> {
    type Output = Rotation<A, To>;

    fn mul(self, rhs: Rotation<A, From>) -> Self::Output {
        self.mul(rhs)
    }
}

fn mul_quat([x, y, z, w]: [f32; 4], [a, b, c, d]: [f32; 4]) -> [f32; 4] {
    [
        w * a + x * d + y * c - z * b,
        w * b - x * c + y * d + z * a,
        w * c + x * b - y * a + z * d,
        w * d - x * a - y * b - z * c,
    ]
}

fn dot_quat([x, y, z, w]: [f32; 4], [a, b, c, d]: [f32; 4]) -> f32 {
    x * a + y * b + z * c + w * d
}

fn nearest_twin(a: [f32; 4], b: [f32; 4]) -> ([f32; 4], f32) {
    let dot = dot_quat(a, b);
    if dot < 0.0 {
        (b.map(|x| -x), -dot)
    } else {
        (b, dot)
    }
}

fn blend_quat(a: [f32; 4], b: [f32; 4], s: f32, t: f32) -> [f32; 4] {
    std::array::from_fn(|i| s * a[i] + t * b[i])
}

// `vrcosc/output-encoder.kt`: reflect Z for coordinates and conjugate R by the
// same reflection for rotations. VMC sends the opposite quaternion twin.
macro_rules! basis_adapters {
    ($geometry:ident) => {
        impl $geometry<WorldSpace> {
            /// Converts SlimeVR coordinates to the Unity/VRChat OSC basis.
            pub const fn to_unity(self) -> $geometry<UnitySpace> {
                $geometry(mirror_z(self.0), PhantomData)
            }

            /// Converts to OpenVR's equivalent right-handed basis.
            pub const fn to_openvr(self) -> $geometry<OpenVrSpace> {
                self.into_space()
            }

            /// Converts to the viewport's glTF basis, with no axis remapping.
            pub const fn to_gltf(self) -> $geometry<GltfSpace> {
                self.into_space()
            }

            /// Converts the Unity/VRChat OSC basis back to SlimeVR coordinates.
            pub const fn from_unity(value: $geometry<UnitySpace>) -> Self {
                Self(mirror_z(value.0), PhantomData)
            }

            /// Converts OpenVR's equivalent right-handed basis back to SlimeVR.
            pub const fn from_openvr(value: $geometry<OpenVrSpace>) -> Self {
                value.into_space()
            }

            /// Converts the glTF viewport basis back to SlimeVR, with no axis remapping.
            pub const fn from_gltf(value: $geometry<GltfSpace>) -> Self {
                value.into_space()
            }
        }
    };
}

const fn mirror_z([x, y, z]: [f32; 3]) -> [f32; 3] {
    [x, y, -z]
}

basis_adapters!(Point);
basis_adapters!(Vector);

impl Rotation<WorldSpace, WorldSpace> {
    /// Changes both frames of a rotation to the Unity/VRChat OSC basis.
    pub const fn to_unity(self) -> Rotation<UnitySpace, UnitySpace> {
        Rotation(mirror_quat_z(self.0), PhantomData)
    }

    /// Changes both frames to OpenVR's equivalent right-handed basis.
    pub const fn to_openvr(self) -> Rotation<OpenVrSpace, OpenVrSpace> {
        self.into_space()
    }

    /// Changes both frames to the viewport's glTF basis, with no axis remapping.
    pub const fn to_gltf(self) -> Rotation<GltfSpace, GltfSpace> {
        self.into_space()
    }

    /// Changes both frames of a Unity/VRChat OSC rotation back to the SlimeVR basis.
    pub const fn from_unity(rotation: Rotation<UnitySpace, UnitySpace>) -> Self {
        Self(mirror_quat_z(rotation.0), PhantomData)
    }

    /// Re-tags a rotation in OpenVR's equivalent right-handed basis.
    pub const fn from_openvr(rotation: Rotation<OpenVrSpace, OpenVrSpace>) -> Self {
        rotation.into_space()
    }

    /// Re-tags a rotation from the viewport's glTF basis.
    pub const fn from_gltf(rotation: Rotation<GltfSpace, GltfSpace>) -> Self {
        rotation.into_space()
    }
}

const fn mirror_quat_z([x, y, z, w]: [f32; 4]) -> [f32; 4] {
    [-x, -y, z, w]
}

/// Preserves raw wire quaternion observation BEFORE twin-polarity alignment so
/// Continuous Calibration advances on distinct raw emissions, as in SlimeVR Server.
#[derive(Debug, Clone, Copy, PartialEq, bincode::Encode, bincode::Decode)]
pub struct RawRotation {
    attitude: Rotation<SensorSpace, TrackingSpace>,
    observed_xyzw: [f32; 4],
}

impl RawRotation {
    #[must_use]
    pub fn from_wire_xyzw(xyzw: [f32; 4]) -> Self {
        let attitude = Rotation::try_from_xyzw(xyzw).unwrap_or(Rotation::IDENTITY);
        Self {
            attitude,
            observed_xyzw: xyzw,
        }
    }

    /// The solver consumes the grip orientation, but a physical probe uses the device axes.
    pub fn from_driver_xyzw(
        observed_xyzw: [f32; 4],
        grip: Rotation<WorldSpace, WorldSpace>,
    ) -> Result<Self, ValidationError> {
        let device = Rotation::<WorldSpace, WorldSpace>::try_from_xyzw(observed_xyzw)?;
        let mut raw = Self::from_wire_xyzw((device * grip).xyzw());
        raw.observed_xyzw = observed_xyzw;
        Ok(raw)
    }

    #[inline]
    #[must_use]
    pub const fn attitude(self) -> Rotation<SensorSpace, TrackingSpace> {
        self.attitude
    }

    /// Wire components before normalization or fallback to identity.
    #[inline]
    #[must_use]
    pub const fn observed_xyzw(self) -> [f32; 4] {
        self.observed_xyzw
    }

    #[inline]
    #[must_use]
    pub fn is_distinct_from(self, prev: Self) -> bool {
        self.observed_xyzw != prev.observed_xyzw
    }
}
