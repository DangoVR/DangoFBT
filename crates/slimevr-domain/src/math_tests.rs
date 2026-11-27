use std::f32::consts::{FRAC_1_SQRT_2, FRAC_PI_2, FRAC_PI_4, PI, TAU};

use super::*;

type Q = Rotation<WorldSpace, WorldSpace>;

fn close<const N: usize>(actual: [f32; N], expected: [f32; N]) {
    assert!(
        actual
            .iter()
            .zip(expected)
            .all(|(&a, b)| (a - b).abs() < 2e-6),
        "{actual:?} != {expected:?}"
    );
}

fn same_rotation<A, B>(a: Rotation<A, B>, b: Rotation<A, B>, tolerance: f32) {
    let error = a.angle_between(b);
    assert!(error <= tolerance, "rotations differ by {error} radians");
}

#[test]
fn vector_and_point_operations_preserve_geometric_meaning() {
    let a = Vector::<WorldSpace>::new(3.0, 4.0, 0.0);
    let b = Vector::new(0.0, 0.0, 2.0);
    assert_eq!(a.length_sq(), 25.0);
    assert_eq!(a.length(), 5.0);
    assert_eq!(a.dot(b), 0.0);
    assert_eq!(a.cross(b).0, [8.0, -6.0, 0.0]);
    assert_eq!((a + b - b).0, a.0);
    assert_eq!(a.scale(2.0).0, [6.0, 8.0, 0.0]);
    assert_eq!(a.distance(b), 29.0_f32.sqrt());
    close(a.normalize_or_zero().0, [0.6, 0.8, 0.0]);
    assert_eq!(Vector::<WorldSpace>::ZERO.normalize_or_zero(), Vector::ZERO);
    close(
        Vector::<WorldSpace>::new(f32::MAX, 0.0, 0.0)
            .normalize_or_zero()
            .0,
        Vector::<WorldSpace>::X.0,
    );
    close(
        Vector::<WorldSpace>::new(0.0, 1e-22, 0.0)
            .normalize_or_zero()
            .0,
        Vector::<WorldSpace>::Y.0,
    );
    assert_eq!(a.lerp(b, 0.25).0, [2.25, 3.0, 0.5]);
    assert_eq!((a + b).project_xz().0, [3.0, 0.0, 2.0]);

    let origin = Point::<WorldSpace>::new(1.0, 2.0, 3.0);
    let moved = origin + a;
    assert_eq!(moved.0, [4.0, 6.0, 3.0]);
    assert_eq!(moved - origin, a);
    assert_eq!(origin.lerp(moved, 0.5).0, [2.5, 4.0, 3.0]);
    assert_eq!(origin.distance(moved), 5.0);
}

#[test]
fn hamilton_product_inverse_and_composition_are_space_typed() {
    // ktmath QuaternionTest.times, converted from WXYZ and normalized.
    let a = Q::try_from_xyzw([2.0, 3.0, 4.0, 1.0]).unwrap();
    let b = Q::try_from_xyzw([6.0, 7.0, 8.0, 5.0]).unwrap();
    let expected = Q::try_from_xyzw([12.0, 30.0, 24.0, -60.0]).unwrap();
    close((a * b).xyzw(), expected.xyzw());
    same_rotation(a * a.inverse(), Q::IDENTITY, 1e-6);
    same_rotation(a.inverse() * a, Q::IDENTITY, 1e-6);

    let a = a.into_space::<SensorSpace, TrackingSpace>();
    let b = b.into_space::<TrackingSpace, BoneSpace>();
    let c = Rotation::<BoneSpace, WorldSpace>::from_axis_angle(Vector::Y, 0.7);
    let left: Rotation<SensorSpace, WorldSpace> = (c * b) * a;
    let right: Rotation<SensorSpace, WorldSpace> = c * (b * a);
    same_rotation(left, right, 1e-6);
    let v = Vector::new(1.5, -0.9, 0.8);
    close(
        left.rotate_vector(v).0,
        c.rotate_vector(b.rotate_vector(a.rotate_vector(v))).0,
    );
    let p = Point::new(1.5, -0.9, 0.8);
    close(left.inverse().rotate_point(left.rotate_point(p)).0, p.0);
}

#[test]
fn rotation_normalization_keeps_polarity_and_handles_finite_extremes() {
    close(
        Q::try_from_xyzw([f32::MAX, 0.0, 0.0, f32::MAX])
            .unwrap()
            .xyzw(),
        [FRAC_1_SQRT_2, 0.0, 0.0, FRAC_1_SQRT_2],
    );
    assert_eq!(Q::try_from_xyzw([0.0; 4]), Ok(Q::IDENTITY));
    assert_eq!(
        Q::try_from_xyzw([0.0, 0.0, 0.0, -2.0]).unwrap().xyzw(),
        [0.0, 0.0, 0.0, -1.0]
    );
    assert!(Q::try_from_xyzw([0.0, f32::INFINITY, 0.0, 1.0]).is_err());
}

