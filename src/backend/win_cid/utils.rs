use windows_sys::{
    core::HRESULT,
    Win32::System::Com::{
        CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE,
    },
};

#[inline]
pub(crate) fn str_to_vec_u16(s: &str) -> Vec<u16> {
    let mut v: Vec<_> = s.encode_utf16().collect();
    v.push(0);
    v
}

/// Converts a path into a form the shell can parse, which rejects the `\\?\` prefix and `/`.
pub(crate) fn shell_parsing_name(path: &str) -> String {
    let path = match path.strip_prefix(r"\\?\UNC\") {
        Some(unc) => format!(r"\\{unc}"),
        None => path.strip_prefix(r"\\?\").unwrap_or(path).to_owned(),
    };
    path.replace('/', r"\")
}

/// Makes sure that COM lib is initialized long enough
pub fn init_com<T, F: FnOnce() -> T>(f: F) -> Result<T, HRESULT> {
    let res = unsafe {
        CoInitializeEx(
            std::ptr::null(),
            (COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE) as u32,
        )
    };

    if res < 0 {
        return Err(res);
    }

    let out = f();

    unsafe {
        CoUninitialize();
    }

    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::shell_parsing_name;

    #[test]
    fn unc_prefix_becomes_unc_path() {
        assert_eq!(
            shell_parsing_name(r"\\?\UNC\server\share\dir"),
            r"\\server\share\dir"
        );
    }

    #[test]
    fn verbatim_prefix_is_stripped() {
        assert_eq!(shell_parsing_name(r"\\?\C:\Users\x"), r"C:\Users\x");
    }

    #[test]
    fn forward_slashes_become_backslashes() {
        assert_eq!(shell_parsing_name(r"C:/Users/x\y"), r"C:\Users\x\y");
    }

    #[test]
    fn normal_paths_are_unchanged() {
        assert_eq!(shell_parsing_name(r"C:\Users\x"), r"C:\Users\x");
        assert_eq!(
            shell_parsing_name(r"\\server\share\dir"),
            r"\\server\share\dir"
        );
    }
}
