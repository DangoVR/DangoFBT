use std::mem::size_of;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use windows::Foundation::TypedEventHandler;
use windows::Graphics::Capture::{
    Direct3D11CaptureFramePool, GraphicsCaptureItem, GraphicsCaptureSession,
};
use windows::Graphics::DirectX::{Direct3D11::IDirect3DDevice, DirectXPixelFormat};
use windows::Graphics::SizeInt32;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE_HARDWARE;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dwm::{
    DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS, DwmGetWindowAttribute,
};
use windows::Win32::Graphics::Dxgi::Common::{DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_SAMPLE_DESC};
use windows::Win32::Graphics::Dxgi::IDXGIDevice;
use windows::Win32::Graphics::Gdi::ClientToScreen;
use windows::Win32::System::Diagnostics::ToolHelp::*;
use windows::Win32::System::Threading::*;
use windows::Win32::System::WinRT::Direct3D11::{
    CreateDirect3D11DeviceFromDXGIDevice, IDirect3DDxgiInterfaceAccess,
};
use windows::Win32::System::WinRT::Graphics::Capture::IGraphicsCaptureItemInterop;
use windows::Win32::System::WinRT::{
    RO_INIT_MULTITHREADED, RO_INIT_SINGLETHREADED, RoInitialize, RoUninitialize,
};
use windows::Win32::UI::Controls::WM_MOUSELEAVE;
use windows::Win32::UI::HiDpi::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{Error, Interface, PWSTR, Result as WinResult, factory, w};

use super::Frame;

const FORMAT: DirectXPixelFormat = DirectXPixelFormat::B8G8R8A8UIntNormalized;

struct Handle(HANDLE);

impl Drop for Handle {
    fn drop(&mut self) {
        // SAFETY: Only owned snapshot and process handles enter this wrapper.
        unsafe {
            let _ = CloseHandle(self.0);
        }
    }
}

fn parent_pid() -> WinResult<u32> {
    let mut entry = PROCESSENTRY32W {
        dwSize: size_of::<PROCESSENTRY32W>() as u32,
        ..Default::default()
    };
    // SAFETY: The sized output and snapshot remain live throughout enumeration.
    unsafe {
        let snapshot = Handle(CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0)?);
        Process32FirstW(snapshot.0, &mut entry)?;
        while entry.th32ProcessID != std::process::id() {
            Process32NextW(snapshot.0, &mut entry)?;
        }
    }
    Ok(entry.th32ParentProcessID)
}

fn image(process: HANDLE) -> WinResult<Vec<u16>> {
    let mut path = vec![0; 32768];
    let mut len = path.len() as u32;
    // SAFETY: The length counts writable UTF-16 code units, not bytes.
    unsafe {
        QueryFullProcessImageNameW(
            process,
            PROCESS_NAME_WIN32,
            PWSTR(path.as_mut_ptr()),
            &mut len,
        )?
    };
    path.truncate(len as usize);
    Ok(path)
}

fn created(process: HANDLE) -> WinResult<u64> {
    let mut times = [FILETIME::default(); 4];
    let [start, exit, kernel, user] = &mut times;
    // SAFETY: Four distinct FILETIME outputs and a queryable process handle.
    unsafe { GetProcessTimes(process, start, exit, kernel, user)? };
    Ok((u64::from(start.dwHighDateTime) << 32) | u64::from(start.dwLowDateTime))
}

struct Target {
    process: Handle,
    pid: u32,
    hwnd: HWND,
}

impl Target {
    fn find(pid: u32) -> WinResult<Self> {
        // SAFETY: FindWindowExW searches top-level windows using static terminated strings.
        unsafe {
            let process = Handle(OpenProcess(
                PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SYNCHRONIZE,
                false,
                pid,
            )?);
            let mut after = None;
            loop {
                let hwnd = FindWindowExW(None, after, w!("NshWindow"), w!("DangoFBT"))?;
                let mut owner = 0;
                GetWindowThreadProcessId(hwnd, Some(&mut owner));
                if owner == pid && GetWindow(hwnd, GW_OWNER).is_err() {
                    return Ok(Self { process, pid, hwnd });
                }
                after = Some(hwnd);
            }
        }
    }

    fn parent(pid: u32) -> WinResult<Self> {
        if pid != parent_pid()? {
            return Err(Error::new(
                E_ACCESSDENIED,
                "Desktop PID is not the overlay parent",
            ));
        }
        let target = Self::find(pid)?;
        // SAFETY: This pseudo-handle is valid throughout the helper's lifetime.
        let helper = unsafe { GetCurrentProcess() };
        // A process started after us cannot be our parent even if its PID was reused.
        if created(target.process.0)? > created(helper)?
            || image(target.process.0)? != image(helper)?
        {
            return Err(Error::new(E_ACCESSDENIED, "Desktop process changed"));
        }
        Ok(target)
    }

