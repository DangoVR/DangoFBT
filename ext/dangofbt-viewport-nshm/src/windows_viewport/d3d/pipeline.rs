use dangofbt_viewport::assets::{TextureAsset, Wrap};
use dangofbt_viewport::scene_buffers::Winding;
use windows::Win32::Foundation::E_INVALIDARG;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::core::{Result, s};

use super::create;

pub(super) struct Program {
    layout: Option<ID3D11InputLayout>,
    vs: ID3D11VertexShader,
    ps: ID3D11PixelShader,
}

impl Program {
    fn new(
        device: &ID3D11Device,
        vs: &[u8],
        ps: &[u8],
        elements: &[D3D11_INPUT_ELEMENT_DESC],
    ) -> Result<Self> {
        // SAFETY: Both slices hold build-time shader bytecode. Semantic strings are static.
        unsafe {
            let layout = if elements.is_empty() {
                None
            } else {
                Some(create(|out| {
                    device.CreateInputLayout(elements, vs, Some(out))
                })?)
            };
            Ok(Self {
                layout,
                vs: create(|out| device.CreateVertexShader(vs, None, Some(out)))?,
                ps: create(|out| device.CreatePixelShader(ps, None, Some(out)))?,
            })
        }
    }

    pub(super) fn bind(&self, context: &ID3D11DeviceContext) {
        // SAFETY: All stages and the input layout belong to the context's device.
        unsafe {
            context.IASetInputLayout(self.layout.as_ref());
            context.VSSetShader(&self.vs, None);
            context.PSSetShader(&self.ps, None);
        }
    }
}

fn layout<const N: usize>(
    formats: [DXGI_FORMAT; N],
    vertices: usize,
) -> [D3D11_INPUT_ELEMENT_DESC; N] {
    std::array::from_fn(|i| {
        let instance = i >= vertices;
        D3D11_INPUT_ELEMENT_DESC {
            SemanticName: s!("LOC"),
            SemanticIndex: i as u32,
            Format: formats[i],
            InputSlot: u32::from(instance && vertices != 0),
            AlignedByteOffset: D3D11_APPEND_ALIGNED_ELEMENT,
            InputSlotClass: if instance {
                D3D11_INPUT_PER_INSTANCE_DATA
            } else {
                D3D11_INPUT_PER_VERTEX_DATA
            },
            InstanceDataStepRate: u32::from(instance),
        }
    })
}

pub(super) struct Pipeline {
    pub mesh: Program,
    pub line: Program,
    pub grid: Program,
    pub raster: [ID3D11RasterizerState; 3],
    pub write_depth: ID3D11DepthStencilState,
    pub read_depth: ID3D11DepthStencilState,
    pub blend: ID3D11BlendState,
}

impl Pipeline {
    pub(super) fn new(device: &ID3D11Device) -> Result<Self> {
        let v3 = DXGI_FORMAT_R32G32B32_FLOAT;
        let v4 = DXGI_FORMAT_R32G32B32A32_FLOAT;
        let mesh = Program::new(
            device,
            include_bytes!(concat!(env!("OUT_DIR"), "/mesh.vs.cso")),
            include_bytes!(concat!(env!("OUT_DIR"), "/mesh.ps.cso")),
            &layout(
                [
                    v3,
                    v3,
                    DXGI_FORMAT_R32G32_FLOAT,
                    v3,
                    v4,
                    v4,
                    v4,
                    v4,
                    v3,
                    v3,
                    v3,
                    v4,
                    v4,
                ],
                4,
            ),
        )?;
        let line = Program::new(
            device,
            include_bytes!(concat!(env!("OUT_DIR"), "/line.vs.cso")),
            include_bytes!(concat!(env!("OUT_DIR"), "/line.ps.cso")),
            &layout([v3, v3, v4, v4, DXGI_FORMAT_R32_FLOAT], 0),
        )?;
        let grid = Program::new(
            device,
            include_bytes!(concat!(env!("OUT_DIR"), "/grid.vs.cso")),
            include_bytes!(concat!(env!("OUT_DIR"), "/grid.ps.cso")),
            &[],
        )?;
        let raster = |winding| {
            let desc = D3D11_RASTERIZER_DESC {
                FillMode: D3D11_FILL_SOLID,
                CullMode: if winding == Winding::DoubleSided {
                    D3D11_CULL_NONE
                } else {
                    D3D11_CULL_BACK
                },
                FrontCounterClockwise: (winding != Winding::Cw).into(),
                DepthClipEnable: true.into(),
                MultisampleEnable: true.into(),
                ..Default::default()
            };
            // SAFETY: The descriptor lives through the synchronous create call.
            unsafe { create(|out| device.CreateRasterizerState(&desc, Some(out))) }
        };
        let depth = |mask| {
            let desc = D3D11_DEPTH_STENCIL_DESC {
                DepthEnable: true.into(),
                DepthWriteMask: mask,
                DepthFunc: D3D11_COMPARISON_LESS_EQUAL,
                ..Default::default()
            };
            // SAFETY: Stencil is disabled and the descriptor contains no borrowed resources.
            unsafe { create(|out| device.CreateDepthStencilState(&desc, Some(out))) }
        };
        let mut blend = D3D11_BLEND_DESC::default();
        blend.RenderTarget[0] = D3D11_RENDER_TARGET_BLEND_DESC {
            BlendEnable: true.into(),
            SrcBlend: D3D11_BLEND_ONE,
            DestBlend: D3D11_BLEND_INV_SRC_ALPHA,
            BlendOp: D3D11_BLEND_OP_ADD,
            SrcBlendAlpha: D3D11_BLEND_ONE,
            DestBlendAlpha: D3D11_BLEND_INV_SRC_ALPHA,
            BlendOpAlpha: D3D11_BLEND_OP_ADD,
            RenderTargetWriteMask: D3D11_COLOR_WRITE_ENABLE_ALL.0 as u8,
        };
        Ok(Self {
            mesh,
            line,
            grid,
            raster: [
                raster(Winding::Ccw)?,
                raster(Winding::Cw)?,
                raster(Winding::DoubleSided)?,
            ],
            write_depth: depth(D3D11_DEPTH_WRITE_MASK_ALL)?,
            read_depth: depth(D3D11_DEPTH_WRITE_MASK_ZERO)?,
            // SAFETY: Only slot zero participates in this single-target pass.
            blend: unsafe { create(|out| device.CreateBlendState(&blend, Some(out)))? },
        })
    }
}

