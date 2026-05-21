use std::ffi::OsStr;
use std::io::Result;
use std::os::windows::prelude::OsStrExt;
use std::path::Path;

use windows_sys::Win32::Storage::FileSystem::MoveFileExW;

fn to_wide(s: &OsStr) -> Vec<u16> {
    s.encode_wide().chain(Some(0)).collect()
}

pub fn rename_exclusive(from: &Path, to: &Path) -> Result<()> {
    let from_str = to_wide(from.as_os_str());
    let to_str = to_wide(to.as_os_str());
    // SAFETY: `to_wide` appends a trailing NUL to both paths and returns
    // buffers that live for the duration of the call. `MoveFileExW` only reads
    // these pointers during the call, and null flags are a valid option.
    let ret = unsafe { MoveFileExW(from_str.as_ptr(), to_str.as_ptr(), 0) };

    if ret == 0 {
        Err(std::io::Error::last_os_error())
    } else {
        Ok(())
    }
}
