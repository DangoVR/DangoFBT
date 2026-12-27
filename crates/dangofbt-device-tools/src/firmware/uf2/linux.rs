use super::Mount;
use std::{
    ffi::OsString,
    fs::{self, File},
    io,
    os::{
        fd::AsRawFd,
        unix::{
            ffi::OsStringExt,
            fs::{FileTypeExt, MetadataExt},
        },
    },
    path::PathBuf,
};

fn path(bytes: &[u8]) -> Option<PathBuf> {
    let mut path = Vec::with_capacity(bytes.len());
    let mut iter = bytes.iter().copied();
    while let Some(byte) = iter.next() {
        path.push(if byte == b'\\' {
            match [iter.next()?, iter.next()?, iter.next()?] {
                [b'0', b'4', b'0'] => b' ',
                [b'0', b'1', b'1'] => b'\t',
                [b'0', b'1', b'2'] => b'\n',
                [b'1', b'3', b'4'] => b'\\',
                _ => return None,
            }
        } else {
            byte
        });
    }
    let path = PathBuf::from(OsString::from_vec(path));
    path.is_absolute().then_some(path)
}

fn writable(options: &[u8]) -> bool {
    let mut flags = options.split(|&b| b == b',');
    flags.clone().any(|flag| flag == b"rw") && !flags.any(|flag| flag == b"ro")
}

struct Entry {
    id: u64,
    device: u64,
    root: PathBuf,
    source: PathBuf,
}

fn parse(line: &[u8]) -> Option<Entry> {
    let mut fields = line.split(|&b| b == b' ');
    let id = fields.next()?;
    fields.next()?;
    let device = fields.next()?;
    if fields.next()? != b"/" {
        return None;
    }
    let root = fields.next()?;
    let options = fields.next()?;
    fields.find(|field| *field == b"-")?;
    if !matches!(fields.next()?, b"vfat" | b"msdos" | b"exfat") {
        return None;
    }
    let source = fields.next()?;
    if !writable(options) || !writable(fields.next()?) {
        return None;
    }
    let (major, minor) = std::str::from_utf8(device).ok()?.split_once(':')?;
    let major = u64::from(major.parse::<u32>().ok()?);
    let minor = u64::from(minor.parse::<u32>().ok()?);
    if major == 0 {
        return None;
    }
    // Linux dev_t splits the upper bits of both major and minor into separate fields.
    let device = ((major & 0xfff) << 8)
        | ((major & !0xfff) << 32)
        | (minor & 0xff)
        | ((minor & !0xff) << 12);
    Some(Entry {
        id: std::str::from_utf8(id).ok()?.parse().ok()?,
        device,
        root: path(root)?,
        source: path(source)?,
    })
}

fn inspect(entry: Entry) -> Option<Mount> {
    let block = fs::metadata(entry.source).ok()?;
    if !block.file_type().is_block_device() || block.rdev() != entry.device {
        return None;
    }
    let root = File::open(&entry.root).ok()?;
    let meta = root.metadata().ok()?;
    if !meta.is_dir() || meta.permissions().readonly() || meta.dev() != entry.device {
        return None;
    }
    // The visible mount can be a bind or an overmount of the very same device.
    let fdinfo = fs::read_to_string(format!("/proc/self/fdinfo/{}", root.as_raw_fd())).ok()?;
    let id = fdinfo
        .lines()
        .find_map(|line| line.strip_prefix("mnt_id:"))?
        .trim()
        .parse::<u64>()
        .ok()?;
    if id != entry.id {
        return None;
    }
    Some(Mount {
        path: entry.root,
        identity: format!(
            "linux:{}:{}:{}:{}:{}:{}:{}",
            id,
            meta.dev(),
            meta.ino(),
            block.dev(),
            block.ino(),
            block.ctime(),
            block.ctime_nsec()
        ),
    })
}

pub(super) fn mounts() -> io::Result<Vec<Mount>> {
    let bytes = fs::read("/proc/self/mountinfo")?;
    Ok(bytes
        .split(|&b| b == b'\n')
        .filter_map(parse)
        .filter_map(inspect)
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mountinfo_requires_a_native_writable_fat_root() {
        let line = r"42 31 8:257 / /media/UF2\040Drive rw,nosuid shared:2 - vfat /dev/sdb1 rw,utf8";
        let entry = parse(line.as_bytes()).unwrap();
        assert_eq!(entry.root, PathBuf::from("/media/UF2 Drive"));
        assert_eq!(entry.device, 0x10_0801);
        for (from, to) in [("vfat", "exfat"), ("vfat", "msdos")] {
            assert!(parse(line.replace(from, to).as_bytes()).is_some());
        }
        for (from, to) in [
            ("vfat", "fuseblk"),
            ("rw,nosuid", "ro"),
            ("rw,utf8", "ro"),
            ("8:257", "0:23"),
            (" / ", " /folder "),
            ("/dev/sdb1", "none"),
        ] {
            assert!(parse(line.replace(from, to).as_bytes()).is_none());
        }
    }
}