#[test]
fn euler_orders_match_axis_composition_and_round_trip_at_gimbal_lock() {
    for [x, y, z] in [
        [0.2, -1.25, 2.7],
        [-2.4, -2.7, 2.1],
        [FRAC_PI_2, 1.1, 0.4],
        [-FRAC_PI_2, 1.1, 0.4],
        [FRAC_PI_2 - 1e-5, -1.0, 2.0],
        [-FRAC_PI_2 + 1e-5, -1.0, 2.0],
        [FRAC_PI_2 + 5e-4, 3.0, -2.0],
    ] {
        let rx = Q::from_axis_angle(Vector::X, x);
        let ry = Q::from_axis_angle(Vector::Y, y);
        let rz = Q::from_axis_angle(Vector::Z, z);
        let yxz = Q::from_euler_yxz(x, y, z);
        let zxy = Q::from_euler_zxy(x, y, z);
        same_rotation(yxz, ry * rx * rz, 1e-6);
        same_rotation(zxy, rz * rx * ry, 1e-6);
        let [a, b, c] = yxz.to_euler_yxz();
        same_rotation(yxz, Q::from_euler_yxz(a, b, c), 2e-6);
        let [a, b, c] = zxy.to_euler_zxy();
        same_rotation(zxy, Q::from_euler_zxy(a, b, c), 2e-6);
    }

    // ktmath QuaternionTest.eulerAnglesYXZ/ZXY.
    let q = Q::try_from_xyzw([2.0, 3.0, 4.0, 1.0]).unwrap();
    let [x, y, z] = q.to_euler_yxz();
    same_rotation(q, Q::from_euler_yxz(x, y, z), 1e-6);
    let [x, y, z] = q.to_euler_zxy();
    same_rotation(q, Q::from_euler_zxy(x, y, z), 1e-6);
}

#[test]
fn yaw_projection_and_swing_twist_keep_distinct_semantics_from_euler_heading() {
    let tilt = Q::from_axis_angle(Vector::X, 0.9);
    let yaw = Q::from_axis_angle(Vector::Y, -1.2);
    let combined = tilt * yaw;
    same_rotation(combined.project_yaw(), yaw, 1e-6);
    same_rotation(combined.isolate_yaw(), yaw, 1e-6);
    let (swing, twist) = combined.swing_twist_y();
    same_rotation(swing, tilt, 1e-6);
    same_rotation(twist, yaw, 1e-6);
    same_rotation(swing * twist, combined, 1e-6);
    close(
        combined.rotate_vector(Vector::Y).0,
        swing.rotate_vector(Vector::Y).0,
    );
    assert!(combined.euler_heading().angle_between(twist) > 0.02);

    let upside_down = Q::try_from_xyzw([1.0, 0.0, 0.0, 0.0]).unwrap();
    let (swing, twist) = upside_down.swing_twist_y();
    assert_eq!(twist, Q::IDENTITY);
    same_rotation(swing, upside_down, 1e-6);
}

#[test]
fn slerp_and_nlerp_use_nearest_twins_and_slerp_has_constant_angular_speed() {
    let a = Q::from_euler_yxz(0.5, -0.3, 0.2);
    let opposite = Q::try_from_xyzw(a.xyzw().map(|x| -x)).unwrap();
    for t in [0.0, 0.25, 0.5, 0.75, 1.0] {
        same_rotation(a, a.slerp(opposite, t), 1e-6);
        same_rotation(a, a.nlerp(opposite, t), 1e-6);
    }

    let target = Q::from_axis_angle(Vector::Y, FRAC_PI_2);
    let opposite = Q::try_from_xyzw(target.xyzw().map(|x| -x)).unwrap();
    let expected = Q::from_axis_angle(Vector::Y, FRAC_PI_4);
    same_rotation(Q::IDENTITY.slerp(opposite, 0.5), expected, 1e-6);
    same_rotation(Q::IDENTITY.nlerp(opposite, 0.5), expected, 1e-6);
    close(
        [Q::IDENTITY.angle_between(Q::IDENTITY.slerp(opposite, 0.25))],
        [FRAC_PI_2 / 4.0],
    );
    close([Q::IDENTITY.angle_between(opposite)], [FRAC_PI_2]);
}

#[test]
fn shortest_vector_rotation_handles_exact_and_near_antipodes() {
    // ktmath QuaternionTest.fromTo and sandwich.
    let q = Q::from_two_vectors(Vector::X, Vector::Y);
    same_rotation(q, Q::from_axis_angle(Vector::Z, FRAC_PI_2), 1e-6);
    close(
        Q::from_axis_angle(Vector::X, FRAC_PI_2)
            .rotate_vector(Vector::new(1.0, 1.0, 0.0))
            .0,
        [1.0, 0.0, 1.0],
    );
    let x = Vector::X;
    for target in [x, x.scale(-1.0), Vector::new(-1.0, 1e-4, 0.0)] {
        close(
            Q::from_two_vectors(x.scale(2.0), target).rotate_vector(x).0,
            target.normalize_or_zero().0,
        );
    }
    assert_eq!(Q::from_two_vectors(Vector::ZERO, x), Q::IDENTITY);
    assert_eq!(Q::from_axis_angle(Vector::ZERO, PI), Q::IDENTITY);
}

