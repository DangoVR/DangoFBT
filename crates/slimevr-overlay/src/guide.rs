use slimevr_overlay::Motion;
use slimevr_viewport::camera::{GuideView, OrbitCamera};
use slimevr_viewport::guide::{GuideMotion, HEIGHT_M};
use slimevr_viewport::skeleton_scene::{RigidPartInstance, build_skeleton_instances_into};
use windows::Win32::Graphics::Direct3D::{
    D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST, Fxc::D3DCompile, ID3DBlob,
};
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::core::{PCSTR, s};

mod body;
#[cfg(test)]
mod tests;

#[repr(C)]
#[derive(Default, Clone, Copy)]
struct Part {
    model: [[f32; 4]; 4],
    normals: [[f32; 4]; 3],
    base: [f32; 4],
    emissive: [f32; 4],
}

#[repr(C)]
struct Frame {
    view_projection: [[f32; 4]; 4],
    parts: [Part; 61],
}

pub(super) struct Guide {
    vertex: ID3D11VertexShader,
    pixel: ID3D11PixelShader,
    layout: ID3D11InputLayout,
    body: body::Body,
    constants: Option<ID3D11Buffer>,
    instances: Vec<RigidPartInstance>,
    frame: Frame,
    depth: Option<ID3D11DepthStencilView>,
    targets: Vec<(ID3D11Texture2D, Option<ID3D11RenderTargetView>)>,
}

impl Guide {
    pub(super) fn new(device: &ID3D11Device) -> Result<Self, String> {
        let vs = compile(s!("vs_main"), s!("vs_5_0"))?;
        let ps = compile(s!("ps_main"), s!("ps_5_0"))?;
        let attribute = |name, format, offset| D3D11_INPUT_ELEMENT_DESC {
            SemanticName: name,
            Format: format,
            AlignedByteOffset: offset,
            ..Default::default()
        };
        let attributes = [
            attribute(s!("POSITION"), DXGI_FORMAT_R32G32B32A32_FLOAT, 0),
            attribute(s!("NORMAL"), DXGI_FORMAT_R32G32B32_FLOAT, 16),
            attribute(s!("TEXCOORD"), DXGI_FORMAT_R32G32_FLOAT, 28),
        ];
        let constants = D3D11_BUFFER_DESC {
            ByteWidth: size_of::<Frame>() as u32,
            BindFlags: D3D11_BIND_CONSTANT_BUFFER.0 as u32,
            ..Default::default()
        };
        let mut instances = Vec::new();
        build_skeleton_instances_into(&GuideMotion::Stand.sample(0.0), HEIGHT_M, &mut instances);
        let frame = Frame {
            view_projection: OrbitCamera::new_guide(GuideView::ThreeQuarter)
                .view_projection_matrix(1.0),
            parts: [Part::default(); 61],
        };
        if frame.parts.len() != instances.len() {
            return Err("guide shader and skeleton have different bone counts".into());
        }
        let body = body::Body::load(device, &instances)?;
        // SAFETY: The compiler blobs, input descriptors and COM outputs live through creation.
        unsafe {
            Ok(Self {
                vertex: create("vertex shader", |out| {
                    device.CreateVertexShader(bytes(&vs), None, Some(out))
                })?,
                pixel: create("pixel shader", |out| {
                    device.CreatePixelShader(bytes(&ps), None, Some(out))
                })?,
                layout: create("input layout", |out| {
                    device.CreateInputLayout(&attributes, bytes(&vs), Some(out))
                })?,
                constants: Some(create("pose buffer", |out| {
                    device.CreateBuffer(&constants, None, Some(out))
                })?),
                body,
                instances,
                frame,
                depth: None,
                targets: Vec::new(),
            })
        }
    }

