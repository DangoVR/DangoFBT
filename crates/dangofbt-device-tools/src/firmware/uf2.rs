//! Wired nRF52 UF2 updates on native removable volumes.

use std::{
    collections::HashSet,
    fs::{self, File},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};

use super::{board_catalog::BoardCatalog, invalid, progress, transport};
use dangofbt_firmware_image::image::{
    MAX_CONTAINER_SIZE, Uf2ImagePurpose, inspect_uf2, parse_bootloader_image, validate_uf2_content,
};
use dangofbt_host_core::{
    BootloaderDeviceKind, DeviceAction, DeviceActionError, DeviceActionOutcome,
    DeviceManagementProvider, DeviceOperation, DeviceOperationCoordinator, FirmwareJobState,
    FirmwareUpdateKind, FrozenTrackerTarget, ManagedDeviceId, ReceiverAction, TrackerAction,
    TrackerDfuMode,
};

#[cfg(target_os = "linux")]
#[path = "uf2/linux.rs"]
mod native;
#[cfg(windows)]
#[path = "uf2/windows.rs"]
mod native;
#[cfg(target_os = "macos")]
#[path = "uf2/macos.rs"]
mod native;
#[cfg(not(any(target_os = "linux", windows, target_os = "macos")))]
mod native {
    pub(super) fn mounts() -> std::io::Result<Vec<super::Mount>> {
        Err(std::io::ErrorKind::Unsupported.into())
    }
}
#[cfg(test)]
mod tests;

#[derive(Clone, Debug, Eq, PartialEq)]
struct Mount {
    path: PathBuf,
    identity: String,
}

/// A native mount incarnation and its original marker, never an arbitrary destination path.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Uf2Volume {
    mount: Mount,
    board_id: String,
    marker: Arc<[u8]>,
}

impl Uf2Volume {
    pub fn identity(&self) -> &str {
        &self.mount.identity
    }
    /// Empty for a CURRENT-only volume. Such a volume cannot authorize an update.
    pub fn board_id(&self) -> &str {
        &self.board_id
    }
    pub fn path(&self) -> &Path {
        &self.mount.path
    }

    fn inspect(mount: Mount) -> io::Result<Self> {
        let (board_id, marker) = match regular(&mount.path.join("INFO_UF2.TXT")) {
            Ok(file) => {
                let bytes = bounded(file, 64 * 1024)?;
                let board_id = parse_board_id(&bytes).ok_or(io::ErrorKind::InvalidData)?;
                (board_id.to_owned(), bytes)
            }
            Err(err) if err.kind() == io::ErrorKind::NotFound => {
                let mut block = vec![0; 512];
                regular(&mount.path.join("CURRENT.UF2"))?.read_exact(&mut block)?;
                if !block.starts_with(b"UF2\n\x57\x51\x5d\x9e")
                    || !block.ends_with(&0x0ab1_6f30u32.to_le_bytes())
                {
                    return Err(io::ErrorKind::InvalidData.into());
                }
                (String::new(), block)
            }
            Err(err) => return Err(err),
        };
        Ok(Self {
            mount,
            board_id,
            marker: marker.into(),
        })
    }

    fn revalidate(&self, mounts: &[Mount]) -> Result<(), DeviceActionError> {
        if !mounts.contains(&self.mount)
            || !Self::inspect(self.mount.clone()).is_ok_and(|live| live == *self)
        {
            return Err(DeviceActionError::TargetChanged);
        }
        Ok(())
    }
}

fn regular(path: &Path) -> io::Result<File> {
    if !fs::symlink_metadata(path)?.is_file() {
        return Err(io::ErrorKind::InvalidData.into());
    }
    File::open(path)
}

fn bounded(file: File, limit: usize) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    file.take(limit as u64 + 1).read_to_end(&mut bytes)?;
    if bytes.len() > limit {
        return Err(io::ErrorKind::InvalidData.into());
    }
    Ok(bytes)
}

fn parse_board_id(bytes: &[u8]) -> Option<&str> {
    let info = std::str::from_utf8(bytes).ok()?;
    let mut ids = info.lines().filter_map(|line| {
        let (key, value) = line.split_once(':')?;
        key.trim()
            .eq_ignore_ascii_case("Board-ID")
            .then(|| value.trim())
    });
    let id = ids.next()?;
    (!id.is_empty() && !id.contains(char::is_control) && ids.next().is_none()).then_some(id)
}

