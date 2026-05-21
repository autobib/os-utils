use std::io::Result;
use std::path::Path;

/// Rename a file without overwriting the destination path if it exists.
///
/// Unlike a combination of `try_exists` and `rename`, this operation is
/// atomic.
///
/// # Platform-specific behaviour
///
/// On Linux, this uses `renameat2` with `RENAME_NOREPLACE`. On Darwin (macOS,
/// iOS, watchOS, tvOS), this uses the Apple no-replace rename operation. On
/// Windows, this calls `MoveFileExW` with no flags. On all other platforms,
/// this returns [`std::io::ErrorKind::Unsupported`] unconditionally.
///
/// # Errors
///
/// Performing this operation atomically is not supported on all platforms. If
/// it's not supported but the rename request is otherwise valid, then
/// [`std::io::ErrorKind::Unsupported`] will be returned. If the operation is supported
/// but a file at `to` exists, then [`std::io::ErrorKind::AlreadyExists`] will be
/// returned.
pub fn rename_exclusive<F: AsRef<Path>, T: AsRef<Path>>(from: F, to: T) -> Result<()> {
    sys::rename_exclusive(from.as_ref(), to.as_ref())
}

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
use linux as sys;

#[cfg(target_vendor = "apple")]
mod macos;
#[cfg(target_vendor = "apple")]
use macos as sys;

#[cfg(target_os = "windows")]
mod windows;
#[cfg(target_os = "windows")]
use windows as sys;

#[cfg(not(any(target_os = "linux", target_vendor = "apple", target_os = "windows")))]
mod sys {
    use std::io::{Error, ErrorKind, Result};
    use std::path::Path;

    pub fn rename_exclusive(_from: &Path, _to: &Path) -> Result<()> {
        Err(Error::from(ErrorKind::Unsupported))
    }
}
