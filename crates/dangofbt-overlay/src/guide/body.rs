use std::io::Cursor;

use dangofbt_viewport::skeleton_scene::RigidPartInstance;
use gltf::texture::MagFilter;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::Common::*;

use super::create;

type Vertex = [f32; 9];

pub(super) struct Body {
    vertices: Option<ID3D11Buffer>,
    indices: ID3D11Buffer,
    batches: Vec<Batch>,
}

struct Batch {
    texture: Option<ID3D11ShaderResourceView>,
    sampler: Option<ID3D11SamplerState>,
    start: u32,
    count: u32,
}

impl Body {
    pub(super) fn load(device: &ID3D11Device, parts: &[RigidPartInstance]) -> Result<Self, String> {
        let model = gltf::Gltf::from_slice(include_bytes!(
            "../../../../assets/models/skeleton/body.glb"
        ))
        .map_err(|e| format!("read guide body: {e}"))?;
        let blob = model
            .blob
            .as_deref()
            .ok_or("guide body has no binary data")?;
        let mut vertices = Vec::new();
        let mut indices = Vec::new();
        let mut batches = Vec::new();
        // One draw per paint texture. The part index selects the live rigid transform in the shader.
        for texture in model.textures() {
            let start = indices.len() as u32;
            for (slot, part) in parts.iter().enumerate() {
                let mesh = model
                    .nodes()
                    .find(|n| n.name() == Some(part.mesh_node_name))
                    .and_then(|n| n.mesh())
                    .ok_or_else(|| format!("guide body lacks {}", part.mesh_node_name))?;
                for primitive in mesh.primitives() {
                    let paint = primitive
                        .material()
                        .pbr_metallic_roughness()
                        .base_color_texture()
                        .ok_or("missing guide paint")?;
                    if paint.texture().index() != texture.index() {
                        continue;
                    }
                    let reader = primitive.reader(|_| Some(blob));
                    let positions = reader.read_positions().ok_or("missing guide positions")?;
                    let normals = reader.read_normals().ok_or("missing guide normals")?;
                    let uv = reader
                        .read_tex_coords(paint.tex_coord())
                        .ok_or("missing guide UVs")?
                        .into_f32();
                    let base = vertices.len() as u32;
                    vertices.extend(positions.zip(normals).zip(uv).map(
                        |(([x, y, z], [nx, ny, nz]), [u, v])| {
                            [x, y, z, slot as f32, nx, ny, nz, u, v]
                        },
                    ));
                    let offset = indices.len();
                    let local = reader.read_indices().ok_or("missing guide indices")?;
                    indices.extend(local.into_u32().map(|i| base + i));
                    // D3D11's default front faces are clockwise. Mirrored parts already reverse glTF winding.
                    if !part.mirrored {
                        for triangle in indices[offset..].as_chunks_mut::<3>().0 {
                            triangle.swap(1, 2);
                        }
                    }
                }
            }
            let filter = if texture.sampler().mag_filter() == Some(MagFilter::Nearest) {
                D3D11_FILTER_MIN_MAG_MIP_POINT
            } else {
                D3D11_FILTER_MIN_MAG_LINEAR_MIP_POINT
            };
            let desc = D3D11_SAMPLER_DESC {
                AddressU: D3D11_TEXTURE_ADDRESS_WRAP,
                AddressV: D3D11_TEXTURE_ADDRESS_WRAP,
                AddressW: D3D11_TEXTURE_ADDRESS_WRAP,
                ComparisonFunc: D3D11_COMPARISON_NEVER,
                Filter: filter,
                ..Default::default()
            };
            // SAFETY: The sampler descriptor and output slot live through the call.
            let sampler = create("paint sampler", |out| unsafe {
                device.CreateSamplerState(&desc, Some(out))
            })?;
            batches.push(Batch {
                texture: Some(paint_view(device, texture, blob)?),
                sampler: Some(sampler),
                start,
                count: indices.len() as u32 - start,
            });
        }
        Ok(Self {
            vertices: Some(buffer(device, D3D11_BIND_VERTEX_BUFFER, &vertices)?),
            indices: buffer(device, D3D11_BIND_INDEX_BUFFER, &indices)?,
            batches,
        })
    }

