//! Pure helpers for `cmrhooks.dll`'s unhandled-exception `crash.log` writer.
//!
//! Two native-Windows traps kept `crash.log` from reaching the launcher:
//! 1. Windows' `ShimEng`, CRT startup (`WinMainCRTStartup`), or another DLL's
//!    `DllMain` can call `SetUnhandledExceptionFilter` after `cmrhooks.dll`'s
//!    `DLL_PROCESS_ATTACH`. Re-installing our filter in `cmr_startup` (F15,
//!    early in `WinMain`) and `cmr_update_begin` restores it, while
//!    [`should_save_previous`] avoids chaining our own filter to itself.
//! 2. `CreateFileA("crash.log", ...)` wrote to the process's current working
//!    directory instead of the folder holding `Rally.exe` (`rt.join("crash.log")`).
//!    [`log_path`] places `crash.log` next to the main executable's path from
//!    `GetModuleFileNameA(NULL, ...)`, falling back to `"crash.log\0"` only
//!    when no directory fits.

const FILE_NAME: &[u8] = b"crash.log\0";

/// True when `returned` (from `SetUnhandledExceptionFilter(Some(ours))`) is not
/// already `ours`, so `PREVIOUS_FILTER` should be updated to `returned` without
/// creating a cycle.
pub fn should_save_previous(returned_addr: usize, ours_addr: usize) -> bool {
    returned_addr != ours_addr
}

/// Fills `out` with a NUL-terminated path to `crash.log` next to `exe_path`
/// (the `len` bytes returned by `GetModuleFileNameA(NULL, ...)`), or
/// `"crash.log\0"` when `exe_path` has no directory separator or the combined
/// path would overflow `out`. Returns the slice including the trailing NUL.
pub fn log_path<'a>(exe_path: &[u8], out: &'a mut [u8; 260]) -> &'a [u8] {
    if let Some(sep) = exe_path.iter().rposition(|&b| b == b'\\' || b == b'/') {
        let dir_len = sep + 1;
        if dir_len + FILE_NAME.len() <= out.len() {
            out[..dir_len].copy_from_slice(&exe_path[..dir_len]);
            out[dir_len..dir_len + FILE_NAME.len()].copy_from_slice(FILE_NAME);
            return &out[..dir_len + FILE_NAME.len()];
        }
    }
    out[..FILE_NAME.len()].copy_from_slice(FILE_NAME);
    &out[..FILE_NAME.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn places_crash_log_next_to_rally_exe() {
        let mut buf = [0u8; 260];
        let got = log_path(
            b"C:\\Users\\pawel\\AppData\\Local\\CMRLauncher\\Rally\\Rally.exe",
            &mut buf,
        );
        assert_eq!(
            got,
            b"C:\\Users\\pawel\\AppData\\Local\\CMRLauncher\\Rally\\crash.log\0"
        );
    }

    #[test]
    fn falls_back_to_relative_name_when_no_directory_or_too_long() {
        let mut buf = [0u8; 260];
        assert_eq!(log_path(b"", &mut buf), b"crash.log\0");
        assert_eq!(log_path(b"Rally.exe", &mut buf), b"crash.log\0");

        let mut long = [b'a'; 258];
        long[252] = b'\\';
        assert_eq!(log_path(&long, &mut buf), b"crash.log\0");
    }

    #[test]
    fn reinstall_does_not_chain_filter_to_itself() {
        assert!(should_save_previous(0, 0x1000_2000));
        assert!(should_save_previous(0x7700_1234, 0x1000_2000));
        assert!(!should_save_previous(0x1000_2000, 0x1000_2000));
    }
}
