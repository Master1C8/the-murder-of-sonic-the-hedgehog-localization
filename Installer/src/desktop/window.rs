//! Per-monitor layout and native input behavior. All HWNDs live on the dialog thread.
use super::*;
use crate::layout::{self, State};
use windows_sys::Win32::UI::{
    Controls::{
        TOOLTIPS_CLASSW, TTF_IDISHWND, TTF_SUBCLASS, TTM_ADDTOOLW, TTS_ALWAYSTIP, TTS_NOPREFIX,
        TTTOOLINFOW, WM_MOUSELEAVE,
    },
    HiDpi::*,
    Input::KeyboardAndMouse::{
        GetFocus, IsWindowEnabled, SetFocus, TME_LEAVE, TRACKMOUSEEVENT, TrackMouseEvent,
    },
};

thread_local! {
    static FONT: Cell<HFONT> = const { Cell::new(null_mut()) };
    static LAST: Cell<Option<State>> = const { Cell::new(None) };
}
pub(super) fn cleanup() {
    let old = FONT.replace(null_mut());
    if !old.is_null() {
        // SAFETY: called from WM_NCDESTROY after child windows are gone.
        unsafe {
            DeleteObject(old);
        }
    }
}
pub(super) fn arrange(hwnd: HWND, state: State) {
    if LAST.replace(Some(state)) == Some(state) {
        return;
    }
    // SAFETY: use the children of dialog 103, on its owner thread. A combo's
    // requested height includes its expanded list. Size its closed face separately.
    unsafe {
        for &(id, b) in layout::CONTROLS {
            let child = GetDlgItem(hwnd, id);
            if let Some((x, y, w, h)) = state.bounds(id, b) {
                let picker = matches!(id, 111 | 116);
                let height = if picker { px(270) } else { px(y + h) - px(y) };
                SetWindowPos(
                    child,
                    null_mut(),
                    px(x),
                    px(y),
                    px(x + w) - px(x),
                    height,
                    SWP_NOZORDER | SWP_NOACTIVATE | SWP_SHOWWINDOW,
                );
                if picker {
                    SendMessageW(
                        child,
                        CB_SETITEMHEIGHT,
                        usize::MAX,
                        (px(h) - 6).max(1) as isize,
                    );
                    SendMessageW(child, CB_SETITEMHEIGHT, 0, px(26) as isize);
                }
            } else {
                ShowWindow(child, SW_HIDE);
            }
        }
        InvalidateRect(hwnd, null(), 1);
    }
}
pub(super) fn resize(hwnd: HWND, dpi: u32, proposed: Option<RECT>) {
    // SAFETY: monitor queries initialize stack-owned structures. Keep one
    // owned font until every child has switched to its replacement.
    unsafe {
        let monitor = match proposed {
            Some(area) => MonitorFromRect(&area, MONITOR_DEFAULTTONEAREST),
            None => MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST),
        };
        let mut info = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        let mut border = RECT::default();
        let style = GetWindowLongPtrW(hwnd, GWL_STYLE) as u32;
        let extended = GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32;
        if GetMonitorInfoW(monitor, &mut info) == 0
            || AdjustWindowRectExForDpi(&mut border, style, 0, extended, dpi) == 0
        {
            EndDialog(hwnd, -1);
            return;
        }
        let work = info.rcWork;
        let (bw, bh) = (border.right - border.left, border.bottom - border.top);
        let (width, height) = (work.right - work.left, work.bottom - work.top);
        SCALE.set(layout::scale(dpi, width - bw - 16, height - bh - 16));
        let (w, h) = (px(layout::WIDTH) + bw, px(layout::HEIGHT) + bh);
        let x = proposed
            .map_or(work.left + (width - w) / 2, |p| p.left)
            .min(work.right - w)
            .max(work.left);
        let y = proposed
            .map_or(work.top + (height - h) / 2, |p| p.top)
            .min(work.bottom - h)
            .max(work.top);
        SetWindowPos(hwnd, null_mut(), x, y, w, h, SWP_NOZORDER | SWP_NOACTIVATE);
        let font = paint::font(14, 400);
        if !font.is_null() {
            for id in [111, 116, 140] {
                SendDlgItemMessageW(hwnd, id, WM_SETFONT, font as usize, 0);
            }
            let old = FONT.replace(font);
            if !old.is_null() {
                DeleteObject(old);
            }
        }
        let state = LAST.take().unwrap_or_default();
        arrange(hwnd, state);
    }
}