    pub(super) fn draw(&self, context: &ID3D11DeviceContext) {
        // SAFETY: Each binding points to one live resource. Every batch indexes the same immutable mesh.
        unsafe {
            context.IASetVertexBuffers(
                0,
                1,
                Some(&self.vertices),
                Some(&(size_of::<Vertex>() as u32)),
                Some(&0),
            );
            context.IASetIndexBuffer(&self.indices, DXGI_FORMAT_R32_UINT, 0);
            for batch in &self.batches {
                context.PSSetShaderResources(0, Some(std::slice::from_ref(&batch.texture)));
                context.PSSetSamplers(0, Some(std::slice::from_ref(&batch.sampler)));
                context.DrawIndexed(batch.count, batch.start, 0);
            }
        }
    }
}

fn buffer<T>(
    device: &ID3D11Device,
    bind: D3D11_BIND_FLAG,
    data: &[T],
) -> Result<ID3D11Buffer, String> {
    let desc = D3D11_BUFFER_DESC {
        ByteWidth: size_of_val(data) as u32,
        Usage: D3D11_USAGE_IMMUTABLE,
        BindFlags: bind.0 as u32,
        ..Default::default()
    };
    let initial = D3D11_SUBRESOURCE_DATA {
        pSysMem: data.as_ptr().cast(),
        ..Default::default()
    };
    // SAFETY: D3D copies ByteWidth bytes from the live vertex or index slice before returning.
    create("mesh buffer", |out| unsafe {
        device.CreateBuffer(&desc, Some(&initial), Some(out))
    })
}

fn paint_view(
    device: &ID3D11Device,
    texture: gltf::Texture<'_>,
    blob: &[u8],
) -> Result<ID3D11ShaderResourceView, String> {
    let gltf::image::Source::View {
        view,
        mime_type: "image/png",
    } = texture.source().source()
    else {
        return Err("expected embedded PNG guide paint".into());
    };
    let png = &blob[view.offset()..view.offset() + view.length()];
    let mut reader = png::Decoder::new(Cursor::new(png))
        .read_info()
        .map_err(|e| e.to_string())?;
    let mut rgba = vec![
        0;
        reader
            .output_buffer_size()
            .ok_or("guide paint is too large")?
    ];
    let frame = reader.next_frame(&mut rgba).map_err(|e| e.to_string())?;
    if frame.color_type != png::ColorType::Rgba || frame.bit_depth != png::BitDepth::Eight {
        return Err("expected RGBA8 guide paint".into());
    }
    let desc = D3D11_TEXTURE2D_DESC {
        Width: frame.width,
        Height: frame.height,
        MipLevels: 1,
        ArraySize: 1,
        Format: DXGI_FORMAT_R8G8B8A8_UNORM_SRGB,
        SampleDesc: DXGI_SAMPLE_DESC {
            Count: 1,
            Quality: 0,
        },
        Usage: D3D11_USAGE_IMMUTABLE,
        BindFlags: D3D11_BIND_SHADER_RESOURCE.0 as u32,
        ..Default::default()
    };
    let initial = D3D11_SUBRESOURCE_DATA {
        pSysMem: rgba.as_ptr().cast(),
        SysMemPitch: frame.width * 4,
        SysMemSlicePitch: 0,
    };
    // SAFETY: The decoded RGBA8 frame supplies the single subresource with four bytes per pixel.
    unsafe {
        let image = create("paint texture", |out| {
            device.CreateTexture2D(&desc, Some(&initial), Some(out))
        })?;
        create("paint view", |out| {
            device.CreateShaderResourceView(&image, None, Some(out))
        })
    }
}
