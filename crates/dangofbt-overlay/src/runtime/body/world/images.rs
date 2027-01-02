use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::Common::{DXGI_FORMAT_R8G8B8A8_UNORM, DXGI_SAMPLE_DESC};
use windows::Win32::Graphics::Dxgi::IDXGIDevice3;
use windows::core::Interface;

use super::{WorldTexture, artwork};

pub(super) struct WorldImages {
    images: Vec<(&'static WorldTexture, ID3D11Texture2D)>,
    tape_label: Option<(i32, ID3D11Texture2D)>,
    context: ID3D11DeviceContext,
    device: ID3D11Device,
}

impl Drop for WorldImages {
    fn drop(&mut self) {
        self.images.clear();
        self.tape_label = None;
        // SAFETY: Only this standing overlay cache uses this context; flush deferred
        // texture destruction and trim DXGI memory before releasing the device.
        unsafe {
            self.context.ClearState();
            self.context.Flush();
        }
        if let Ok(dxgi) = self.device.cast::<IDXGIDevice3>() {
            // SAFETY: Context is cleared and flushed with no active textures bound.
            unsafe { dxgi.Trim() };
        }
    }
}

impl WorldImages {
    pub(super) fn new(device: ID3D11Device, context: ID3D11DeviceContext) -> Self {
        Self {
            images: Vec::new(),
            tape_label: None,
            context,
            device,
        }
    }

    /// Updates a single reusable D3D11 texture for the dynamic VR tape label in place.
    pub(super) fn get_tape_label(&mut self, mm: i32) -> Result<&ID3D11Texture2D, String> {
        if self.tape_label.as_ref().is_some_and(|(c, _)| *c == mm) {
            return Ok(&self.tape_label.as_ref().expect("cached tape label").1);
        }
        let img = artwork::tape_label(mm);
        let bytes = img
            .width
            .checked_mul(img.height)
            .and_then(|n| n.checked_mul(4));
        if img.rgba.is_empty() || bytes.map(|n| n as usize) != Some(img.rgba.len()) {
            return Err("invalid standing overlay tape label texture".into());
        }
        if let Some((cached, texture)) = self.tape_label.as_mut() {
            // SAFETY: `texture` has exact TAPE_LABEL_WIDTH x TAPE_LABEL_HEIGHT RGBA8 dimensions
            // and `img.rgba` holds tightly packed rows matching `img.width * 4`.
            // Flush commits the copy before OpenVR samples the texture on its own device.
            unsafe {
                self.context.UpdateSubresource(
                    &*texture,
                    0,
                    None,
                    img.rgba.as_ptr().cast(),
                    img.width * 4,
                    0,
                );
                self.context.Flush();
            }
            *cached = mm;
        } else {
            let desc = rgba_desc([img.width, img.height]);
            let pixels = D3D11_SUBRESOURCE_DATA {
                pSysMem: img.rgba.as_ptr().cast(),
                SysMemPitch: img.width * 4,
                SysMemSlicePitch: 0,
            };
            let mut texture = None;
            // SAFETY: CreateTexture2D copies the validated RGBA buffer into one mip level.
            unsafe {
                self.device
                    .CreateTexture2D(&desc, Some(&pixels), Some(&mut texture))
            }
            .map_err(|e| format!("create standing overlay tape label texture: {e}"))?;
            let texture = texture.ok_or("D3D11 returned no standing tape label texture")?;
            self.tape_label = Some((mm, texture));
        }
        Ok(&self.tape_label.as_ref().expect("tape label present").1)
    }

    /// # Safety
    /// The image must contain exactly width × height tightly packed RGBA pixels.
    pub(super) unsafe fn get(
        &mut self,
        image: &'static WorldTexture,
    ) -> Result<&ID3D11Texture2D, String> {
        if let Some(i) = self
            .images
            .iter()
            .position(|(src, _)| std::ptr::eq(*src, image))
        {
            return Ok(&self.images[i].1);
        }
        let desc = rgba_desc([image.width, image.height]);
        let pixels = D3D11_SUBRESOURCE_DATA {
            pSysMem: image.rgba.as_ptr().cast(),
            SysMemPitch: image.width * 4,
            SysMemSlicePitch: 0,
        };
        let mut texture = None;
        // SAFETY: CreateTexture2D copies the validated image into one mip level.
        unsafe {
            self.device
                .CreateTexture2D(&desc, Some(&pixels), Some(&mut texture))
        }
        .map_err(|e| format!("create standing overlay texture: {e}"))?;
        self.images
            .push((image, texture.ok_or("D3D11 returned no standing texture")?));
        Ok(&self.images.last().unwrap().1)
    }
}

fn rgba_desc([width, height]: [u32; 2]) -> D3D11_TEXTURE2D_DESC {
    D3D11_TEXTURE2D_DESC {
        Width: width,
        Height: height,
        MipLevels: 1,
        ArraySize: 1,
        Format: DXGI_FORMAT_R8G8B8A8_UNORM,
        SampleDesc: DXGI_SAMPLE_DESC {
            Count: 1,
            Quality: 0,
        },
        Usage: D3D11_USAGE_DEFAULT,
        BindFlags: D3D11_BIND_SHADER_RESOURCE.0 as u32,
        ..Default::default()
    }
}

#[cfg(test)]
mod tests {
    use openvr_overlay::create_d3d11_device;
    use windows::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE_WARP;
    use windows::Win32::Graphics::Dxgi::IDXGIAdapter;

