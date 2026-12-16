pub(crate) type Vec3 = [f32; 3];
pub(crate) type Mat4 = [[f32; 4]; 4];

pub(crate) fn add(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

pub(crate) fn sub(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub(crate) fn scale(v: Vec3, amount: f32) -> Vec3 {
    [v[0] * amount, v[1] * amount, v[2] * amount]
}

pub(crate) fn dot(a: Vec3, b: Vec3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub(crate) fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

pub(crate) fn length(v: Vec3) -> f32 {
    dot(v, v).sqrt()
}

pub(crate) fn unit(v: Vec3) -> Vec3 {
    scale(v, length(v).recip())
}

pub(crate) fn rotation_columns([x, y, z, w]: [f32; 4]) -> [Vec3; 3] {
    let [x2, y2, z2] = [2.0 * x, 2.0 * y, 2.0 * z];
    let [xx, yy, zz] = [x * x2, y * y2, z * z2];
    let [xy, xz, yz] = [x * y2, x * z2, y * z2];
    let [wx, wy, wz] = [w * x2, w * y2, w * z2];
    [
        [1.0 - (yy + zz), xy + wz, xz - wy],
        [xy - wz, 1.0 - (xx + zz), yz + wx],
        [xz + wy, yz - wx, 1.0 - (xx + yy)],
    ]
}

pub(crate) fn transform_direction(basis: [Vec3; 3], [x, y, z]: Vec3) -> Vec3 {
    add(
        add(scale(basis[0], x), scale(basis[1], y)),
        scale(basis[2], z),
    )
}

pub(crate) fn affine([x, y, z]: [Vec3; 3], translation: Vec3) -> Mat4 {
    [
        [x[0], x[1], x[2], 0.0],
        [y[0], y[1], y[2], 0.0],
        [z[0], z[1], z[2], 0.0],
        [translation[0], translation[1], translation[2], 1.0],
    ]
}

pub(crate) fn mul_vec4(matrix: &Mat4, [x, y, z, w]: [f32; 4]) -> [f32; 4] {
    std::array::from_fn(|row| {
        matrix[0][row] * x + matrix[1][row] * y + matrix[2][row] * z + matrix[3][row] * w
    })
}

pub(crate) fn view_rh(eye: Vec3, target: Vec3) -> Mat4 {
    let back = unit(sub(eye, target));
    let right = unit([back[2], 0.0, -back[0]]);
    let up = cross(back, right);
    [
        [right[0], up[0], back[0], 0.0],
        [right[1], up[1], back[1], 0.0],
        [right[2], up[2], back[2], 0.0],
        [-dot(right, eye), -dot(up, eye), -dot(back, eye), 1.0],
    ]
}

pub(crate) fn perspective_rh(focal_length: f32, aspect: f32, near: f32, far: f32) -> Mat4 {
    let aspect = if aspect.is_finite() && aspect > 0.0 {
        aspect
    } else {
        1.0
    };
    let depth = far / (near - far);
    [
        [focal_length / aspect, 0.0, 0.0, 0.0],
        [0.0, focal_length, 0.0, 0.0],
        [0.0, 0.0, depth, -1.0],
        [0.0, 0.0, near * depth, 0.0],
    ]
}

pub(crate) fn view_projection(projection: &Mat4, view: Mat4) -> Mat4 {
    view.map(|col| mul_vec4(projection, col))
}

#[cfg(test)]
pub(crate) fn assert_near(a: f32, b: f32) {
    assert!((a - b).abs() < 1e-5, "{a} != {b}");
}
