mod updates;
use sonic_installer::{sonic_command, sonic_free, sonic_text};
use std::{
    ffi::{CStr, CString},
    ptr::{null, null_mut},
    sync::atomic::{AtomicBool, Ordering},
};
use windows_sys::{
    Win32::{
        Foundation::*,
        Graphics::Gdi::*,
        System::{Com::*, LibraryLoader::GetModuleHandleW, Threading::CreateMutexW},
        UI::{
            Controls::{DRAWITEMSTRUCT, Dialogs::*, EM_SETSEL},
            Input::KeyboardAndMouse::EnableWindow,
            Shell::*,
            WindowsAndMessaging::*,
        },
    },
    core::w,
};

static DETAILS: AtomicBool = AtomicBool::new(false);
static UPDATE: AtomicBool = AtomicBool::new(false);
const PAGE: &str = "https://vnrevival.fun/ru/games/the-murder-of-sonic-the-hedgehog";
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
fn get(field: i32, n: usize) -> String {
    // SAFETY: borrow each snapshot until copied, then release it once.
    unsafe {
        let p = sonic_text(field, n);
        let result = CStr::from_ptr(p).to_string_lossy().into_owned();
        sonic_free(p);
        result
    }
}
fn yes(field: i32) -> bool {
    get(field, 0) == "true"
}
fn send(s: &str) {
    if let Ok(cmd) = CString::new(s) {
        // SAFETY: the Rust worker copies the command synchronously.
        unsafe {
            sonic_command(cmd.as_ptr());
        }
    }
}
fn browse(hwnd: HWND) -> Option<String> {
    let mut display = [0u16; 260];
    let info = BROWSEINFOW {
        hwndOwner: hwnd,
        pszDisplayName: display.as_mut_ptr(),
        lpszTitle: w!("Choose the Steam installation folder"),
        ulFlags: BIF_RETURNONLYFSDIRS | BIF_NEWDIALOGSTYLE,
        ..Default::default()
    };
    let mut path = vec![0u16; 32768];
    // SAFETY: buffers and dialog parameters outlive the call. The PIDL is owned here.
    unsafe {
        let id = SHBrowseForFolderW(&info);
        if id.is_null() {
            return None;
        }
        let ok = SHGetPathFromIDListEx(id, path.as_mut_ptr(), path.len() as u32, 0);
        CoTaskMemFree(id.cast());
        if ok == 0 {
            return None;
        }
    }
    String::from_utf16(&path[..path.iter().position(|&v| v == 0)?]).ok()
}
fn save(hwnd: HWND) {
    let mut name = wide("VN Revival Sonic.log");
    name.resize(32768, 0);
    let mut dialog = OPENFILENAMEW {
        lStructSize: std::mem::size_of::<OPENFILENAMEW>() as u32,
        hwndOwner: hwnd,
        lpstrFile: name.as_mut_ptr(),
        nMaxFile: 32768,
        Flags: OFN_OVERWRITEPROMPT | OFN_NOCHANGEDIR,
        ..Default::default()
    };
    // SAFETY: synchronous system dialog borrows the initialized filename buffer.
    unsafe {
        if GetSaveFileNameW(&mut dialog) != 0 {
            let path = String::from_utf16_lossy(
                &name[..name.iter().position(|v| *v == 0).unwrap_or(name.len())],
            );
            if std::fs::write(path, get(11, 0)).is_err() {
                MessageBoxW(
                    hwnd,
                    w!("Cannot save the log."),
                    w!("VN Revival"),
                    MB_ICONERROR,
                );
            }
        }
    }
}

fn render(hwnd: HWND, reset: bool) {
    let busy = yes(0);
    let log = DETAILS.load(Ordering::Relaxed);
    let action = get(6, 0);
    // SAFETY: all control IDs belong to resource 103. Window messages copy strings synchronously.
    unsafe {
        let show = |id, on: bool| {
            ShowWindow(GetDlgItem(hwnd, id), if on { SW_SHOW } else { SW_HIDE });
        };
        let label = |id, s: &str| {
            SetDlgItemTextW(hwnd, id, wide(s).as_ptr());
        };
        for id in [111, 112, 113, 114, 116, 117, 152, 153] {
            show(id, !log);
            EnableWindow(GetDlgItem(hwnd, id), (!busy).into());
        }
        show(118, !log && !busy && yes(7));
        show(121, !log && !busy && yes(8));
        show(119, busy);
        show(120, !busy && !log);
        show(124, UPDATE.load(Ordering::Relaxed));
        for id in [140, 141, 142] {
            show(id, log);
        }
        if log {
            label(140, &get(11, 0));
        }
        label(122, if log { "Hide Details" } else { "Show Details" });
        label(117, &get(10, 0));
        if reset && !busy {
            let count: usize = get(1, 0).parse().unwrap_or(0);
            let selection: i32 = get(3, 0).parse().unwrap_or(-1);
            SendDlgItemMessageW(hwnd, 111, CB_RESETCONTENT, 0, 0);
            for i in 0..count {
                SendDlgItemMessageW(
                    hwnd,
                    111,
                    CB_ADDSTRING,
                    0,
                    wide(&get(2, i)).as_ptr() as isize,
                );
            }
            SendDlgItemMessageW(hwnd, 111, CB_SETCURSEL, selection as usize, 0);
            SendDlgItemMessageW(
                hwnd,
                116,
                CB_SETCURSEL,
                get(4, 0).parse::<i32>().unwrap_or(-1) as usize,
                0,
            );
            label(114, &get(2, selection as usize));
            label(
                120,
                if yes(8) {
                    "Launch Game"
                } else if action.is_empty() {
                    "Install"
                } else {
                    &action
                },
            );
            EnableWindow(GetDlgItem(hwnd, 120), (!action.is_empty()).into());
            InvalidateRect(GetDlgItem(hwnd, 120), null(), 1);
        }
    }
}