pub(super) struct Material {
    pub view: Option<ID3D11ShaderResourceView>,
    pub sampler: Option<ID3D11SamplerState>,
}

impl Material {
    pub(super) fn new(device: &ID3D11Device, asset: Option<&TextureAsset>) -> Result<Self> {
        let (width, height, pixels) = match asset {
            Some(a) => (a.width, a.height, a.rgba.as_slice()),
            None => (1, 1, &[255; 4][..]),
        };
        let pitch = width.checked_mul(4).ok_or(E_INVALIDARG)?;
        if u64::from(pitch) * u64::from(height) != pixels.len() as u64 {
            return Err(E_INVALIDARG.into());
        }
        let desc = D3D11_TEXTURE2D_DESC {
            Width: width,
            Height: height,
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
        let data = D3D11_SUBRESOURCE_DATA {
            pSysMem: pixels.as_ptr().cast(),
            SysMemPitch: pitch,
            ..Default::default()
        };
        let [u, v] = asset
            .map_or([Wrap::Repeat; 2], |a| a.wrap)
            .map(|mode| match mode {
                Wrap::ClampToEdge => D3D11_TEXTURE_ADDRESS_CLAMP,
                Wrap::MirroredRepeat => D3D11_TEXTURE_ADDRESS_MIRROR,
                Wrap::Repeat => D3D11_TEXTURE_ADDRESS_WRAP,
            });
        let sampler = D3D11_SAMPLER_DESC {
            Filter: match asset.map(|a| (a.linear_min, a.linear_mag)) {
                Some((true, true)) => D3D11_FILTER_MIN_MAG_LINEAR_MIP_POINT,
                Some((true, false)) => D3D11_FILTER_MIN_LINEAR_MAG_MIP_POINT,
                Some((false, true)) => D3D11_FILTER_MIN_POINT_MAG_LINEAR_MIP_POINT,
                _ => D3D11_FILTER_MIN_MAG_MIP_POINT,
            },
            AddressU: u,
            AddressV: v,
            AddressW: D3D11_TEXTURE_ADDRESS_CLAMP,
            MaxAnisotropy: 1,
            ComparisonFunc: D3D11_COMPARISON_NEVER,
            MaxLOD: f32::MAX,
            ..Default::default()
        };
        // SAFETY: One packed RGBA image covers the sole subresource. Creation copies it
        // synchronously, and the resulting view keeps the texture alive.
        unsafe {
            let texture = create(|out| device.CreateTexture2D(&desc, Some(&data), Some(out)))?;
            Ok(Self {
                view: Some(create(|out| {
                    device.CreateShaderResourceView(&texture, None, Some(out))
                })?),
                sampler: Some(create(|out| {
                    device.CreateSamplerState(&sampler, Some(out))
                })?),
            })
        }
    }
}
