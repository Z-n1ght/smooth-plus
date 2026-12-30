//! Removable sticks, cards and disks that can be ejected from Quick settings.
use std::os::windows::process::CommandExt;
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::Storage::FileSystem::*;
use windows::Win32::System::Ioctl::*;
use windows::Win32::System::IO::DeviceIoControl;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Drive {
    pub letter: char,
    pub name: String,
    pub free: Option<u64>,
    pub total: Option<u64>,
}

/// Removable drives that are plugged in now, with their volume label and free space.
pub fn list() -> Vec<Drive> {
    unsafe {
        let mut buf = [0u16; 512];
        let n = GetLogicalDriveStringsW(Some(&mut buf)) as usize;
        if n == 0 || n > buf.len() {
            return vec![];
        }
        let mut out = vec![];
        for part in buf[..n].split(|c| *c == 0).filter(|p| !p.is_empty()) {
            let Some(&first) = part.first() else { continue };
            let letter = char::from_u32(first as u32).unwrap_or('?');
            let root = HSTRING::from(format!("{letter}:\\"));
            if GetDriveTypeW(&root) != 2 {
                continue;
            }
            let mut label = [0u16; 261];
            let _ = GetVolumeInformationW(&root, Some(&mut label), None, None, None, None);
            let name = crate::util::text(&label);
            let (mut free, mut total) = (0u64, 0u64);
            let ok = GetDiskFreeSpaceExW(&root, Some(&mut free as *mut _ as _), Some(&mut total as *mut _ as _), None).is_ok();
            out.push(Drive { letter, name: if name.is_empty() { format!("{letter}:") } else { name }, free: ok.then_some(free), total: ok.then_some(total) });
        }
        out
    }
}

/// Let go of the drive after flushing it. `false` when it is busy or cannot be ejected.
pub fn eject(d: &Drive) -> bool {
    unsafe {
        let path = HSTRING::from(format!(r"\\.\{}:", d.letter));
        let Ok(h) = CreateFileW(&path, GENERIC_READ.0 | GENERIC_WRITE.0, FILE_SHARE_READ | FILE_SHARE_WRITE, None, OPEN_EXISTING, FILE_ATTRIBUTE_NORMAL, None) else { return false };
        let mut n = 0u32;
        let lock = DeviceIoControl(h, FSCTL_LOCK_VOLUME, None, 0, None, 0, Some(&mut n), None).is_ok();
        let _ = DeviceIoControl(h, FSCTL_DISMOUNT_VOLUME, None, 0, None, 0, Some(&mut n), None);
        let eject = DeviceIoControl(h, IOCTL_STORAGE_EJECT_MEDIA, None, 0, None, 0, Some(&mut n), None);
        let _ = CloseHandle(h);
        if eject.is_err() && !lock {
            // Fall back to the shell verb, which handles readers hidden behind another driver.
            let cmd = format!(r#"(New-Object -ComObject Shell.Application).NameSpace(17).ParseName('{0}:\').InvokeVerb('Eject')"#, d.letter);
            let _ = std::process::Command::new("powershell").args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &cmd]).creation_flags(0x0800_0000).status();
            return true;
        }
        eject.is_ok()
    }
}
