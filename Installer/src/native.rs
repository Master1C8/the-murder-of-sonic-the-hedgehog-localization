use super::*;

#[cfg(not(windows))]
pub fn running(exe: &Path) -> bool {
    // Match a whole executable path, including spaces, across user launch methods.
    let Ok(result) = std::process::Command::new("/bin/ps")
        .args(["-axww", "-o", "comm="])
        .output()
    else {
        return true;
    };
    !result.status.success()
        || String::from_utf8_lossy(&result.stdout).lines().any(|p| {
            p.ends_with("The Murder of Sonic The Hedgehog")
                && (Path::new(p) == exe
                    || Path::new(p).canonicalize().is_ok_and(|path| path == exe))
        })
}

#[cfg(windows)]
pub fn running(exe: &Path) -> bool {
    use windows_sys::Win32::{
        Foundation::{CloseHandle, INVALID_HANDLE_VALUE},
        System::{Diagnostics::ToolHelp::*, Threading::*},
    };
    // SAFETY: all output structs and path buffers are sized before use. Only
    // query access is requested and both process and snapshot handles are closed.
    unsafe {
        let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snapshot == INVALID_HANDLE_VALUE {
            return true;
        }
        let mut p = PROCESSENTRY32W {
            dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        let mut ok = Process32FirstW(snapshot, &mut p);
        let mut busy = ok == 0;
        while ok != 0 {
            let name = String::from_utf16_lossy(&p.szExeFile);
            if name
                .split('\0')
                .next()
                .is_some_and(|s| s.eq_ignore_ascii_case(EXE))
            {
                let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, p.th32ProcessID);
                if h.is_null() {
                    busy = true;
                    break;
                }
                let mut path = vec![0u16; 32768];
                let mut len = path.len() as u32;
                let valid = QueryFullProcessImageNameW(h, 0, path.as_mut_ptr(), &mut len);
                CloseHandle(h);
                if valid == 0
                    || Path::new(&String::from_utf16_lossy(&path[..len as usize]))
                        .canonicalize()
                        .ok()
                        .is_none_or(|target| target == exe)
                {
                    busy = true;
                    break;
                }
            }
            ok = Process32NextW(snapshot, &mut p);
        }
        CloseHandle(snapshot);
        busy
    }
}

pub fn local() -> Result<PathBuf> {
    #[cfg(windows)]
    let base = std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
    #[cfg(not(windows))]
    let base = std::env::home_dir().map(|h| h.join("Library/Application Support"));
    base.filter(|p| p.is_absolute()).ok_or(Error::State)
}

pub fn preference() -> Result<PathBuf> {
    Ok(local()?.join("VN Revival/2324650/selected.json"))
}

pub fn remember(path: &Path) -> Result<()> {
    let pref = preference()?;
    let parent = pref.parent().ok_or(Error::State)?;
    fs::create_dir_all(parent)?;
    let mut file = tempfile::NamedTempFile::new_in(parent)?;
    serde_json::to_writer(&mut file, path).map_err(|_| Error::State)?;
    file.persist(pref).map_err(|e| Error::Io(e.error))?;
    Ok(())
}

pub fn launch() -> Result<()> {
    #[cfg(windows)]
    let ok = unsafe {
        use std::ptr::null;
        use windows_sys::{Win32::UI::Shell::ShellExecuteW, core::w};
        // SAFETY: fixed Steam URI and verb, no file or user input is executable.
        ShellExecuteW(
            std::ptr::null_mut(),
            w!("open"),
            w!("steam://rungameid/2324650"),
            null(),
            null(),
            1,
        ) as isize
            > 32
    };
    #[cfg(not(windows))]
    let ok = std::process::Command::new("/usr/bin/open")
        .arg("steam://rungameid/2324650")
        .status()?
        .success();
    ensure(
        ok,
        "Steam did not open. Launch the game from your Steam library.",
    )
}