pub fn discover() -> Result<Vec<Uf2Volume>, DeviceActionError> {
    let mut volumes = Vec::new();
    for mount in native::mounts().map_err(transport)? {
        if let Ok(volume) = Uf2Volume::inspect(mount) {
            volumes.push(volume);
        }
    }
    Ok(volumes)
}

/// Original UF2 bytes, authorized only for the selected Board-ID.
#[derive(Clone, Debug)]
pub struct Uf2Image {
    board_id: String,
    bytes: Arc<[u8]>,
}

pub fn prepare(
    catalog: &BoardCatalog,
    volume: &Uf2Volume,
    kind: FirmwareUpdateKind,
    bytes: Arc<[u8]>,
) -> Result<Uf2Image, DeviceActionError> {
    let mut targets = catalog.by_board_id(volume.board_id());
    let target = targets
        .next()
        .ok_or_else(|| invalid("Unknown UF2 Board-ID"))?;
    let chip = target
        .mcu()
        .ok_or_else(|| invalid("UF2 Board-ID has no known MCU"))?;
    if targets
        .any(|other| other.mcu() != Some(chip) || other.bootloader_board != target.bootloader_board)
    {
        return Err(invalid("Ambiguous UF2 Board-ID"));
    }
    match kind {
        FirmwareUpdateKind::Application => {
            let facts = validate_uf2_content(&bytes, Uf2ImagePurpose::Application)
                .map_err(|err| invalid(err.to_string()))?;
            if facts.expected_application_family_id != chip.application_family() {
                return Err(invalid(
                    "UF2 application family does not match the board MCU",
                ));
            }
        }
        FirmwareUpdateKind::Bootloader => {
            if target.bootloader_board.is_none() || target.bootloader_mcu.is_none() {
                return Err(invalid("No bootloader configured for this Board-ID"));
            }
            let parsed = parse_bootloader_image("update.uf2", &bytes)
                .map_err(|err| invalid(err.to_string()))?;
            if !parsed
                .bootloader
                .is_some_and(|info| info.chip == chip && info.board_id == volume.board_id())
            {
                return Err(invalid(
                    "UF2 bootloader does not match the selected MCU and Board-ID",
                ));
            }
        }
    }
    Ok(Uf2Image {
        board_id: volume.board_id.clone(),
        bytes,
    })
}

pub fn write(
    volume: &Uf2Volume,
    image: &Uf2Image,
    cancel: &AtomicBool,
    report: &mut dyn FnMut(FirmwareJobState),
) -> Result<FirmwareJobState, DeviceActionError> {
    if volume.board_id != image.board_id {
        return Err(DeviceActionError::TargetChanged);
    }
    copy(
        volume,
        "UPDATE.UF2",
        &image.bytes,
        cancel,
        report,
        native::mounts,
    )
}

/// Echo only this volume's CURRENT.UF2. Its family may encode a USB VID/PID.
pub fn exit_dfu(volume: &Uf2Volume) -> Result<FirmwareJobState, DeviceActionError> {
    reboot(volume, native::mounts)
}

fn reboot(
    volume: &Uf2Volume,
    mounts: impl Fn() -> io::Result<Vec<Mount>>,
) -> Result<FirmwareJobState, DeviceActionError> {
    volume.revalidate(&mounts().map_err(transport)?)?;
    let current = regular(&volume.path().join("CURRENT.UF2"))
        .and_then(|file| bounded(file, MAX_CONTAINER_SIZE))
        .map_err(transport)?;
    inspect_uf2(&current).map_err(|err| invalid(err.to_string()))?;
    copy(
        volume,
        "REBOOT.UF2",
        &current,
        &AtomicBool::new(false),
        &mut |_| {},
        mounts,
    )
}

fn copy(
    volume: &Uf2Volume,
    name: &str,
    bytes: &[u8],
    cancel: &AtomicBool,
    report: &mut dyn FnMut(FirmwareJobState),
    mounts: impl Fn() -> io::Result<Vec<Mount>>,
) -> Result<FirmwareJobState, DeviceActionError> {
    if cancel.load(Ordering::Relaxed) {
        return Ok(FirmwareJobState::Cancelled);
    }
    volume.revalidate(&mounts().map_err(transport)?)?;
    if cancel.load(Ordering::Relaxed) {
        return Ok(FirmwareJobState::Cancelled);
    }
    let path = volume.path().join(name);
    let file = File::create_new(&path).map_err(transport)?;
    report(progress(0, bytes.len()));
    transfer(
        file,
        bytes,
        cancel,
        report,
        || volume.revalidate(&mounts().map_err(transport)?),
        File::sync_all,
        |file| remove_partial(volume, file, &path, &mounts),
    )
}

