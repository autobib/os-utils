use std::io::{Error, ErrorKind, Result};
use std::path::Path;

use rustix::fs::{CWD, RenameFlags, renameat_with};

fn io_error(error: rustix::io::Errno) -> Error {
    error.into()
}

fn unsupported_if_invalid(error: rustix::io::Errno) -> Error {
    let error = io_error(error);
    if matches!(
        error.kind(),
        ErrorKind::InvalidInput | ErrorKind::Unsupported
    ) {
        Error::from(ErrorKind::Unsupported)
    } else {
        error
    }
}

pub fn rename_exclusive(from: &Path, to: &Path) -> Result<()> {
    renameat_with(CWD, from, CWD, to, RenameFlags::NOREPLACE).map_err(unsupported_if_invalid)
}
