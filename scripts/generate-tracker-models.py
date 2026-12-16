#!/usr/bin/env python3
"""Generate the OpenVR and in-app tracker models from the same shells and atlases."""

import json
import math
from pathlib import Path
import struct
import zlib

ROOT = Path(__file__).resolve().parents[1]
OPENVR = ROOT / 'crates/dangofbt-openvr-driver/resources/resources/rendermodels'
MODELS = ROOT / 'assets/models'

SHELL = (78, 83, 89)
RECESS = (23, 26, 30)
LED = (64, 224, 208)
PORT_PX_PER_MM = 5


def png_chunk(tag, data):
    return struct.pack('>I', len(data)) + tag + data + struct.pack('>I', zlib.crc32(tag + data))


def texture(kind, face, width, height):
    def pixel(x, y):
        if x >= 244:
            return (SHELL, RECESS, SHELL, face)[y // 64]
        if x >= 192:
            # The top wall runs vertically in the atlas, between the caps and swatches.
            along = abs(y - 127.5) / PORT_PX_PER_MM
            across = abs(x - 217.5) / PORT_PX_PER_MM
            if along < 3.2 and across < 0.35:
                return (142, 148, 154)
            distance = math.hypot(max(along - 2.9, 0), across)
            if distance < 1.3:
                return RECESS
            if distance < 1.7:
                return (195, 200, 205)
            return SHELL
        x = abs(x - 95.5) * width / (256 * 0.72)
        y = (y - 127.5) * height / (256 * 0.96)
        light = math.hypot(max(x - 2, 0), y - (height / 2 - 4.5))
        if light < 1:
            return LED if light < 0.6 else RECESS
        if kind == 'wifi':
            radius = math.hypot(x, y - 4.5)
            if radius < 1.5 or (x < 1.15 * (4.5 - y) and min(abs(radius - 5), abs(radius - 9)) < 0.85):
                return (244, 246, 248)
        elif kind == 'hid':
            if (math.hypot(x, max(abs(y) - 4.5, 0)) < 1
                    or math.hypot(x - 4, max(abs(y) - 2, 0)) < 1):
                return (99, 104, 109)
        return face

    rows = bytearray()
    for y in range(256):
        rows.append(0)
        for x in range(256):
            rows.extend(pixel(x, y))
    return (b'\x89PNG\r\n\x1a\n'
            + png_chunk(b'IHDR', struct.pack('>IIBBBBB', 256, 256, 8, 2, 0, 0, 0))
            + png_chunk(b'IDAT', zlib.compress(rows, 9)) + png_chunk(b'IEND', b''))


def shell(name, width, height, depth, radius):
    # Dimensions in millimetres, vertices in metres. The pose origin is the shell centre.
    # Attributes stay in sensor axes (+Y to USB-C, +Z out of the front face) for the in-app GLB;
    # OpenVR OBJ vertices/normals rotate 180° around +Y so the front face points along OpenVR -Z forward.
    lines = [f'mtllib {name}.mtl', f'o {name}']
    attributes = {'v': [], 'vt': [], 'vn': []}

    def emit(tag, *values):
        fields = [str(x) if isinstance(x, int) else f'{x:.6f}' for x in values]
        attributes[tag].append(tuple(map(float, fields)))
        if tag in ('v', 'vn'):
            values = (-values[0], values[1], -values[2])
            fields = [
                str(x) if isinstance(x, int) else f'{(0.0 if x == 0 else x):.6f}'
                for x in values
            ]
        lines.append(' '.join([tag, *fields]))

    corners = []
    for i, (sx, sy) in enumerate(((1, 1), (-1, 1), (-1, -1), (1, -1))):
        for step in range(6):
            a = (i + step / 5) * math.pi / 2
            corners.append((sx * (width / 2 - radius), sy * (height / 2 - radius),
                            math.cos(a), math.sin(a)))
    n = len(corners)
    d = depth / 2
    profile = [(-d, 1.5), (1.2 - d, 0.3), (-0.6, 0.3), (-0.6, 0),
               (0.3, 0), (d - 1, 0), (d, 1)]
    for z, inset in profile:
        for x, y, nx, ny in corners:
            vx, vy = x + nx * (radius - inset), y + ny * (radius - inset)
            emit('v', vx / 1000, vy / 1000, z / 1000)
    faces = []
    for end, sign in ((0, -1), (len(profile) - 1, 1)):
        emit('vn', 0, 0, sign)
        for x, y, nx, ny in corners:
            vx, vy = x + nx * (radius - profile[end][1]), y + ny * (radius - profile[end][1])
            if sign > 0:
                emit('vt', 0.375 + vx * 0.72 / width, 0.5 + vy * 0.96 / height)
            else:
                # The rear cap uses the same plain swatch as the rear side walls.
                emit('vt', (249 + 6 * vx / width) / 256, 1 - (32 - 48 * vy / height) / 256)
        first = end * n + 1
        for j in range(1, n - 1):
            tri = (0, j, j + 1) if sign > 0 else (0, j + 1, j)
            faces.append([(first + k, (sign + 1) // 2 * n + k + 1, (sign + 3) // 2) for k in tri])

    for swatch in range(4):
        for u, v in ((246, 8), (252, 8), (252, 56), (246, 56)):
            emit('vt', u / 256, 1 - (64 * swatch + v) / 256)

    # Only the straight +Y edge of the front shell carries the USB-C opening.
    half_span = (width / 2 - radius) * PORT_PX_PER_MM
    half_depth = (profile[-2][0] - profile[-3][0]) * PORT_PX_PER_MM / 2
    for u, v in ((-1, 1), (-1, -1), (1, -1), (1, 1)):
        emit('vt', (218 + u * half_depth) / 256, (128 + v * half_span) / 256)

    for i, swatch in enumerate((0, 0, 0, 1, 2, 3)):
        z0, r0 = profile[i]
        z1, r1 = profile[i + 1]
        length = math.hypot(z1 - z0, r1 - r0)
        for _, _, nx, ny in corners:
            scale = (z1 - z0) / length
            emit('vn', nx * scale, ny * scale, (r1 - r0) / length)
        for j in range(n):
            a, b = i * n + j + 1, i * n + (j + 1) % n + 1
            top_wall = i == len(profile) - 3 and j == n // 4 - 1
            uv = 2 * n + 4 * (4 if top_wall else swatch) + 1
            p = (a, uv, a + 2)
            q = (b, uv + 1, b + 2)
            r = (b + n, uv + 2, b + 2)
            s = (a + n, uv + 3, a + 2)
            faces.extend(((p, q, r), (p, r, s)))
    lines.append('usemtl Shell')
    for face in faces:
        lines.append('f ' + ' '.join(f'{p}/{t}/{n}' for p, t, n in face))
    return ('\n'.join(lines) + '\n').encode('ascii'), attributes, faces


def glb(attributes, faces, png):
    # glTF indexes complete vertices, including splits at UV seams and sharp edges.
    vertices = {}
    indices = [vertices.setdefault(key, len(vertices)) for face in faces for key in face]
    data = bytearray()
    for p, t, n in vertices:
        u, v = attributes['vt'][t - 1]
        data.extend(struct.pack('<8f', *attributes['v'][p - 1], *attributes['vn'][n - 1], u, 1 - v))
    vertex_bytes = len(data)
    data.extend(struct.pack(f'<{len(indices)}H', *indices))
    index_bytes = len(data) - vertex_bytes
    data.extend(bytes(-len(data) % 4))
    image_offset = len(data)
    data.extend(png)

    def accessor(offset, shape):
        return dict(bufferView=0, byteOffset=offset, componentType=5126, count=len(vertices), type=shape)

    positions = accessor(0, 'VEC3')
    positions['min'] = list(map(min, zip(*attributes['v'])))
    positions['max'] = list(map(max, zip(*attributes['v'])))
    doc = {
        'asset': {'version': '2.0'},
        'scene': 0, 'scenes': [{'nodes': [0]}], 'nodes': [{'mesh': 0}],
        'meshes': [{'primitives': [{
            'attributes': {'POSITION': 0, 'NORMAL': 1, 'TEXCOORD_0': 2},
            'indices': 3, 'material': 0,
        }]}],
        'materials': [{'pbrMetallicRoughness': {'baseColorTexture': {'index': 0}, 'metallicFactor': 0}}],
        'textures': [{'source': 0}],
        'images': [{'bufferView': 2, 'mimeType': 'image/png'}],
        'accessors': [
            positions, accessor(12, 'VEC3'), accessor(24, 'VEC2'),
            dict(bufferView=1, componentType=5123, count=len(indices), type='SCALAR'),
        ],
        'bufferViews': [
            dict(buffer=0, byteLength=vertex_bytes, byteStride=32, target=34962),
            dict(buffer=0, byteOffset=vertex_bytes, byteLength=index_bytes, target=34963),
            dict(buffer=0, byteOffset=image_offset, byteLength=len(png)),
        ],
        'buffers': [{'byteLength': len(data)}],
    }
    metadata = json.dumps(doc, separators=(',', ':')).encode('ascii')
    metadata += b' ' * (-len(metadata) % 4)
    data.extend(bytes(-len(data) % 4))
    return (struct.pack('<4sIII4s', b'glTF', 2, 28 + len(metadata) + len(data), len(metadata), b'JSON')
            + metadata + struct.pack('<I4s', len(data), b'BIN\0') + data)


def generate(kind, dimensions, face):
    name = f'{kind}_tracker'
    path = OPENVR / name / name
    path.parent.mkdir(exist_ok=True)
    obj, attributes, faces = shell(name, *dimensions)
    png = texture(kind, face, *dimensions[:2])
    path.with_suffix('.obj').write_bytes(obj)
    material = ('newmtl Shell\nKa 1 1 1\nKd 1 1 1\nKs 0.12 0.12 0.12\nNs 24\nd 1\nillum 2\n'
                f'map_Kd {name}.png\n')
    path.with_suffix('.mtl').write_bytes(material.encode('ascii'))
    path.with_suffix('.png').write_bytes(png)
    (MODELS / f'{name}.glb').write_bytes(glb(attributes, faces, png))


if __name__ == '__main__':
    generate('virtual', (39, 37, 14, 3.5), (166, 167, 165))
    generate('wifi', (46, 49, 20, 4.5), (107, 115, 124))
    generate('hid', (28, 35, 10, 2.5), (218, 219, 217))