fn remove_partial(
    volume: &Uf2Volume,
    file: File,
    path: &Path,
    mounts: impl FnOnce() -> io::Result<Vec<Mount>>,
) -> io::Result<()> {
    let original = file_id(&file);
    drop(file);
    if !mounts()?.contains(&volume.mount) {
        return Ok(());
    }
    match Uf2Volume::inspect(volume.mount.clone()) {
        Ok(live) if live == *volume => {}
        Ok(_) => return Ok(()),
        Err(err) if err.kind() == io::ErrorKind::InvalidData => return Ok(()),
        Err(err) => return Err(err),
    }
    if fs::symlink_metadata(path)?.is_file() && file_id(&File::open(path)?)? == original? {
        fs::remove_file(path)?;
    }
    Ok(())
}

#[cfg(unix)]
fn file_id(file: &File) -> io::Result<(u64, u64)> {
    use std::os::unix::fs::MetadataExt;
    let meta = file.metadata()?;
    Ok((meta.dev(), meta.ino()))
}

#[cfg(windows)]
fn file_id(file: &File) -> io::Result<(u32, u32, u32)> {
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::Storage::FileSystem::{
        BY_HANDLE_FILE_INFORMATION, GetFileInformationByHandle,
    };
    // SAFETY: the output structure consists entirely of integer fields.
    let mut info: BY_HANDLE_FILE_INFORMATION = unsafe { std::mem::zeroed() };
    // SAFETY: file owns a live handle and info is writable for the duration of the call.
    if unsafe { GetFileInformationByHandle(file.as_raw_handle() as _, &mut info) } == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok((
        info.dwVolumeSerialNumber,
        info.nFileIndexHigh,
        info.nFileIndexLow,
    ))
}

#[cfg(not(any(unix, windows)))]
fn file_id(_: &File) -> io::Result<()> {
    Err(io::ErrorKind::Unsupported.into())
}

fn transfer<W: Write>(
    mut file: W,
    bytes: &[u8],
    cancel: &AtomicBool,
    report: &mut dyn FnMut(FirmwareJobState),
    revalidate: impl Fn() -> Result<(), DeviceActionError>,
    sync: impl FnOnce(&W) -> io::Result<()>,
    cleanup: impl FnOnce(W) -> io::Result<()>,
) -> Result<FirmwareJobState, DeviceActionError> {
    let abort = |file, outcome: Result<FirmwareJobState, DeviceActionError>| {
        if let Err(err) = cleanup(file)
            && outcome.is_ok()
            && err.kind() != io::ErrorKind::NotFound
            && !disappeared(&err)
        {
            return Err(transport(err));
        }
        outcome
    };
    let mut written = 0;
    for chunk in bytes.chunks(64 * 1024) {
        if cancel.load(Ordering::Relaxed) {
            return abort(file, Ok(FirmwareJobState::Cancelled));
        }
        if let Err(err) = revalidate() {
            return abort(file, Err(err));
        }
        if cancel.load(Ordering::Relaxed) {
            return abort(file, Ok(FirmwareJobState::Cancelled));
        }
        if let Err(err) = file.write_all(chunk) {
            return abort(file, Err(transport(err)));
        }
        written += chunk.len();
        report(progress(written, bytes.len()));
    }
    match file.flush().and_then(|()| sync(&file)) {
        Ok(()) => Ok(FirmwareJobState::Complete),
        Err(err) if disappeared(&err) => Ok(FirmwareJobState::Uf2CopyUnconfirmed),
        Err(err) => Err(transport(err)),
    }
}

fn disappeared(err: &io::Error) -> bool {
    let code = err.raw_os_error();
    (cfg!(windows) && matches!(code, Some(433 | 1167)))
        || (cfg!(any(target_os = "linux", target_os = "macos")) && matches!(code, Some(6 | 19)))
}

#[derive(Debug, Clone)]
pub enum DfuTarget {
    Receiver { serial: Box<str> },
    Tracker(FrozenTrackerTarget),
}