#[test]
fn matrices_act_on_columns_and_match_quaternion_rotation() {
    let q = Q::from_axis_angle(Vector::Z, PI);
    for (actual, expected) in
        q.to_mat3()
            .into_iter()
            .zip([[-1.0, 0.0, 0.0], [0.0, -1.0, 0.0], [0.0, 0.0, 1.0]])
    {
        close(actual, expected);
    }
    let q = Q::from_euler_zxy(0.4, 1.7, -0.8);
    let point = Point::new(1.0, 3.0, 7.0);
    let matrix_result = q
        .to_mat3()
        .map(|[x, y, z]| Vector::<WorldSpace>::new(x, y, z).dot(point - Point::ORIGIN));
    close(matrix_result, q.rotate_point(point).0);
    let m4 = q.to_mat4();
    for (row, expected) in m4.into_iter().take(3).zip(q.to_mat3()) {
        close(row, [expected[0], expected[1], expected[2], 0.0]);
    }
    assert_eq!(m4[3], [0.0, 0.0, 0.0, 1.0]);
}

#[test]
fn basis_adapters_match_vrchat_mirror_and_right_handed_passthroughs() {
    let point = Point::new(0.2, 1.7, -0.6);
    let vector = Vector::new(2.0, 0.3, -0.4);
    let q = Q::from_euler_yxz(0.5, -0.3, 0.2);
    let [x, y, z, w] = q.xyzw();
    assert_eq!(point.to_unity().0, [0.2, 1.7, 0.6]);
    assert_eq!(vector.to_unity().0, [2.0, 0.3, 0.4]);
    assert_eq!(q.to_unity().xyzw(), [-x, -y, z, w]);
    close(
        q.to_unity().rotate_vector(vector.to_unity()).0,
        q.rotate_vector(vector).to_unity().0,
    );
    close(
        q.to_unity().rotate_point(point.to_unity()).0,
        q.rotate_point(point).to_unity().0,
    );
    assert_eq!(Q::from_unity(q.to_unity()), q);
    assert_eq!(q.to_openvr().xyzw(), q.xyzw());
    assert_eq!(Q::from_openvr(q.to_openvr()), q);
    assert_eq!(q.to_gltf().xyzw(), q.xyzw());
    assert_eq!(Q::from_gltf(q.to_gltf()), q);
    assert_eq!(Point::from_unity(point.to_unity()), point);
    assert_eq!(Point::from_openvr(point.to_openvr()), point);
    assert_eq!(Point::from_gltf(point.to_gltf()), point);
    assert_eq!(Vector::from_unity(vector.to_unity()), vector);
    assert_eq!(Vector::from_openvr(vector.to_openvr()), vector);
    assert_eq!(Vector::from_gltf(vector.to_gltf()), vector);
}

#[test]
fn angle_wraps_but_weighted_signed_radians_do_not() {
    let a = Angle::from_degrees(175.0);
    let b = Angle::from_degrees(-175.0);
    close([a.signed_radians_to(b)], [10.0_f32.to_radians()]);
    close([b.signed_radians_to(a)], [-10.0_f32.to_radians()]);
    assert_eq!(Angle::from_radians(-PI).radians(), PI);
    assert_eq!(Angle::from_radians(TAU), Angle::ZERO);
    close([Angle::from_degrees(540.0).radians()], [PI]);
    let residual = Angle::from_degrees(55.0);
    assert!(residual.scaled_radians(10.0) > TAU);
    assert!((residual * 10.0).radians().abs() <= PI);
    close([(residual / 2.0).degrees() / 180.0], [27.5 / 180.0]);
}

#[test]
fn raw_distinctness_precedes_normalization_and_twin_alignment() {
    let xyzw = [0.25, -0.5, 0.125, 1.0];
    let a = RawRotation::from_wire_xyzw(xyzw);
    let negative = RawRotation::from_wire_xyzw(xyzw.map(|x| -x));
    let scaled = RawRotation::from_wire_xyzw(xyzw.map(|x| 2.0 * x));
    assert!(!a.is_distinct_from(RawRotation::from_wire_xyzw(xyzw)));
    assert!(a.is_distinct_from(negative));
    assert!(negative.is_distinct_from(a));
    assert!(a.is_distinct_from(scaled));
    same_rotation(a.attitude(), negative.attitude(), 1e-6);
    same_rotation(a.attitude(), scaled.attitude(), 1e-6);
}
