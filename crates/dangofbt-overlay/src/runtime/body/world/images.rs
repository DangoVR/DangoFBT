use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::Common::{DXGI_FORMAT_R8G8B8A8_UNORM, DXGI_SAMPLE_DESC};

use super::WorldTexture;

pub(super) struct WorldImages {
    device: ID3D11Device,
    images: Vec<(&'static WorldTexture, ID3D11Texture2D)>,
}

impl WorldImages {
    pub(super) fn new(device: ID3D11Device) -> Self {
        Self {
            device,
            images: Vec::new(),
        }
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
            let mut images = WorldImages::new(device);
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
}