pub fn enter_dfu(
    provider: &dyn DeviceManagementProvider,
    coordinator: &DeviceOperationCoordinator,
    target: DfuTarget,
) -> Result<DeviceActionOutcome, DeviceActionError> {
    let action = match target {
        DfuTarget::Receiver { serial } => DeviceAction::Receiver {
            receiver_serial: serial,
            action: ReceiverAction::EnterDfu,
        },
        DfuTarget::Tracker(target) => DeviceAction::Tracker {
            target,
            action: TrackerAction::EnterDfu {
                mode: TrackerDfuMode::Uf2,
            },
        },
    };
    provider.execute(coordinator, action)
}

#[cfg(feature = "serial")]
pub fn enter_serial_dfu(
    console: &mut crate::SerialConsoleManager,
    selected: &crate::SerialPortInfo,
) -> Result<DeviceActionOutcome, DeviceActionError> {
    if !selected.commands.contains(&"dfu") {
        return Err(DeviceActionError::Unsupported);
    }
    if selected.serial_number.as_deref().is_none_or(str::is_empty)
        || console.poll_status().opened_port.as_ref() != Some(selected)
    {
        return Err(DeviceActionError::TargetChanged);
    }
    console
        .send_command(&selected.id, "dfu")
        .map_err(transport)?;
    Ok(DeviceActionOutcome::Dispatched)
}

const MAX_BATCH: usize = 256;

/// One confirmation covers the selected device and subsequent matching arrivals only.
#[derive(Debug)]
pub struct Uf2BatchController {
    image: Uf2Image,
    seen: HashSet<String>,
    stopped: bool,
}

impl Uf2BatchController {
    pub fn new(image: Uf2Image) -> Self {
        Self {
            image,
            seen: HashSet::new(),
            stopped: false,
        }
    }

    fn remember(&mut self, identity: &str) -> Result<bool, DeviceActionError> {
        if self.seen.contains(identity) {
            return Ok(false);
        }
        if self.seen.len() == MAX_BATCH {
            return Err(invalid("UF2 batch reached 256 volume identities"));
        }
        self.seen.insert(identity.to_owned());
        Ok(true)
    }

    fn begin(&mut self, initial: &Uf2Volume, live: &[Uf2Volume]) -> Result<(), DeviceActionError> {
        if initial.board_id != self.image.board_id || !live.contains(initial) {
            return Err(DeviceActionError::TargetChanged);
        }
        for volume in live {
            self.remember(volume.identity())?;
        }
        Ok(())
    }

    fn admit(&mut self, volume: &Uf2Volume) -> Result<bool, DeviceActionError> {
        Ok(volume.board_id == self.image.board_id && self.remember(volume.identity())?)
    }

    /// Set `cancel` when leaving the batch view. A stopped batch needs fresh confirmation.
    pub fn run(
        &mut self,
        coordinator: &DeviceOperationCoordinator,
        initial: &Uf2Volume,
        cancel: &AtomicBool,
        report: &mut dyn FnMut(FirmwareJobState),
    ) -> Result<FirmwareJobState, DeviceActionError> {
        if std::mem::replace(&mut self.stopped, true) {
            return Err(invalid("UF2 batch already started"));
        }
        if cancel.load(Ordering::Relaxed) {
            return Ok(FirmwareJobState::Cancelled);
        }
        self.begin(initial, &discover()?)?;
        let mut pending = vec![initial.clone()];
        loop {
            for volume in pending.drain(..) {
                if cancel.load(Ordering::Relaxed) {
                    return Ok(FirmwareJobState::Cancelled);
                }
                let _lease = coordinator.try_acquire_device(
                    ManagedDeviceId::BootloaderVolume {
                        kind: BootloaderDeviceKind::Uf2,
                        volume_identity: volume.identity().into(),
                    },
                    DeviceOperation::DeviceFirmwareUpdate,
                )?;
                let outcome = write(&volume, &self.image, cancel, report)?;
                if outcome != FirmwareJobState::Complete {
                    return Ok(outcome);
                }
            }
            if cancel.load(Ordering::Relaxed) {
                return Ok(FirmwareJobState::Cancelled);
            }
            std::thread::sleep(Duration::from_millis(500));
            if cancel.load(Ordering::Relaxed) {
                return Ok(FirmwareJobState::Cancelled);
            }
            for volume in discover()? {
                if self.admit(&volume)? {
                    pending.push(volume);
                }
            }
        }
    }
}
