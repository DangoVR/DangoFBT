mod pipeline;
#[cfg(test)]
mod tests;

use std::slice::from_ref;
use std::sync::{Arc, Mutex, Weak};

use dangofbt_viewport::assets::ViewportAssets;
use dangofbt_viewport::frame::{ViewportMemoryBudget, ViewportRenderPath, ViewportTargetSpec};
use dangofbt_viewport::scene_buffers::{
    Floor, Geometry, LINE_BUFFER_BYTES, LINE_INSTANCE_BYTES, MESH_INSTANCE_BYTES,
    MESH_VERTEX_BYTES, SceneBuffers, Winding, camera_uniform, imu_floor_bytes,
};
use windows::Win32::Foundation::{E_INVALIDARG, E_POINTER};
use windows::Win32::Graphics::Direct3D::D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::core::Result;

use self::pipeline::{Material, Pipeline};

const COLOR: DXGI_FORMAT = DXGI_FORMAT_B8G8R8A8_UNORM;
const DEPTH: DXGI_FORMAT = DXGI_FORMAT_D32_FLOAT;

fn create<T>(call: impl FnOnce(*mut Option<T>) -> Result<()>) -> Result<T> {
    let mut value = None;
    call(&mut value)?;
    value.ok_or_else(|| E_POINTER.into())
}

struct Target {
    size: [u32; 2],
    output: ID3D11Texture2D,
    msaa: Option<ID3D11Texture2D>,
    color: Option<ID3D11RenderTargetView>,
    depth: ID3D11DepthStencilView,
}

impl Target {
    fn new(device: &ID3D11Device, [width, height]: [u32; 2]) -> Result<Self> {
        let mut samples = ViewportMemoryBudget::default().sample_count_for(
            width,
            height,
            4,
            ViewportRenderPath::SharedOutput { slots: 3 },
        );
        if samples > 1 {
            for format in [COLOR, DEPTH] {
                // SAFETY: This query only reads device capabilities for the attachment format.
                if unsafe { device.CheckMultisampleQualityLevels(format, samples)? } == 0 {
                    samples = 1;
                    break;
                }
            }
        }
        let texture = |format, count, bind: D3D11_BIND_FLAG| {
            let desc = D3D11_TEXTURE2D_DESC {
                Width: width,
                Height: height,
                MipLevels: 1,
                ArraySize: 1,
                Format: format,
                SampleDesc: DXGI_SAMPLE_DESC {
                    Count: count,
                    Quality: 0,
                },
                Usage: D3D11_USAGE_DEFAULT,
                BindFlags: bind.0 as u32,
                ..Default::default()
            };
            // SAFETY: Attachments have no initial data and are cleared before drawing.
            unsafe { create(|out| device.CreateTexture2D(&desc, None, Some(out))) }
        };
        let output = texture(
            COLOR,
            1,
            D3D11_BIND_RENDER_TARGET | D3D11_BIND_SHADER_RESOURCE,
        )?;
        let msaa = (samples > 1)
            .then(|| texture(COLOR, samples, D3D11_BIND_RENDER_TARGET))
            .transpose()?;
        let depth = texture(DEPTH, samples, D3D11_BIND_DEPTH_STENCIL)?;
        // SAFETY: Default views cover one mip on same-device textures with matching samples.
        let (color, depth) = unsafe {
            let target = msaa.as_ref().unwrap_or(&output);
            (
                create(|out| device.CreateRenderTargetView(target, None, Some(out)))?,
                create(|out| device.CreateDepthStencilView(&depth, None, Some(out)))?,
            )
        };
        Ok(Self {
            size: [width, height],
            output,
            msaa,
            color: Some(color),
            depth,
        })
    }
}

fn buffer(
    device: &ID3D11Device,
    bind: D3D11_BIND_FLAG,
    size: usize,
    data: Option<&[u8]>,
) -> Result<ID3D11Buffer> {
    let desc = D3D11_BUFFER_DESC {
        ByteWidth: size.try_into().map_err(|_| E_INVALIDARG)?,
        Usage: if data.is_some() {
            D3D11_USAGE_IMMUTABLE
        } else {
            D3D11_USAGE_DEFAULT
        },
        BindFlags: bind.0 as u32,
        ..Default::default()
    };
    let data = data.map(|bytes| {
        assert_eq!(bytes.len(), size);
        D3D11_SUBRESOURCE_DATA {
            pSysMem: bytes.as_ptr().cast(),
            ..Default::default()
        }
    });
    // SAFETY: Initial data, if present, covers ByteWidth and lives through creation.
    unsafe {
        create(|out| device.CreateBuffer(&desc, data.as_ref().map(std::ptr::from_ref), Some(out)))
    }
}

fn upload(context: &ID3D11DeviceContext, buffer: &ID3D11Buffer, bytes: &[u8]) {
    if bytes.is_empty() {
        return;
    }
    let region = D3D11_BOX {
        right: bytes.len() as u32,
        bottom: 1,
        back: 1,
        ..Default::default()
    };
    // SAFETY: A byte-addressed box starting at zero limits the source read to this slice.
    unsafe { context.UpdateSubresource(buffer, 0, Some(&region), bytes.as_ptr().cast(), 0, 0) };
}