    use super::*;

    fn warp_device() -> Result<(ID3D11Device, ID3D11DeviceContext), String> {
        let mut device = None;
        let mut context = None;
        // SAFETY: WARP requires a null adapter. Both COM output slots are writable.
        unsafe {
            D3D11CreateDevice(
                None::<&IDXGIAdapter>,
                D3D_DRIVER_TYPE_WARP,
                Default::default(),
                D3D11_CREATE_DEVICE_BGRA_SUPPORT,
                None,
                D3D11_SDK_VERSION,
                Some(&mut device),
                None,
                Some(&mut context),
            )
        }
        .map_err(|e| e.to_string())?;
        Ok((
            device.ok_or("D3D11 returned no device")?,
            context.ok_or("D3D11 returned no immediate context")?,
        ))
    }

    fn readback(
        device: &ID3D11Device,
        context: &ID3D11DeviceContext,
        texture: &ID3D11Texture2D,
    ) -> [u8; 24] {
        let mut desc = D3D11_TEXTURE2D_DESC::default();
        // SAFETY: The output descriptor is writable for the duration of GetDesc.
        unsafe { texture.GetDesc(&mut desc) };
        assert_eq!(desc.Format, DXGI_FORMAT_R8G8B8A8_UNORM);
        assert_eq!([desc.Width, desc.Height], [3, 2]);
        desc.Usage = D3D11_USAGE_STAGING;
        desc.BindFlags = 0;
        desc.CPUAccessFlags = D3D11_CPU_ACCESS_READ.0 as u32;
        let mut staging = None;
        let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
        let mut bytes = [0; 24];
        // SAFETY: Staging matches the source. Copy only the active bytes before Unmap.
        unsafe {
            device
                .CreateTexture2D(&desc, None, Some(&mut staging))
                .unwrap();
            let staging = staging.unwrap();
            context.CopyResource(&staging, texture);
            context
                .Map(&staging, 0, D3D11_MAP_READ, 0, Some(&mut mapped))
                .unwrap();
            for (y, row) in bytes.as_chunks_mut::<12>().0.iter_mut().enumerate() {
                let start = mapped.pData.cast::<u8>().add(y * mapped.RowPitch as usize);
                row.copy_from_slice(std::slice::from_raw_parts(start, 12));
            }
            context.Unmap(&staging, 0);
        }
        bytes
    }

    #[test]
    fn standing_layers_share_artwork_without_overwriting_equal_sized_markers() {
        use std::sync::LazyLock;

        static LEFT: LazyLock<WorldTexture> = LazyLock::new(|| WorldTexture {
            width: 3,
            height: 2,
            rgba: (0..24).collect(),
        });
        static RIGHT: LazyLock<WorldTexture> = LazyLock::new(|| WorldTexture {
            width: 3,
            height: 2,
            rgba: (0..24).rev().collect(),
        });
        for _ in 0..12 {
            let (device, context) = create_d3d11_device(0).or_else(|_| warp_device()).unwrap();
            let mut images = WorldImages::new(device, context.clone());
            // SAFETY: Each static marker is a complete 3 × 2 RGBA image.
            unsafe {
                let left = images.get(&LEFT).unwrap().clone();
                let right = images.get(&RIGHT).unwrap().clone();
                for _ in 0..12 {
                    assert_eq!(images.get(&LEFT).unwrap(), &left);
                    assert_eq!(images.get(&RIGHT).unwrap(), &right);
                }
                assert_eq!(
                    readback(&images.device, &context, &left).as_slice(),
                    LEFT.rgba
                );
                assert_eq!(
                    readback(&images.device, &context, &right).as_slice(),
                    RIGHT.rgba
                );
            }
        }
    }

    #[test]
    fn tape_label_reuses_one_d3d11_texture_and_updates_in_place() {
        let (device, context) = create_d3d11_device(0).or_else(|_| warp_device()).unwrap();
        let mut images = WorldImages::new(device, context);
        let first = images.get_tape_label(380).unwrap().clone();
        assert_eq!(images.get_tape_label(380).unwrap(), &first);
        let updated = images.get_tape_label(425).unwrap().clone();
        assert_eq!(updated, first);
    }
}