    fn owns_window(&self) -> bool {
        let mut pid = 0;
        // SAFETY: Both calls accept stale HWNDs or exited processes and report failure.
        unsafe {
            GetWindowThreadProcessId(self.hwnd, Some(&mut pid));
            pid == self.pid && WaitForSingleObject(self.process.0, 0) == WAIT_TIMEOUT
        }
    }

    fn visible(&self) -> WinResult<()> {
        let mut cloaked = 0u32;
        // SAFETY: DWMWA_CLOAKED writes one DWORD. No window data is dereferenced locally.
        unsafe {
            if self.owns_window()
                && IsWindowVisible(self.hwnd).as_bool()
                && !IsIconic(self.hwnd).as_bool()
            {
                DwmGetWindowAttribute(
                    self.hwnd,
                    DWMWA_CLOAKED,
                    (&raw mut cloaked).cast(),
                    size_of::<u32>() as u32,
                )?;
                if cloaked == 0 {
                    return Ok(());
                }
            }
        }
        Err(Error::new(E_FAIL, "DangoFBT window is unavailable"))
    }
}

struct Apartment;

impl Drop for Apartment {
    fn drop(&mut self) {
        // SAFETY: Window is thread-bound by its HWND and releases WinRT objects first.
        unsafe { RoUninitialize() };
    }
}

struct PhysicalPixels(DPI_AWARENESS_CONTEXT);

impl PhysicalPixels {
    fn enter() -> WinResult<Self> {
        // SAFETY: A thread-local change, restored on every exit from the calling scope.
        let old =
            unsafe { SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
        if old.0.is_null() {
            return Err(Error::from_thread());
        }
        Ok(Self(old))
    }
}

impl Drop for PhysicalPixels {
    fn drop(&mut self) {
        // SAFETY: This is the previous context returned on this thread.
        unsafe { SetThreadDpiAwarenessContext(self.0) };
    }
}

struct Client {
    offset: [i32; 2],
    size: [u32; 2],
    region: D3D11_BOX,
}

impl Client {
    fn measure(hwnd: HWND, frame: SizeInt32) -> WinResult<Self> {
        let _dpi = PhysicalPixels::enter()?;
        let mut bounds = RECT::default();
        let mut client = RECT::default();
        let mut origin = POINT::default();
        // SAFETY: All output buffers match their Win32 types and remain live for the calls.
        unsafe {
            GetClientRect(hwnd, &mut client)?;
            ClientToScreen(hwnd, &mut origin).ok()?;
            DwmGetWindowAttribute(
                hwnd,
                DWMWA_EXTENDED_FRAME_BOUNDS,
                (&raw mut bounds).cast(),
                size_of::<RECT>() as u32,
            )?;
            if bounds.right - bounds.left != frame.Width
                || bounds.bottom - bounds.top != frame.Height
            {
                GetWindowRect(hwnd, &mut bounds)?;
            }
        }
        let x = origin.x - bounds.left;
        let y = origin.y - bounds.top;
        // A maximized client can extend behind the invisible resize border.
        let left = x.max(0);
        let top = y.max(0);
        let right = (x + client.right).min(frame.Width);
        let bottom = (y + client.bottom).min(frame.Height);
        if right <= left || bottom <= top {
            return Err(Error::new(E_FAIL, "Empty desktop client area"));
        }
        Ok(Self {
            offset: [left - x, top - y],
            size: [(right - left) as u32, (bottom - top) as u32],
            region: D3D11_BOX {
                left: left as u32,
                top: top as u32,
                right: right as u32,
                bottom: bottom as u32,
                front: 0,
                back: 1,
            },
        })
    }

    fn point(&self, [x, y]: [f32; 2]) -> POINT {
        let pixel = |t: f32, n: u32| ((t * n as f32) as u32).min(n - 1) as i32;
        POINT {
            x: self.offset[0] + pixel(x, self.size[0]),
            y: self.offset[1] + pixel(y, self.size[1]),
        }
    }
}

pub(super) struct Window {
    target: Target,
    session: GraphicsCaptureSession,
    pool: Direct3D11CaptureFramePool,
    pool_size: SizeInt32,
    item: GraphicsCaptureItem,
    closed: Arc<AtomicBool>,
    token: i64,
    device: ID3D11Device,
    context: ID3D11DeviceContext,
    capture_device: IDirect3DDevice,
    staging: Option<ID3D11Texture2D>,
    client: Option<Client>,
    rgba: Vec<u8>,
    down: bool,
    hovering: bool,
    _apartment: Apartment,
}

impl Window {
    pub(super) fn open(pid: u32) -> Result<Self, String> {
        Target::parent(pid)
            .and_then(Self::start)
            .map_err(|e| e.to_string())
    }

