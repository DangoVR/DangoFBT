use super::Mount;
use std::{
    ffi::{CStr, CString, c_char, c_void},
    fs, io,
    mem::MaybeUninit,
    os::unix::{ffi::OsStrExt, fs::MetadataExt},
    path::PathBuf,
    ptr, slice,
};

type Cf = *const c_void;

// SAFETY: these signatures use the Darwin Core Foundation ABI (CFIndex is signed long).
#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    fn CFURLCreateFromFileSystemRepresentation(
        allocator: Cf,
        path: *const u8,
        length: isize,
        directory: u8,
    ) -> Cf;
    fn CFDictionaryGetValue(dictionary: Cf, key: Cf) -> Cf;
    fn CFStringGetCString(string: Cf, buffer: *mut c_char, capacity: isize, encoding: u32) -> u8;
    fn CFRelease(object: Cf);
    static kCFBooleanTrue: Cf;
}

// SAFETY: Disk Arbitration session, disk, and dictionary references are CF objects.
#[link(name = "DiskArbitration", kind = "framework")]
unsafe extern "C" {
    fn DASessionCreate(allocator: Cf) -> Cf;
    fn DADiskCreateFromVolumePath(allocator: Cf, session: Cf, path: Cf) -> Cf;
    fn DADiskCopyDescription(disk: Cf) -> Cf;
    fn DADiskCopyIOMedia(disk: Cf) -> u32;
    static kDADiskDescriptionMediaRemovableKey: Cf;
    static kDADiskDescriptionMediaWritableKey: Cf;
    static kDADiskDescriptionVolumeKindKey: Cf;
}

// SAFETY: Darwin represents io_service_t as a Mach port name and kern_return_t as an int.
#[link(name = "IOKit", kind = "framework")]
unsafe extern "C" {
    fn IORegistryEntryGetRegistryEntryID(entry: u32, id: *mut u64) -> i32;
    fn IOObjectRelease(object: u32) -> i32;
}

struct Owned(Cf);
impl Owned {
    fn retained(value: Cf) -> Option<Self> {
        if value.is_null() {
            None
        } else {
            Some(Self(value))
        }
    }
}
impl Drop for Owned {
    fn drop(&mut self) {
        // SAFETY: each non-null Create/Copy result transfers exactly one reference.
        unsafe { CFRelease(self.0) };
    }
}

fn media_id(path: &[u8]) -> Option<u64> {
    // Darwin statfs has no removable-media flag. Disk Arbitration also identifies FAT under LiveFiles.
    // SAFETY: path is live for its byte length, the allocator is optional, and all CF arguments
    // are non-null retained objects. VolumeKind is a CFString owned by the description dictionary.
    let disk = unsafe {
        let session = Owned::retained(DASessionCreate(ptr::null()))?;
        let url = Owned::retained(CFURLCreateFromFileSystemRepresentation(
            ptr::null(),
            path.as_ptr(),
            path.len() as isize,
            1,
        ))?;
        let disk = Owned::retained(DADiskCreateFromVolumePath(ptr::null(), session.0, url.0))?;
        let info = Owned::retained(DADiskCopyDescription(disk.0))?;
        if CFDictionaryGetValue(info.0, kDADiskDescriptionMediaRemovableKey) != kCFBooleanTrue
            || CFDictionaryGetValue(info.0, kDADiskDescriptionMediaWritableKey) != kCFBooleanTrue
        {
            return None;
        }
        let kind = CFDictionaryGetValue(info.0, kDADiskDescriptionVolumeKindKey);
        let mut buffer = [0u8; 32];
        const UTF8: u32 = 0x0800_0100;
        if kind.is_null()
            || CFStringGetCString(
                kind,
                buffer.as_mut_ptr().cast(),
                buffer.len() as isize,
                UTF8,
            ) == 0
            || !matches!(
                CStr::from_bytes_until_nul(&buffer).ok()?.to_bytes(),
                b"msdos" | b"exfat" | b"msdos_fskit" | b"exfat_fskit"
            )
        {
            return None;
        }
        disk
    };
    // SAFETY: disk is live; a nonzero service carries one owned reference.
    let media = unsafe { DADiskCopyIOMedia(disk.0) };
    if media == 0 {
        return None;
    }
    let mut id = 0;
    // SAFETY: media is retained until the lookup finishes and id points to writable u64 storage.
    let status = unsafe {
        let result = IORegistryEntryGetRegistryEntryID(media, &mut id);
        IOObjectRelease(media);
        result
    };
    (status == 0).then_some(id)
}

fn field(bytes: &[c_char]) -> Option<&[u8]> {
    // SAFETY: c_char and u8 have the same size and alignment, and the slice borrows the original array.
    let bytes = unsafe { slice::from_raw_parts(bytes.as_ptr().cast(), bytes.len()) };
    Some(CStr::from_bytes_until_nul(bytes).ok()?.to_bytes())
}

fn inspect(path: PathBuf) -> Option<Mount> {
    let meta = fs::symlink_metadata(&path).ok()?;
    if !meta.is_dir() || meta.permissions().readonly() {
        return None;
    }
    let name = CString::new(path.as_os_str().as_bytes()).ok()?;
    let mut stat = MaybeUninit::<libc::statfs>::uninit();
    // SAFETY: name is NUL-terminated, stat is aligned writable storage for one statfs record.
    if unsafe { libc::statfs(name.as_ptr(), stat.as_mut_ptr()) } != 0 {
        return None;
    }
    // SAFETY: statfs initialized the record on success.
    let stat = unsafe { stat.assume_init() };
    if stat.f_flags & libc::MNT_LOCAL as u32 == 0
        || stat.f_flags & libc::MNT_RDONLY as u32 != 0
        || field(&stat.f_mntonname)? != name.as_bytes()
        || !matches!(
            field(&stat.f_fstypename)?,
            b"msdos" | b"exfat" | b"lifs" | b"fskit" | b"msdos_fskit" | b"exfat_fskit"
        )
    {
        return None;
    }
    let registry = media_id(name.as_bytes())?;
    Some(Mount {
        path,
        identity: format!("macos:{registry}:{}:{}", meta.dev(), meta.ino()),
    })
}

pub(super) fn mounts() -> io::Result<Vec<Mount>> {
    let mut mounts = Vec::new();
    for entry in fs::read_dir("/Volumes")? {
        if let Some(mount) = inspect(entry?.path()) {
            mounts.push(mount);
        }
    }
    Ok(mounts)
}
