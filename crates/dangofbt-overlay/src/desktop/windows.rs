use std::mem::size_of;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use windows::Foundation::TypedEventHandler;
use windows::Graphics::Capture::{
    Direct3D11CaptureFrame, Direct3D11CaptureFramePool, GraphicsCaptureItem, GraphicsCaptureSession,
};
use windows::Graphics::DirectX::{Direct3D11::IDirect3DDevice, DirectXPixelFormat};
use windows::Graphics::SizeInt32;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dwm::{
    DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS, DwmGetWindowAttribute,
};
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
use windows::Win32::Graphics::Dxgi::{IDXGIDevice, IDXGISurface};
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

use super::{Fit, Frame, HEIGHT, WIDTH};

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
                // NSH also owns a hidden top-level window with the same class and title.
                if owner == pid
                    && IsWindowVisible(hwnd).as_bool()
                    && GetWindow(hwnd, GW_OWNER).is_err()
                {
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

// windows-rs caches WGC factories across tab switches. The last RoUninitialize
// can unload GraphicsCapture.dll while those factory pointers are still cached.
pub(super) struct Apartment(std::marker::PhantomData<*const ()>);

impl Apartment {
    pub(super) fn enter() -> WinResult<Self> {
        // SAFETY: Match the calling thread's apartment and balance one successful init.
        unsafe {
            match RoInitialize(RO_INIT_MULTITHREADED) {
                Err(e) if e.code() == RPC_E_CHANGED_MODE => RoInitialize(RO_INIT_SINGLETHREADED)?,
                other => other?,
            }
        }
        Ok(Self(std::marker::PhantomData))
    }
}

impl Drop for Apartment {
    fn drop(&mut self) {
        // SAFETY: This guard cannot move to another thread and outlives all captures.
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
    region: D2D_RECT_F,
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
            region: D2D_RECT_F {
                left: left as f32,
                top: top as f32,
                right: right as f32,
                bottom: bottom as f32,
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

struct Output {
    bitmap: ID2D1Bitmap1,
    texture: ID3D11Texture2D,
}

fn bitmap_properties(
    options: D2D1_BITMAP_OPTIONS,
    alpha: D2D1_ALPHA_MODE,
) -> D2D1_BITMAP_PROPERTIES1 {
    D2D1_BITMAP_PROPERTIES1 {
        pixelFormat: D2D1_PIXEL_FORMAT {
            format: DXGI_FORMAT_B8G8R8A8_UNORM,
            alphaMode: alpha,
        },
        dpiX: 96.0,
        dpiY: 96.0,
        bitmapOptions: options,
        ..Default::default()
    }
}

impl Output {
    fn new(dc: &ID2D1DeviceContext) -> WinResult<Self> {
        let props = bitmap_properties(D2D1_BITMAP_OPTIONS_TARGET, D2D1_ALPHA_MODE_PREMULTIPLIED);
        let size = D2D_SIZE_U {
            width: WIDTH,
            height: HEIGHT,
        };
        // SAFETY: The DXGI-backed target exposes its own D3D11 texture for OpenVR.
        unsafe {
            let bitmap = dc.CreateBitmap(size, None, 0, &props)?;
            let texture = bitmap.GetSurface()?.cast()?;
            Ok(Self { bitmap, texture })
        }
    }
}

struct CaptureContext {
    device: IDirect3DDevice,
    immediate: ID3D11DeviceContext,
}

impl Drop for CaptureContext {
    fn drop(&mut self) {
        let _ = self.device.Close();
        // SAFETY: Only this capture uses the immediate context. Flush deferred
        // destruction after the frame pool, D2D context and outputs have dropped.
        unsafe {
            self.immediate.ClearState();
            self.immediate.Flush();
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
    dc: ID2D1DeviceContext,
    outputs: [Output; 2],
    context: CaptureContext,
    client: Option<Client>,
    down: bool,
    hovering: bool,
}

impl Window {
    pub(super) fn open(pid: u32, adapter: u32) -> Result<Self, String> {
        Target::parent(pid)
            .and_then(|target| Self::start(target, adapter))
            .map_err(|e| e.to_string())
    }

    fn start(target: Target, adapter: u32) -> WinResult<Self> {
        target.visible()?;
        if !GraphicsCaptureSession::IsSupported()? {
            return Err(Error::new(
                E_NOTIMPL,
                "Windows Graphics Capture is unavailable",
            ));
        }
        let interop = factory::<GraphicsCaptureItem, IGraphicsCaptureItemInterop>()?;
        // SAFETY: The item is bound to the validated HWND.
        let item: GraphicsCaptureItem = unsafe { interop.CreateForWindow(target.hwnd)? };
        target.visible()?;
        let (device, context) = openvr_overlay::create_d3d11_device(adapter)
            .map_err(|error| Error::new(E_FAIL, error))?;
        let dxgi: IDXGIDevice = device.cast()?;
        let context = CaptureContext {
            // SAFETY: The DXGI interface belongs to the live BGRA-capable capture device.
            device: unsafe { CreateDirect3D11DeviceFromDXGIDevice(&dxgi)? }.cast()?,
            immediate: context,
        };
        // SAFETY: Capture and composition share the BGRA device on SteamVR's adapter.
        let dc = unsafe {
            D2D1CreateDevice(&dxgi, None)?.CreateDeviceContext(D2D1_DEVICE_CONTEXT_OPTIONS_NONE)?
        };
        let outputs = [Output::new(&dc)?, Output::new(&dc)?];
        let pool_size = item.Size()?;
        let pool =
            Direct3D11CaptureFramePool::CreateFreeThreaded(&context.device, FORMAT, 2, pool_size)?;
        let session = pool.CreateCaptureSession(&item).inspect_err(|_| {
            let _ = pool.Close();
        })?;
        let _ = session.SetIsCursorCaptureEnabled(false);
        let closed = Arc::new(AtomicBool::new(false));
        let notify = Arc::clone(&closed);
        let token = item
            .Closed(&TypedEventHandler::new(move |_, _| {
                notify.store(true, Ordering::Relaxed);
                Ok(())
            }))
            .inspect_err(|_| {
                let _ = session.Close();
                let _ = pool.Close();
            })?;
        let window = Self {
            target,
            session,
            pool,
            pool_size,
            item,
            closed,
            token,
            dc,
            outputs,
            context,
            client: None,
            down: false,
            hovering: false,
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

    pub(super) fn awaiting_frame(&self) -> bool {
        self.client.is_none()
    }

    pub(super) fn submitted(&mut self) {
        // Never draw over the last texture accepted by SteamVR.
        self.outputs.swap(0, 1);
    }

    fn read_frame(&mut self) -> WinResult<Option<Frame<'_>>> {
        self.ready()?;
        let frame = match self.pool.TryGetNextFrame() {
            Ok(frame) => frame,
            // windows-rs represents a successful null interface as Error::empty().
            Err(e) if e.code() == S_OK => return Ok(None),
            Err(e) => return Err(e),
        };
        let size = frame.ContentSize();
        if let Ok(size) = size
            && size != self.pool_size
        {
            frame.Close()?;
            self.pool.Recreate(&self.context.device, FORMAT, 2, size)?;
            self.pool_size = size;
            self.send_pointer(None, false, 0.0)?;
            self.client = None;
            return Ok(None);
        }
        let drawn = size.and_then(|size| self.draw_frame(&frame, size));
        let closed = frame.Close();
        let (client, fit) = drawn?;
        closed?;
        self.client = Some(client);
        Ok(Some(Frame {
            size: fit.size,
            texture: &self.outputs[0].texture,
        }))
    }

    fn draw_frame(
        &self,
        frame: &Direct3D11CaptureFrame,
        size: SizeInt32,
    ) -> WinResult<(Client, Fit)> {
        let client = Client::measure(self.target.hwnd, size)?;
        let fit = Fit::new(client.size);
        let dest = D2D_RECT_F {
            left: fit.x,
            top: fit.y,
            right: WIDTH as f32 - fit.x,
            bottom: HEIGHT as f32 - fit.y,
        };
        let surface: IDirect3DDxgiInterfaceAccess = frame.Surface()?.cast()?;
        let props = bitmap_properties(D2D1_BITMAP_OPTIONS_NONE, D2D1_ALPHA_MODE_IGNORE);
        let output = &self.outputs[0];
        let dc = &self.dc;
        // SAFETY: The input belongs to the live capture frame. Both bitmaps use the
        // same device, and the draw ends before the frame goes back to the pool.
        unsafe {
            let source: IDXGISurface = surface.GetInterface()?;
            let image = dc.CreateBitmapFromDxgiSurface(&source, Some(&props))?;
            dc.SetTarget(&output.bitmap);
            dc.BeginDraw();
            dc.Clear(None);
            dc.DrawBitmap(
                &image,
                Some(&dest),
                1.0,
                D2D1_INTERPOLATION_MODE_LINEAR,
                Some(&client.region),
                None,
            );
            let result = dc.EndDraw(None, None);
            dc.SetTarget(None::<&ID2D1Image>);
            result?;
            self.context.immediate.Flush();
        }
        Ok((client, fit))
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
        let _desktop = super::super::Desktop::new(pid).unwrap();
        for pass in 1..=3 {
            let target = Target::find(pid).unwrap();
            let path = String::from_utf16(&image(target.process.0).unwrap()).unwrap();
            assert!(path.to_ascii_lowercase().ends_with("\\dangofbt.exe"));
            let mut window = Window::start(target, 0).unwrap();
            let deadline = Instant::now() + Duration::from_secs(5);
            let mut frames = 0;
            let mut submitted = None;
            while Instant::now() < deadline {
                let start = Instant::now();
                if let Some(frame) = window.frame().unwrap() {
                    let elapsed = start.elapsed();
                    let fit = Fit::new(frame.size);
                    assert_ne!(submitted.as_ref(), Some(frame.texture));
                    submitted = Some(frame.texture.clone());
                    let pixels = readback(&window);
                    window.submitted();
                    let center = pixels.pixel(WIDTH / 2, HEIGHT / 2).unwrap();
                    assert_eq!(center.alpha(), 255);
                    if fit.x > 1.0 || fit.y > 1.0 {
                        assert_eq!(pixels.pixel(0, 0).unwrap().alpha(), 0);
                    }
                    if pixels
                        .pixels()
                        .iter()
                        .any(|p| p.red().abs_diff(p.blue()) > 24)
                    {
                        eprintln!(
                            "Capture {pass} {:?}, acquire + draw + flush: {elapsed:?}",
                            fit.size
                        );
                        frames += 1;
                        if frames == 2 {
                            if let Some(dir) = std::env::var_os("DANGOFBT_MOUNT_PREVIEW_DIR") {
                                pixels
                                    .save_png(
                                        std::path::PathBuf::from(dir)
                                            .join(format!("dashboard-{pass}.png")),
                                    )
                                    .unwrap();
                            }
                            break;
                        }
                    }
                }
                std::thread::sleep(Duration::from_millis(16));
            }
            assert_eq!(frames, 2, "no desktop frames on capture {pass}");
            drop(submitted);
            let callback = Arc::downgrade(&window.closed);
            let released = watch_d3d_release(&window);
            assert_eq!(
                released.try_recv(),
                Err(std::sync::mpsc::TryRecvError::Empty)
            );
            drop(window);
            assert_eq!(
                released.recv_timeout(Duration::from_secs(2)),
                Err(std::sync::mpsc::RecvTimeoutError::Disconnected),
                "capture {pass} retained its D3D11 device or output textures"
            );
            assert!(
                callback.upgrade().is_none(),
                "capture {pass} retained Closed"
            );
        }
    }

    fn watch_d3d_release(window: &Window) -> std::sync::mpsc::Receiver<()> {
        use windows::Foundation::DeferralCompletedHandler;

        // D3D retains this COM object as private data until the last owner dies.
        // Its captured sender disconnects the receiver without a polling loop.
        let (sender, receiver) = std::sync::mpsc::channel();
        let marker = DeferralCompletedHandler::new(move || {
            let _ = &sender;
            Ok(())
        });
        let key = DeferralCompletedHandler::IID;
        let marker = marker.cast::<windows::core::IUnknown>().unwrap();
        // SAFETY: The device and textures are live and retain their own COM references.
        unsafe {
            let device = window.context.immediate.GetDevice().unwrap();
            device.SetPrivateDataInterface(&key, &marker).unwrap();
            for output in &window.outputs {
                output
                    .texture
                    .SetPrivateDataInterface(&key, &marker)
                    .unwrap();
            }
        }
        receiver
    }

    fn readback(window: &Window) -> tiny_skia::Pixmap {
        let mut pixels = tiny_skia::Pixmap::new(WIDTH, HEIGHT).unwrap();
        let props = bitmap_properties(
            D2D1_BITMAP_OPTIONS_CPU_READ | D2D1_BITMAP_OPTIONS_CANNOT_DRAW,
            D2D1_ALPHA_MODE_PREMULTIPLIED,
        );
        // SAFETY: The copy matches the output format. Read only mapped rows before Unmap.
        unsafe {
            let output = &window.outputs[0].bitmap;
            let bitmap = window
                .dc
                .CreateBitmap(output.GetPixelSize(), None, 0, &props)
                .unwrap();
            bitmap.CopyFromBitmap(None, output, None).unwrap();
            let map = bitmap.Map(D2D1_MAP_OPTIONS_READ).unwrap();
            const ROW_BYTES: usize = WIDTH as usize * 4;
            let (rows, _) = pixels.data_mut().as_chunks_mut::<ROW_BYTES>();
            for (y, row) in rows.iter_mut().enumerate() {
                let src = map.bits.add(y * map.pitch as usize);
                row.copy_from_slice(std::slice::from_raw_parts(src, ROW_BYTES));
                for pixel in row.as_chunks_mut::<4>().0 {
                    pixel.swap(0, 2);
                }
            }
            bitmap.Unmap().unwrap();
        }
        pixels
    }
}