    fn start(target: Target) -> WinResult<Self> {
        target.visible()?;
        // SAFETY: Match an existing STA if present; one successful init owns one uninit.
        unsafe {
            match RoInitialize(RO_INIT_MULTITHREADED) {
                Err(e) if e.code() == RPC_E_CHANGED_MODE => RoInitialize(RO_INIT_SINGLETHREADED)?,
                other => other?,
            }
        }
        let apartment = Apartment;
        if !GraphicsCaptureSession::IsSupported()? {
            return Err(Error::new(
                E_NOTIMPL,
                "Windows Graphics Capture is unavailable",
            ));
        }
        let interop = factory::<GraphicsCaptureItem, IGraphicsCaptureItemInterop>()?;
        let mut device = None;
        let mut context = None;
        // SAFETY: The item is bound to the validated HWND. Device outputs are owned COM references.
        let item: GraphicsCaptureItem = unsafe {
            D3D11CreateDevice(
                None,
                D3D_DRIVER_TYPE_HARDWARE,
                Default::default(),
                D3D11_CREATE_DEVICE_BGRA_SUPPORT,
                None,
                D3D11_SDK_VERSION,
                Some(&mut device),
                None,
                Some(&mut context),
            )?;
            interop.CreateForWindow(target.hwnd)?
        };
        target.visible()?;
        let device = device.ok_or(E_POINTER)?;
        let context = context.ok_or(E_POINTER)?;
        let dxgi: IDXGIDevice = device.cast()?;
        // SAFETY: The DXGI interface belongs to the live BGRA-capable capture device.
        let capture_device: IDirect3DDevice =
            unsafe { CreateDirect3D11DeviceFromDXGIDevice(&dxgi)? }.cast()?;
        let pool_size = item.Size()?;
        let pool =
            Direct3D11CaptureFramePool::CreateFreeThreaded(&capture_device, FORMAT, 2, pool_size)?;
        let session = pool.CreateCaptureSession(&item)?;
        let _ = session.SetIsCursorCaptureEnabled(false);
        let closed = Arc::new(AtomicBool::new(false));
        let notify = Arc::clone(&closed);
        let token = item.Closed(&TypedEventHandler::new(move |_, _| {
            notify.store(true, Ordering::Relaxed);
            Ok(())
        }))?;
        let window = Self {
            target,
            session,
            pool,
            pool_size,
            item,
            closed,
            token,
            device,
            context,
            capture_device,
            staging: None,
            client: None,
            rgba: Vec::new(),
            down: false,
            hovering: false,
            _apartment: apartment,
        };
        window.session.StartCapture()?;
        Ok(window)
    }

    fn ready(&self) -> WinResult<()> {
        if self.closed.load(Ordering::Relaxed) {
            return Err(Error::new(E_FAIL, "Window capture closed"));
        }
        self.target.visible()
    }

    pub(super) fn frame(&mut self) -> Result<Option<Frame<'_>>, String> {
        self.read_frame().map_err(|e| e.to_string())
    }