    pub(super) fn draw(
        &mut self,
        context: &ID3D11DeviceContext,
        target: &ID3D11Texture2D,
        motion: Motion,
        phase: f32,
    ) -> Result<(), String> {
        let motion = match motion {
            Motion::Stand => GuideMotion::Stand,
            Motion::Step => GuideMotion::Step,
            Motion::Bend => GuideMotion::Bend,
            Motion::ReachLeft => GuideMotion::ReachLeft,
            Motion::ReachRight => GuideMotion::ReachRight,
            Motion::Heels => GuideMotion::Heels,
            Motion::Arms => GuideMotion::Arms,
            Motion::Lean => GuideMotion::Lean,
        };
        build_skeleton_instances_into(&motion.sample(phase), HEIGHT_M, &mut self.instances);
        for (dst, src) in self.frame.parts.iter_mut().zip(&self.instances) {
            *dst = Part {
                model: src.model_matrix,
                normals: src.normal_matrix().map(|[x, y, z]| [x, y, z, 0.0]),
                base: src.base_rgba,
                emissive: src.emissive_rgba,
            };
        }
        let viewport = D3D11_VIEWPORT {
            TopLeftX: -136.0,
            TopLeftY: 36.0,
            Width: 720.0,
            Height: 720.0,
            MinDepth: 0.0,
            MaxDepth: 1.0,
        };
        // SAFETY: All rotating panel textures belong to this context's device and have the same size.
        // Frame is the exact size of the constant buffer, with each matrix column padded to 16 bytes.
        unsafe {
            let view = match self
                .targets
                .iter()
                .position(|(texture, _)| texture == target)
            {
                Some(index) => &self.targets[index].1,
                None => {
                    let device = target.GetDevice().map_err(|e| e.to_string())?;
                    if self.depth.is_none() {
                        let mut desc = D3D11_TEXTURE2D_DESC::default();
                        target.GetDesc(&mut desc);
                        desc.Format = DXGI_FORMAT_D16_UNORM;
                        desc.BindFlags = D3D11_BIND_DEPTH_STENCIL.0 as u32;
                        let depth = create("depth texture", |out| {
                            device.CreateTexture2D(&desc, None, Some(out))
                        })?;
                        self.depth = Some(create("depth view", |out| {
                            device.CreateDepthStencilView(&depth, None, Some(out))
                        })?);
                    }
                    let view = create("panel view", |out| {
                        device.CreateRenderTargetView(target, None, Some(out))
                    })?;
                    self.targets.push((target.clone(), Some(view)));
                    &self.targets.last().unwrap().1
                }
            };
            let depth = self.depth.as_ref().unwrap();
            context.ClearDepthStencilView(depth, D3D11_CLEAR_DEPTH.0, 1.0, 0);
            context.OMSetRenderTargets(Some(std::slice::from_ref(view)), depth);
            context.RSSetViewports(Some(&[viewport]));
            context.IASetInputLayout(&self.layout);
            context.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
            context.UpdateSubresource(
                self.constants.as_ref().unwrap(),
                0,
                None,
                std::ptr::from_ref(&self.frame).cast(),
                0,
                0,
            );
            context.VSSetConstantBuffers(0, Some(std::slice::from_ref(&self.constants)));
            context.VSSetShader(&self.vertex, None);
            context.PSSetShader(&self.pixel, None);
            self.body.draw(context);
            context.OMSetRenderTargets(None, None);
        }
        Ok(())
    }
}

fn create<T>(
    name: &str,
    f: impl FnOnce(&mut Option<T>) -> windows::core::Result<()>,
) -> Result<T, String> {
    let mut output = None;
    f(&mut output).map_err(|e| format!("create guide {name}: {e}"))?;
    output.ok_or_else(|| format!("D3D11 returned no guide {name}"))
}

fn compile(entry: PCSTR, profile: PCSTR) -> Result<ID3DBlob, String> {
    let source = include_bytes!("guide/body.hlsl");
    let mut errors = None;
    // SAFETY: The source length excludes no bytes, and both names are static NUL-terminated strings.
    create("shader bytecode", |out| unsafe {
        D3DCompile(
            source.as_ptr().cast(),
            source.len(),
            PCSTR::null(),
            None,
            None,
            entry,
            profile,
            0,
            0,
            out,
            Some(&mut errors),
        )
    })
    .map_err(|message| match errors {
        Some(blob) => format!("{message}: {}", String::from_utf8_lossy(bytes(&blob))),
        None => message,
    })
}

fn bytes(blob: &ID3DBlob) -> &[u8] {
    // SAFETY: The compiler's output buffer is immutable for the lifetime of the blob.
    unsafe { std::slice::from_raw_parts(blob.GetBufferPointer().cast(), blob.GetBufferSize()) }
}