fn draw(item: &DRAWITEMSTRUCT) {
    // SAFETY: DRAWITEM provides a live context and bounds only during this callback.
    unsafe {
        let dc = item.hDC;
        let mut r = item.rcItem;
        let sidebar = item.CtlID == 150;
        let fill = if sidebar {
            0x1b2230
        } else if item.itemState & 4 != 0 {
            0xd7dce0
        } else {
            0x4db2da
        };
        let brush = CreateSolidBrush(fill);
        FillRect(dc, &r, brush);
        DeleteObject(brush);
        SetBkMode(dc, 1);
        if sidebar {
            let size = r.right * 2 / 3;
            let icon = LoadImageW(
                GetModuleHandleW(null()),
                101usize as *const u16,
                IMAGE_ICON,
                size,
                size,
                LR_SHARED,
            );
            DrawIconEx(
                dc,
                (r.right - size) / 2,
                r.bottom / 12,
                icon,
                size,
                size,
                0,
                null_mut(),
                DI_NORMAL,
            );
            SetTextColor(dc, 0x4db2da);
            r.top = r.bottom * 42 / 100;
            DrawTextW(dc, w!("V N   R E V I V A L"), -1, &mut r, DT_CENTER);
            SetTextColor(dc, 0xe5f4f9);
            r.top = r.bottom * 52 / 100;
            DrawTextW(
                dc,
                w!("THE MURDER OF SONIC\nTHE HEDGEHOG"),
                -1,
                &mut r,
                DT_CENTER | DT_WORDBREAK,
            );
            r.top = r.bottom * 78 / 100;
            DrawTextW(
                dc,
                w!("30 languages\nSteam · Game 1.01\nTranslation 0.2.1 · r4"),
                -1,
                &mut r,
                DT_CENTER | DT_WORDBREAK,
            );
        } else {
            let mut label = [0u16; 100];
            GetWindowTextW(item.hwndItem, label.as_mut_ptr(), 100);
            SetTextColor(dc, 0x1b2230);
            DrawTextW(
                dc,
                label.as_ptr(),
                -1,
                &mut r,
                DT_CENTER | DT_VCENTER | DT_SINGLELINE,
            );
            if item.itemState & 16 != 0 {
                DrawFocusRect(dc, &r);
            }
        }
    }
}