struct Shared {
    device: ID3D11Device,
    geometry: Geometry,
    pipeline: Pipeline,
    materials: Vec<Material>,
    vertices: ID3D11Buffer,
    indices: ID3D11Buffer,
    imu_grid: Option<ID3D11Buffer>,
    imu_segments: u32,
}

impl Shared {
    fn get(device: &ID3D11Device) -> std::result::Result<Arc<Self>, String> {
        static CACHE: Mutex<Weak<Shared>> = Mutex::new(Weak::new());
        let mut cache = CACHE.lock().unwrap();
        if let Some(shared) = cache.upgrade()
            && &shared.device == device
        {
            return Ok(shared);
        }
        let assets = ViewportAssets::load_bundled()?;
        let shared = Arc::new(Self::new(device, &assets).map_err(|e| e.to_string())?);
        *cache = Arc::downgrade(&shared);
        Ok(shared)
    }

    fn new(device: &ID3D11Device, assets: &ViewportAssets) -> Result<Self> {
        let mut materials = Vec::with_capacity(assets.textures.len() + 1);
        materials.push(Material::new(device, None)?);
        for asset in &assets.textures {
            materials.push(Material::new(device, Some(asset))?);
        }
        let (geometry, vertices, indices) = Geometry::pack(assets);
        let grid = imu_floor_bytes();
        let vertex =
            |bytes: &[u8]| buffer(device, D3D11_BIND_VERTEX_BUFFER, bytes.len(), Some(bytes));
        Ok(Self {
            device: device.clone(),
            geometry,
            vertices: vertex(&vertices)?,
            indices: buffer(
                device,
                D3D11_BIND_INDEX_BUFFER,
                indices.len(),
                Some(&indices),
            )?,
            imu_grid: Some(vertex(&grid)?),
            imu_segments: (grid.len() / LINE_INSTANCE_BYTES) as u32,
            pipeline: Pipeline::new(device)?,
            materials,
        })
    }
}

pub(super) struct Renderer {
    shared: Arc<Shared>,
    immediate: ID3D11DeviceContext,
    context: ID3D11DeviceContext,
    target: Option<Target>,
    uniforms: [Option<ID3D11Buffer>; 2],
    mesh: [Option<ID3D11Buffer>; 2],
    lines: Option<ID3D11Buffer>,
}

impl Renderer {
    pub(super) fn new(device: &ID3D11Device) -> std::result::Result<Self, String> {
        Self::for_view(Shared::get(device)?).map_err(|e| e.to_string())
    }

    fn for_view(shared: Arc<Shared>) -> Result<Self> {
        let device = &shared.device;
        // SAFETY: Record privately; the NSH immediate context is used only to submit with state restore.
        let (immediate, context) = unsafe {
            (
                device.GetImmediateContext()?,
                create(|out| device.CreateDeferredContext(0, Some(out)))?,
            )
        };
        let instances = shared.geometry.mesh_slots * MESH_INSTANCE_BYTES;
        Ok(Self {
            immediate,
            context,
            target: None,
            uniforms: [
                Some(buffer(
                    device,
                    D3D11_BIND_CONSTANT_BUFFER,
                    size_of::<[f32; 20]>(),
                    None,
                )?),
                Some(buffer(
                    device,
                    D3D11_BIND_CONSTANT_BUFFER,
                    size_of::<[f32; 4]>(),
                    None,
                )?),
            ],
            mesh: [
                Some(shared.vertices.clone()),
                Some(buffer(device, D3D11_BIND_VERTEX_BUFFER, instances, None)?),
            ],
            lines: Some(buffer(
                device,
                D3D11_BIND_VERTEX_BUFFER,
                LINE_BUFFER_BYTES,
                None,
            )?),
            shared,
        })
    }

    pub(super) fn geometry(&self) -> &Geometry {
        &self.shared.geometry
    }