fn link(id: i32) -> bool {
    matches!(id,113|118|121..=124|130..=134)
}
unsafe extern "system" fn control(
    hwnd: HWND,
    msg: u32,
    wp: usize,
    lp: isize,
    id: usize,
    _: usize,
) -> isize {
    let picker = matches!(id, 111 | 116);
    // SAFETY: installed only on live native controls by SetWindowSubclass.
    // Preserve standard keyboard, accessibility, selection and popup handling.
    unsafe {
        match msg {
            WM_PAINT if picker => {
                let mut ps = PAINTSTRUCT::default();
                let dc = BeginPaint(hwnd, &mut ps);
                if !dc.is_null() {
                    paint::picker(hwnd, dc);
                }
                EndPaint(hwnd, &ps);
                return 0;
            }
            WM_PRINTCLIENT if picker && wp != 0 => {
                paint::picker(hwnd, wp as HDC);
                return 0;
            }
            WM_ERASEBKGND if picker => return 1,
            WM_SETCURSOR if link(id as i32) && IsWindowEnabled(hwnd) != 0 => {
                SetCursor(LoadCursorW(null_mut(), IDC_HAND));
                return 1;
            }
            WM_MOUSEMOVE if HOT.get() != hwnd => {
                let mut track = TRACKMOUSEEVENT {
                    cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                    dwFlags: TME_LEAVE,
                    hwndTrack: hwnd,
                    ..Default::default()
                };
                TrackMouseEvent(&mut track);
                HOT.set(hwnd);
                InvalidateRect(hwnd, null(), 0);
            }
            WM_MOUSELEAVE if HOT.get() == hwnd => {
                HOT.set(null_mut());
                InvalidateRect(hwnd, null(), 0);
            }
            WM_NCDESTROY => {
                RemoveWindowSubclass(hwnd, Some(control), id);
            }
            _ => {}
        }
        let result = DefSubclassProc(hwnd, msg, wp, lp);
        if picker
            && matches!(
                msg,
                WM_SETFOCUS
                    | WM_KILLFOCUS
                    | CB_SETCURSEL
                    | CB_SHOWDROPDOWN
                    | WM_ENABLE
                    | WM_KEYDOWN
                    | WM_LBUTTONUP
            )
        {
            InvalidateRect(hwnd, null(), 0);
        }
        result
    }
}

pub(super) fn init(hwnd: HWND) {
    // SAFETY: dialog owns the tooltip. Strings are static and TTM_ADDTOOLW
    // copies each tool descriptor synchronously. Each subclass has a unique ID.
    unsafe {
        SetDialogDpiChangeBehavior(hwnd, DDC_DISABLE_ALL, DDC_DISABLE_ALL);
        let tooltip = CreateWindowExW(
            WS_EX_TOPMOST,
            TOOLTIPS_CLASSW,
            null(),
            WS_POPUP | TTS_ALWAYSTIP | TTS_NOPREFIX,
            0,
            0,
            0,
            0,
            hwnd,
            null_mut(),
            GetModuleHandleW(null()),
            null(),
        );
        for &(id, _) in layout::CONTROLS {
            if id >= 150 || id == 117 || id == 140 {
                continue;
            }
            let child = GetDlgItem(hwnd, id);
            SetWindowSubclass(child, Some(control), id as usize, 0);
            let tip = match id {
                130 => w!("Visit vnrevival.fun"),
                131 => w!("Join VN Revival on Discord"),
                132 => w!("Open VN Revival on Telegram"),
                133 => w!("Email master1c8@proton.me"),
                134 => w!("Open Master1C8 on GitHub"),
                _ => continue,
            };
            let tool = TTTOOLINFOW {
                cbSize: std::mem::size_of::<TTTOOLINFOW>() as u32,
                uFlags: TTF_IDISHWND | TTF_SUBCLASS,
                hwnd,
                uId: child as usize,
                lpszText: tip.cast_mut(),
                ..Default::default()
            };
            SendMessageW(tooltip, TTM_ADDTOOLW, 0, &tool as *const _ as isize);
        }
        resize(hwnd, GetDpiForWindow(hwnd), None);
    }
}

pub(super) fn restore_focus(hwnd: HWND) {
    // SAFETY: transfer focus away from a control hidden by a state transition.
    unsafe {
        let current = GetFocus();
        if IsChild(hwnd, current) != 0
            && (IsWindowEnabled(current) == 0 || IsWindowVisible(current) == 0)
        {
            SetFocus(GetDlgItem(hwnd, 122));
        }
    }
}
