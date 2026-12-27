use super::Mount;
use std::{fs, io, os::windows::fs::MetadataExt, path::PathBuf, ptr};
use windows_sys::Win32::Storage::FileSystem::{
    GetDriveTypeW, GetLogicalDrives, GetVolumeInformationW, GetVolumeNameForVolumeMountPointW,
};

const DRIVE_REMOVABLE: u32 = 2;
const FILE_READ_ONLY_VOLUME: u32 = 0x0008_0000;

fn decode(bytes: &[u16]) -> Option<String> {
    String::from_utf16(&bytes[..bytes.iter().position(|&ch| ch == 0)?]).ok()
}

fn inspect(letter: u8) -> Option<Mount> {
    let root = [letter as u16, b':' as u16, b'\\' as u16, 0];
    // SAFETY: root is a NUL-terminated UTF-16 drive root with a trailing backslash.
    if unsafe { GetDriveTypeW(root.as_ptr()) } != DRIVE_REMOVABLE {
        return None;
    }
    let mut guid = [0u16; 128];
    // SAFETY: root remains live and guid is writable for the supplied UTF-16 length.
    if unsafe {
        GetVolumeNameForVolumeMountPointW(root.as_ptr(), guid.as_mut_ptr(), guid.len() as u32)
    } == 0
    {
        return None;
    }
    let mut name = [0u16; 261];
    let mut kind = [0u16; 64];
    let mut serial = 0;
    let mut flags = 0;
    // SAFETY: the buffers are writable for their lengths; the unused maximum component length is optional.
    if unsafe {
        GetVolumeInformationW(
            root.as_ptr(),
            name.as_mut_ptr(),
            name.len() as u32,
            &mut serial,
            ptr::null_mut(),
            &mut flags,
            kind.as_mut_ptr(),
            kind.len() as u32,
        )
    } == 0
        || flags & FILE_READ_ONLY_VOLUME != 0
        || !matches!(
            decode(&kind)?.to_ascii_uppercase().as_str(),
            "FAT" | "FAT12" | "FAT16" | "FAT32" | "EXFAT"
        )
    {
        return None;
    }
    let path = PathBuf::from(decode(&root)?);
    let created = fs::metadata(&path).ok()?.creation_time();
    Some(Mount {
        path,
        identity: format!(
            "windows:{}:{serial:08x}:{created}:{}",
            decode(&guid)?,
            decode(&name)?
        ),
    })
}

pub(super) fn mounts() -> io::Result<Vec<Mount>> {
    // SAFETY: GetLogicalDrives has no arguments or caller-owned storage.
    let mask = unsafe { GetLogicalDrives() };
    if mask == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok((b'A'..=b'Z')
        .filter(|&letter| mask & (1 << (letter - b'A')) != 0)
        .filter_map(inspect)
        .collect())
}