    pub(super) fn render(
        &mut self,
        target: ViewportTargetSpec,
        buffers: &SceneBuffers,
        projection: [[f32; 4]; 4],
        floor: Floor,
    ) -> Result<ID3D11Texture2D> {
        let size = [target.width, target.height];
        if self.target.as_ref().is_none_or(|t| t.size != size) {
            self.target = None;
            self.target = Some(Target::new(&self.shared.device, size)?);
        }
        let output = self.target.as_ref().unwrap();
        let context = &self.context;
        let camera = camera_uniform(projection, target, floor);
        upload(context, self.mesh[1].as_ref().unwrap(), &buffers.mesh_bytes);
        upload(context, self.lines.as_ref().unwrap(), &buffers.line_bytes);
        // SAFETY: Both constant buffers receive their full, 16-byte-aligned payloads. All
        // bindings are owned by this renderer and recorded on its own deferred context.
        unsafe {
            context.UpdateSubresource(
                self.uniforms[0].as_ref().unwrap(),
                0,
                None,
                camera.as_ptr().cast(),
                0,
                0,
            );
            if let Floor::Radial([x, z]) = floor {
                let center = [x, z, 0.0, 0.0];
                context.UpdateSubresource(
                    self.uniforms[1].as_ref().unwrap(),
                    0,
                    None,
                    center.as_ptr().cast(),
                    0,
                    0,
                );
            }
            context.VSSetConstantBuffers(0, Some(&self.uniforms));
            context.PSSetConstantBuffers(0, Some(&self.uniforms));
            context.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
            context.OMSetRenderTargets(Some(from_ref(&output.color)), &output.depth);
            context.ClearRenderTargetView(output.color.as_ref().unwrap(), &[0.0; 4]);
            context.ClearDepthStencilView(&output.depth, D3D11_CLEAR_DEPTH.0, 1.0, 0);
            let viewport = D3D11_VIEWPORT {
                Width: target.width as f32,
                Height: target.height as f32,
                MaxDepth: 1.0,
                ..Default::default()
            };
            context.RSSetViewports(Some(&[viewport]));
            if !buffers.draws.is_empty() {
                self.draw_meshes(buffers, viewport);
            }
            context.OMSetBlendState(&self.shared.pipeline.blend, None, u32::MAX);
            context.OMSetDepthStencilState(&self.shared.pipeline.read_depth, 0);
            context.RSSetState(&self.shared.pipeline.raster[Winding::DoubleSided as usize]);
            match floor {
                Floor::None => {}
                Floor::Radial(_) => {
                    self.shared.pipeline.grid.bind(context);
                    context.Draw(6, 0);
                }
                Floor::Imu => self.draw_lines(&self.shared.imu_grid, self.shared.imu_segments),
            }
            if !buffers.line_bytes.is_empty() {
                self.draw_lines(
                    &self.lines,
                    (buffers.line_bytes.len() / LINE_INSTANCE_BYTES) as u32,
                );
            }
            if let Some(msaa) = &output.msaa {
                context.OMSetRenderTargets(None, None);
                context.ResolveSubresource(&output.output, 0, msaa, 0, COLOR);
            }
            let commands = create(|out| context.FinishCommandList(false, Some(out)))?;
            self.immediate.ExecuteCommandList(&commands, true);
        }
        Ok(output.output.clone())
    }

    fn draw_meshes(&self, buffers: &SceneBuffers, viewport: D3D11_VIEWPORT) {
        let geometry = self.geometry();
        let context = &self.context;
        self.shared.pipeline.mesh.bind(context);
        let strides = [MESH_VERTEX_BYTES as u32, MESH_INSTANCE_BYTES as u32];
        let mut winding = None;
        let mut material = None;
        // SAFETY: The two IA slots have matching stride and offset arrays. Geometry and
        // instance ranges come from the same scene packer as the uploaded bytes.
        unsafe {
            context.IASetVertexBuffers(
                0,
                2,
                Some(self.mesh.as_ptr()),
                Some(strides.as_ptr()),
                Some([0, 0].as_ptr()),
            );
            context.IASetIndexBuffer(&self.shared.indices, DXGI_FORMAT_R32_UINT, 0);
            context.OMSetDepthStencilState(&self.shared.pipeline.write_depth, 0);
            for (i, draw) in buffers.draws.iter().enumerate() {
                if buffers.first_mount == Some(i) {
                    context.RSSetViewports(Some(&[D3D11_VIEWPORT {
                        MaxDepth: 0.01,
                        ..viewport
                    }]));
                }
                if winding != Some(draw.winding) {
                    context.RSSetState(&self.shared.pipeline.raster[draw.winding as usize]);
                    winding = Some(draw.winding);
                }
                let primitive = &geometry.primitives[draw.primitive];
                if material != Some(primitive.material) {
                    let m = &self.shared.materials[primitive.material];
                    context.PSSetShaderResources(0, Some(from_ref(&m.view)));
                    context.PSSetSamplers(0, Some(from_ref(&m.sampler)));
                    material = Some(primitive.material);
                }
                context.DrawIndexedInstanced(
                    primitive.indices.len() as u32,
                    1,
                    primitive.indices.start,
                    0,
                    draw.instance,
                );
            }
            if buffers.first_mount.is_some() {
                context.RSSetViewports(Some(&[viewport]));
            }
        }
    }

    fn draw_lines(&self, lines: &Option<ID3D11Buffer>, count: u32) {
        self.shared.pipeline.line.bind(&self.context);
        // SAFETY: One instance stream; the vertex shader builds a quad from six vertex IDs.
        unsafe {
            self.context.IASetVertexBuffers(
                0,
                1,
                Some(lines),
                Some(&(LINE_INSTANCE_BYTES as u32)),
                Some(&0),
            );
            self.context.DrawInstanced(6, count, 0, 0);
        }
    }
}