    fn read_frame(&mut self) -> WinResult<Option<Frame<'_>>> {
        self.ready()?;
        let frame = match self.pool.TryGetNextFrame() {
            Ok(frame) => frame,
            // windows-rs represents a successful null interface as Error::empty().
            Err(e) if e.code() == S_OK => return Ok(None),
            Err(e) => return Err(e),
        };
        let size = frame.ContentSize()?;
        if size != self.pool_size {
            frame.Close()?;
            self.pool.Recreate(&self.capture_device, FORMAT, 2, size)?;
            self.pool_size = size;
            self.send_pointer(None, false, 0.0)?;
            self.client = None;
            return Ok(None);
        }
        let client = Client::measure(self.target.hwnd, size)?;
        let [width, height] = client.size;
        if self.client.as_ref().map(|c| c.size) != Some(client.size) {
            let desc = D3D11_TEXTURE2D_DESC {
                Width: width,
                Height: height,
                MipLevels: 1,
                ArraySize: 1,
                Format: DXGI_FORMAT_B8G8R8A8_UNORM,
                SampleDesc: DXGI_SAMPLE_DESC {
                    Count: 1,
                    Quality: 0,
                },
                Usage: D3D11_USAGE_STAGING,
                CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32,
                ..Default::default()
            };
            let mut texture = None;
            // SAFETY: This readback texture is sized to exactly the clipped capture region.
            unsafe {
                self.device
                    .CreateTexture2D(&desc, None, Some(&mut texture))?
            };
            self.staging = texture;
            self.rgba.resize(width as usize * height as usize * 4, 0);
        }
        let staging = self.staging.as_ref().ok_or(E_POINTER)?;
        let surface: IDirect3DDxgiInterfaceAccess = frame.Surface()?.cast()?;
        let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
        // SAFETY: Both textures are BGRA on the same device. Each row reads only its
        // active pixels within RowPitch, while the staging texture remains mapped.
        unsafe {
            let source: ID3D11Texture2D = surface.GetInterface()?;
            self.context.CopySubresourceRegion(
                staging,
                0,
                0,
                0,
                0,
                &source,
                0,
                Some(&client.region),
            );
            self.context
                .Map(staging, 0, D3D11_MAP_READ, 0, Some(&mut mapped))?;
            for (y, row) in self.rgba.chunks_exact_mut(width as usize * 4).enumerate() {
                let ptr = mapped.pData.cast::<u8>().add(y * mapped.RowPitch as usize);
                let pixels = std::slice::from_raw_parts(ptr, row.len());
                for (bgra, rgba) in pixels
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .zip(row.as_chunks_mut::<4>().0)
                {
                    *rgba = [bgra[2], bgra[1], bgra[0], 255];
                }
            }
            self.context.Unmap(staging, 0);
        }
        drop(surface);
        frame.Close()?;
        self.client = Some(client);
        Ok(Some(Frame {
            size: [width, height],
            rgba: &self.rgba,
        }))
    }

    pub(super) fn pointer(
        &mut self,
        point: Option<[f32; 2]>,
        down: bool,
        scroll: f32,
    ) -> Result<(), String> {
        self.send_pointer(point, down, scroll)
            .map_err(|e| e.to_string())
    }

    fn post(&self, msg: u32, flags: usize, point: POINT) -> WinResult<()> {
        let pos = u32::from(point.x as u16) | (u32::from(point.y as u16) << 16);
        if !self.target.owns_window() {
            return Err(Error::new(E_ACCESSDENIED, "DangoFBT window changed"));
        }
        // SAFETY: Only scalar mouse messages, addressed directly to the original HWND.
        unsafe {
            PostMessageW(
                Some(self.target.hwnd),
                msg,
                WPARAM(flags),
                LPARAM(pos as isize),
            )
        }
    }

    fn send_pointer(&mut self, point: Option<[f32; 2]>, down: bool, scroll: f32) -> WinResult<()> {
        let Some(point) = point else {
            if self.down {
                self.post(WM_CANCELMODE, 0, POINT::default())?;
                self.post(WM_LBUTTONUP, 0, POINT { x: -1, y: -1 })?;
                self.down = false;
            }
            if self.hovering {
                self.post(WM_MOUSELEAVE, 0, POINT::default())?;
                self.hovering = false;
            }
            return Ok(());
        };
        self.ready()?;
        let Some(client) = &self.client else {
            return Ok(());
        };
        let mut pos = client.point(point);
        self.post(WM_MOUSEMOVE, usize::from(self.down), pos)?;
        self.hovering = true;
        if down != self.down {
            let msg = if down { WM_LBUTTONDOWN } else { WM_LBUTTONUP };
            self.post(msg, usize::from(down), pos)?;
            self.down = down;
        }
        let delta = (scroll * WHEEL_DELTA as f32).round() as i16;
        if delta != 0 {
            let _dpi = PhysicalPixels::enter()?;
            // SAFETY: Wheel messages use signed screen coordinates, not client coordinates.
            unsafe { ClientToScreen(self.target.hwnd, &mut pos).ok()? };
            self.post(
                WM_MOUSEWHEEL,
                (usize::from(delta as u16) << 16) | usize::from(down),
                pos,
            )?;
        }
        Ok(())
    }
}

impl Drop for Window {
    fn drop(&mut self) {
        let _ = self.send_pointer(None, false, 0.0);
        let _ = self.item.RemoveClosed(self.token);
        let _ = self.session.Close();
        let _ = self.pool.Close();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};

    #[test]
    #[ignore = "set DANGOFBT_DESKTOP_PID to a visible packaged DangoFBT.exe"]
    fn captures_live_dangofbt_client() {
        let pid = std::env::var("DANGOFBT_DESKTOP_PID")
            .unwrap()
            .parse()
            .unwrap();
        let target = Target::find(pid).unwrap();
        let path = String::from_utf16(&image(target.process.0).unwrap()).unwrap();
        assert!(path.to_ascii_lowercase().ends_with("\\dangofbt.exe"));
        let mut window = Window::start(target).unwrap();
        let deadline = Instant::now() + Duration::from_secs(5);
        while Instant::now() < deadline {
            if let Some(frame) = window.frame().unwrap() {
                let [width, height] = frame.size;
                assert_eq!(frame.rgba.len(), width as usize * height as usize * 4);
                let pixels = frame.rgba.as_chunks::<4>().0;
                assert!(pixels.iter().all(|p| p[3] == 255));
                if pixels.iter().any(|p| p[0].abs_diff(p[2]) > 24) {
                    return;
                }
            }
            std::thread::sleep(Duration::from_millis(16));
        }
        panic!("No colored client content received from DangoFBT");
    }
}
