use windows::Win32::Graphics::Direct3D::{D3D_DRIVER_TYPE_UNKNOWN, D3D_DRIVER_TYPE_WARP};
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::Common::{DXGI_FORMAT_R8G8B8A8_UNORM, DXGI_SAMPLE_DESC};
use windows::Win32::Graphics::Dxgi::{CreateDXGIFactory1, IDXGIAdapter, IDXGIFactory1};

/// Create a D3D11 device and immediate context on the OpenVR output adapter.
pub fn create_d3d11_device(
    adapter_index: u32,
) -> Result<(ID3D11Device, ID3D11DeviceContext), String> {
    // SAFETY: The factory returns an owned adapter reference for the requested index.
    let adapter = unsafe {
        let factory: IDXGIFactory1 =
            CreateDXGIFactory1().map_err(|e| format!("create DXGI factory: {e}"))?;
        factory
            .EnumAdapters(adapter_index)
            .map_err(|e| format!("open SteamVR adapter {adapter_index}: {e}"))?
    };
    device_on(Some(&adapter))
        .map_err(|e| format!("create D3D11 device on adapter {adapter_index}: {e}"))
}

fn device_on(
    adapter: Option<&IDXGIAdapter>,
) -> Result<(ID3D11Device, ID3D11DeviceContext), String> {
    let driver = if adapter.is_some() {
        D3D_DRIVER_TYPE_UNKNOWN
    } else {
        D3D_DRIVER_TYPE_WARP
    };
    let mut device = None;
    let mut context = None;
    // SAFETY: An explicit adapter requires UNKNOWN; WARP requires a null adapter.
    unsafe {
        D3D11CreateDevice(
            adapter,
            driver,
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

pub(super) struct Uploader {
    device: ID3D11Device,
    context: ID3D11DeviceContext,
    desc: D3D11_TEXTURE2D_DESC,
    frames: [Option<ID3D11Texture2D>; 3],
}

impl Uploader {
    pub(super) fn new(
        (device, context): (ID3D11Device, ID3D11DeviceContext),
        [width, height]: [u32; 2],
    ) -> Self {
        Self {
            device,
            context,
            desc: D3D11_TEXTURE2D_DESC {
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
            },
            frames: [None, None, None],
        }
    }

    pub(super) fn in_use(&self, submitted: [Option<&ID3D11Texture2D>; 2]) -> bool {
        self.frames
            .iter()
            .flatten()
            .any(|frame| submitted.contains(&Some(frame)))
    }

    /// # Safety
    /// `rgba` must contain one complete, tightly packed frame at the configured size.
    pub(super) unsafe fn upload(
        &mut self,
        rgba: &[u8],
        submitted: [Option<&ID3D11Texture2D>; 2],
    ) -> Result<ID3D11Texture2D, String> {
        // A dashboard tab can retain its last frame through many floating panel updates.
        self.frames.rotate_left(1);
        let slot = self
            .frames
            .iter_mut()
            .find(|slot| slot.is_none() || !submitted.contains(&slot.as_ref()))
            .expect("two overlay handles cannot hold all three textures");
        if slot.is_none() {
            // SAFETY: The descriptor and output slot live through the call.
            unsafe { self.device.CreateTexture2D(&self.desc, None, Some(slot)) }
                .map_err(|e| format!("create OpenVR RGBA texture: {e}"))?;
        }
        let texture = slot.as_ref().ok_or("D3D11 returned no RGBA texture")?;
        // SAFETY: UpdateSubresource copies the full validated slice before returning.
        unsafe {
            self.context.UpdateSubresource(
                texture,
                0,
                None,
                rgba.as_ptr().cast(),
                self.desc.Width * 4,
                0,
            );
            self.context.Flush();
        }
        Ok(texture.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn readback(uploader: &Uploader, texture: &ID3D11Texture2D) -> [u8; 24] {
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
            uploader
                .device
                .CreateTexture2D(&desc, None, Some(&mut staging))
                .unwrap();
            let staging = staging.unwrap();
            uploader.context.CopyResource(&staging, texture);
            uploader
                .context
                .Map(&staging, 0, D3D11_MAP_READ, 0, Some(&mut mapped))
                .unwrap();
            for (y, row) in bytes.as_chunks_mut::<12>().0.iter_mut().enumerate() {
                let start = mapped.pData.cast::<u8>().add(y * mapped.RowPitch as usize);
                row.copy_from_slice(std::slice::from_raw_parts(start, 12));
            }
            uploader.context.Unmap(&staging, 0);
        }
        bytes
    }

    #[test]
    fn rgba_round_trip_keeps_both_submitted_images_intact() {
        let device = create_d3d11_device(0).or_else(|_| device_on(None)).unwrap();
        let mut uploader = Uploader::new(device, [3, 2]);
        let mut pixels = [
            0, 0, 0, 0, 64, 12, 3, 96, 0, 0, 255, 255, 9, 2, 5, 17, 0, 255, 0, 255, 250, 50, 100,
            255,
        ];
        // SAFETY: Each input is exactly two rows of three RGBA8 pixels.
        unsafe {
            let tab = uploader.upload(&pixels, [None, None]).unwrap();
            let original = pixels;
            let mut panel = None;
            let mut previous = pixels;
            for red in 1..=8 {
                pixels[4] = red;
                let next = uploader
                    .upload(&pixels, [panel.as_ref(), Some(&tab)])
                    .unwrap();
                assert_eq!(readback(&uploader, &next), pixels);
                if let Some(old) = &panel {
                    assert_eq!(readback(&uploader, old), previous);
                }
                panel = Some(next);
                previous = pixels;
            }
            assert_eq!(readback(&uploader, &tab), original);
            assert!(uploader.in_use([None, Some(&tab)]));
            assert!(uploader.in_use([panel.as_ref(), None]));
            let device = (uploader.device.clone(), uploader.context.clone());
            let mut other = Uploader::new(device, [3, 2]);
            let mirror = other.upload(&pixels, [None, None]).unwrap();
            assert!(!uploader.in_use([None, Some(&mirror)]));
        }
    }
}