unsafe extern "system" fn dialog(hwnd: HWND, msg: u32, wparam: usize, lparam: isize) -> isize {
    let id = (wparam & 65535) as i32;
    // SAFETY: Win32 dispatches these messages to the modal window while all child
    // controls and module resources are alive. No pointer escapes the callback.
    unsafe {
        match msg {
            WM_INITDIALOG => {
                let icon = LoadIconW(GetModuleHandleW(null()), 101usize as *const u16);
                SendMessageW(hwnd, WM_SETICON, 1, icon as isize);
                let font = CreateFontW(
                    -(16 * windows_sys::Win32::UI::HiDpi::GetDpiForWindow(hwnd) as i32 / 72),
                    0,
                    0,
                    0,
                    700,
                    0,
                    0,
                    0,
                    1,
                    0,
                    0,
                    5,
                    0,
                    w!("Segoe UI"),
                );
                SendDlgItemMessageW(hwnd, 151, WM_SETFONT, font as usize, 1);
                for n in 0..30 {
                    SendDlgItemMessageW(
                        hwnd,
                        116,
                        CB_ADDSTRING,
                        0,
                        wide(&get(5, n)).as_ptr() as isize,
                    );
                }
                send("scan");
                render(hwnd, true);
                SetTimer(hwnd, 1, 125, None);
                SetTimer(hwnd, 2, 500, None);
            }
            WM_DRAWITEM => draw(&*(lparam as *const DRAWITEMSTRUCT)),
            WM_CTLCOLORDLG | WM_CTLCOLORSTATIC => {
                SetTextColor(
                    wparam as HDC,
                    if msg == WM_CTLCOLORSTATIC && GetDlgCtrlID(lparam as HWND) == 117 && yes(9) {
                        0x3036a6
                    } else {
                        0x1b2230
                    },
                );
                SetBkColor(wparam as HDC, 0xe5f4f9);
                SetDCBrushColor(wparam as HDC, 0xe5f4f9);
                return GetStockObject(DC_BRUSH) as isize;
            }
            WM_TIMER if wparam == 2 => {
                if UPDATE.load(Ordering::Relaxed) {
                    ShowWindow(GetDlgItem(hwnd, 124), SW_SHOW);
                    KillTimer(hwnd, 2);
                }
            }
            WM_TIMER if wparam == 1 => {
                let done = !yes(0);
                if done {
                    KillTimer(hwnd, 1);
                    if yes(9) {
                        DETAILS.store(true, Ordering::Relaxed);
                    }
                }
                render(hwnd, done);
            }
            WM_COMMAND if id != IDCANCEL => {
                match id {
                    122 => {
                        DETAILS.fetch_xor(true, Ordering::Relaxed);
                        render(hwnd, true);
                        return 1;
                    }
                    141 => {
                        SendDlgItemMessageW(hwnd, 140, EM_SETSEL, 0, -1);
                        SendDlgItemMessageW(hwnd, 140, WM_COPY, 0, 0);
                        return 1;
                    }
                    142 => {
                        save(hwnd);
                        return 1;
                    }
                    123 | 124 | 130..=134 => {
                        let url = match id {
                            123 => {
                                "https://vnrevival.fun/ru/games/the-murder-of-sonic-the-hedgehog#translation-guide-title"
                            }
                            124 => PAGE,
                            130 => "https://vnrevival.fun",
                            131 => "https://vnrevival.fun/discord",
                            132 => "https://t.me/VnRevival",
                            133 => {
                                "mailto:master1c8@proton.me?subject=Sonic%200.2.1%20Windows%20r4"
                            }
                            _ => "https://github.com/Master1C8",
                        };
                        ShellExecuteW(hwnd, w!("open"), wide(url).as_ptr(), null(), null(), 1);
                        return 1;
                    }
                    119 => send("cancel"),
                    _ if yes(0) => return 1,
                    111 | 116 if wparam >> 16 == CBN_SELCHANGE as usize => {
                        let n = SendDlgItemMessageW(hwnd, id, CB_GETCURSEL, 0, 0);
                        send(&format!(
                            "{}:{n}",
                            if id == 111 { "copy" } else { "locale" }
                        ));
                    }
                    112 => {
                        if let Some(p) = browse(hwnd) {
                            send(&format!("browse:{p}"));
                        } else {
                            return 1;
                        }
                    }
                    113 => send("scan"),
                    118 if yes(7) => send("Uninstall"),
                    120 if yes(8) => send("Launch"),
                    120 => send(&get(6, 0)),
                    121 if yes(8) => send("Reinstall"),
                    _ => return 0,
                }
                render(hwnd, true);
                SetTimer(hwnd, 1, 125, None);
            }
            WM_CLOSE | WM_COMMAND => {
                if yes(0) {
                    if MessageBoxW(
                        hwnd,
                        w!("Cancel this operation and wait for a safe stop?"),
                        w!("VN Revival"),
                        MB_ICONQUESTION | MB_YESNO,
                    ) == IDYES
                    {
                        send("cancel");
                    }
                } else {
                    let font = SendDlgItemMessageW(hwnd, 151, WM_GETFONT, 0, 0);
                    EndDialog(hwnd, 1);
                    if font != 0 {
                        DeleteObject(font as HGDIOBJ);
                    }
                }
            }
            _ => return 0,
        }
    }
    1
}

pub fn run() {
    // SAFETY: single-threaded COM for folder selection. The named mutex stays
    // alive until the modal dialog exits. The worker owns no window handles.
    unsafe {
        let handle = CreateMutexW(null(), 0, w!("Local\\VNRevival.Sonic.2324650"));
        if handle.is_null() {
            return;
        }
        if GetLastError() == ERROR_ALREADY_EXISTS {
            let old = FindWindowW(
                null(),
                w!("VN Revival Languages for The Murder of Sonic the Hedgehog"),
            );
            if !old.is_null() {
                ShowWindow(old, SW_RESTORE);
                SetForegroundWindow(old);
            }
            CloseHandle(handle);
            return;
        }
        if CoInitializeEx(null(), COINIT_APARTMENTTHREADED as u32) < 0 {
            CloseHandle(handle);
            return;
        }
        let _ = std::thread::Builder::new()
            .spawn(|| UPDATE.store(updates::available().unwrap_or(false), Ordering::Relaxed));
        if DialogBoxParamW(
            GetModuleHandleW(null()),
            103usize as *const u16,
            null_mut(),
            Some(dialog),
            0,
        ) == -1
        {
            MessageBoxW(
                null_mut(),
                w!("Unable to create the installer window."),
                w!("VN Revival"),
                MB_ICONERROR,
            );
        }
        CoUninitialize();
        CloseHandle(handle);
    }
}
