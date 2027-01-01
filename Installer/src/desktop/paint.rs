//! The system owns each control's semantics and input. Only the surface changes.
use super::*;
use crate::layout::Bounds;
use windows_sys::Win32::UI::{
    Controls::{ODS_DISABLED, ODS_FOCUS, ODS_NOFOCUSRECT, ODS_SELECTED},
    Input::KeyboardAndMouse::{GetFocus, IsWindowEnabled},
};

const INK: u32 = 0x30221b;
const LINKS: u32 = 0x594838;
const MUTED: u32 = 0x705f4f;
const GOLD: u32 = 0xe7ba58;
const WHITE: u32 = 0xffffff;
pub(super) const PAPER: u32 = 0xfcf9f2;
const LINE: u32 = DT_VCENTER | DT_SINGLELINE;
const CENTER: u32 = LINE | DT_CENTER;

pub(super) fn rgb(hex: u32) -> u32 {
    hex.swap_bytes() >> 8
}
pub(super) fn font(size: i32, weight: i32) -> HFONT {
    // SAFETY: the literal is terminated. Each caller owns its returned font.
    unsafe {
        CreateFontW(
            -px(size),
            0,
            0,
            0,
            weight,
            0,
            0,
            0,
            DEFAULT_CHARSET.into(),
            0,
            0,
            CLEARTYPE_QUALITY.into(),
            0,
            w!("Segoe UI"),
        )
    }
}
fn rect((x, y, w, h): Bounds) -> RECT {
    RECT {
        left: px(x),
        top: px(y),
        right: px(x + w),
        bottom: px(y + h),
    }
}
struct Canvas(HDC);
impl Canvas {
    fn panel(&self, b: Bounds, radius: i32, fill: u32, edge: u32) {
        let r = rect(b);
        // SAFETY: paint callbacks supply the DC. Restore stock selections on exit.
        unsafe {
            SelectObject(self.0, GetStockObject(DC_BRUSH));
            SelectObject(self.0, GetStockObject(DC_PEN));
            SetDCBrushColor(self.0, rgb(fill));
            if radius == 0 {
                FillRect(self.0, &r, GetStockObject(DC_BRUSH));
                return;
            }
            SetDCPenColor(self.0, rgb(edge));
            RoundRect(
                self.0,
                r.left,
                r.top,
                r.right,
                r.bottom,
                px(radius * 2),
                px(radius * 2),
            );
        }
    }
    fn text(&self, s: &str, b: Bounds, size: i32, weight: i32, color: u32, flags: u32) {
        let f = font(size, weight);
        // SAFETY: DrawText does not retain or modify its input. Deselect before release.
        unsafe {
            let old = SelectObject(self.0, f);
            SetTextColor(self.0, rgb(color));
            DrawTextW(
                self.0,
                wide(s).as_ptr(),
                -1,
                &mut rect(b),
                flags | DT_NOPREFIX | DT_END_ELLIPSIS,
            );
            SelectObject(self.0, old);
            DeleteObject(f);
        }
    }
    fn stroke(&self, points: &[(i32, i32)], color: u32) {
        let p: Vec<_> = points
            .iter()
            .map(|&(x, y)| POINT { x: px(x), y: px(y) })
            .collect();
        // SAFETY: the point array stays alive for this synchronous call.
        unsafe {
            let pen = CreatePen(PS_SOLID, px(2).max(1), rgb(color));
            let old = SelectObject(self.0, pen);
            Polyline(self.0, p.as_ptr(), p.len() as i32);
            SelectObject(self.0, old);
            DeleteObject(pen);
        }
    }
    fn icon(&self, id: usize, x: i32, y: i32, size: i32) {
        // SAFETY: each small integer identifies a compiled icon group. Without
        // LR_SHARED each DPI gets its own size and the caller frees the icon.
        unsafe {
            let icon = LoadImageW(
                GetModuleHandleW(null()),
                id as *const u16,
                IMAGE_ICON,
                px(size),
                px(size),
                0,
            );
            if !icon.is_null() {
                DrawIconEx(
                    self.0,
                    px(x),
                    px(y),
                    icon,
                    px(size),
                    px(size),
                    0,
                    null_mut(),
                    DI_NORMAL,
                );
                DestroyIcon(icon);
            }
        }
    }
    fn sidebar(&self) {
        self.panel((0, 0, 246, 515), 0, GOLD, GOLD);
        self.panel((0, 0, 242, 515), 0, INK, INK);
        self.text(
            "V N   R E V I V A L",
            (0, 33, 242, 24),
            14,
            700,
            GOLD,
            CENTER,
        );
        self.panel((45, 79, 152, 152), 18, 0x533e29, 0xbb9146);
        // SAFETY: use a local clip without changing the parent paint region.
        unsafe {
            let saved = SaveDC(self.0);
            let clip = CreateRoundRectRgn(px(49), px(83), px(193) + 1, px(227) + 1, px(28), px(28));
            ExtSelectClipRgn(self.0, clip, RGN_AND);
            DeleteObject(clip);
            self.icon(101, 49, 83, 144);
            RestoreDC(self.0, saved);
        }
        self.text(
            "The Murder of",
            (0, 252, 242, 25),
            19,
            700,
            0xfff8e9,
            CENTER,
        );
        self.text(
            "Sonic the Hedgehog",
            (0, 277, 242, 25),
            19,
            700,
            0xfff8e9,
            CENTER,
        );
        for x in [46, 134] {
            self.panel((x, 334, 62, 1), 0, 0x846738, 0x846738);
        }
        self.text("◆", (109, 321, 24, 26), 12, 400, GOLD, CENTER);
        self.text(
            "Steam  ·  Game 1.01",
            (0, 422, 242, 22),
            13,
            500,
            0xeadcc8,
            CENTER,
        );
        self.text(
            "Translation 0.2.1  ·  r6",
            (0, 447, 242, 22),
            13,
            400,
            0xcbbba4,
            CENTER,
        );
    }
    fn status(&self, s: &str, b: Bounds) {
        let (_, _, width, height) = b;
        if !yes(0)
            && !yes(9)
            && let Some((build, state)) = s.strip_prefix("Steam ").and_then(|t| t.split_once(" · "))
        {
            let good = matches!(
                get(6, 0).as_str(),
                "Install" | "Reinstall" | "Change Language" | "Update"
            );
            let top = (height - 42) / 2;
            let left = if good { 28 } else { 0 };
            if good {
                self.panel((0, top + 1, 20, 20), 10, 0x317152, 0x317152);
                self.stroke(&[(5, top + 11), (9, top + 15), (16, top + 7)], WHITE);
            }
            let (title, extra) = state.split_once(". ").unwrap_or((state, ""));
            self.text(
                title,
                (left, top, width - left, 22),
                14,
                600,
                if good { 0x245d43 } else { INK },
                LINE,
            );
            let note = if extra.is_empty() {
                format!("Steam build {build}")
            } else {
                extra.to_string()
            };
            self.text(
                &note,
                (left, top + 23, width - left, 19),
                13,
                400,
                MUTED,
                LINE,
            );
        } else {
            self.text(
                s,
                b,
                13,
                500,
                if yes(9) { 0xa63630 } else { INK },
                DT_WORDBREAK,
            );
        }
    }
    fn control(&self, id: i32, s: &str, b: Bounds, flags: u32, hot: bool) {
        let (_, _, width, height) = b;
        let disabled = flags & ODS_DISABLED != 0;
        let pressed = flags & ODS_SELECTED != 0;
        let active = hot && !disabled;
        let tone = if disabled {
            0x897e70
        } else if pressed {
            INK
        } else if active {
            0x895400
        } else {
            LINKS
        };
        let mid = height / 2;
        match id {
            150 => self.sidebar(),
            151 => self.text(s, b, 29, 700, INK, LINE),
            152 | 153 => self.text(s, b, 14, 600, INK, LINE),
            154 => self.text(s, b, 14, 400, MUTED, LINE),
            155 => self.text(s, b, 13, 400, MUTED, LINE | DT_RIGHT),
            156 => self.panel(b, 0, 0xe4dacc, 0xe4dacc),
            157 => self.text(s, b, 13, 400, MUTED, CENTER),
            117 => self.status(s, b),
            120 => {
                let fill = if disabled {
                    0xebe6dd
                } else if pressed {
                    0xd5a13f
                } else if active {
                    0xf1c96e
                } else {
                    GOLD
                };
                self.panel(b, 8, fill, if disabled { fill } else { 0xd8ab4f });
                if s == "Install" && !disabled {
                    self.stroke(&[(62, 14), (62, 25), (57, 20)], INK);
                    self.stroke(&[(62, 25), (67, 20)], INK);
                    self.stroke(&[(54, 25), (54, 30), (70, 30), (70, 25)], INK);
                    self.text(s, (81, 0, 93, height), 15, 600, INK, LINE);
                } else {
                    self.text(s, b, 15, 600, if disabled { MUTED } else { INK }, CENTER);
                }
            }
            112 | 119 | 141 | 142 => {
                self.panel(
                    b,
                    7,
                    if pressed {
                        0xeee5cf
                    } else if active {
                        0xfff3d9
                    } else {
                        0xfffcf6
                    },
                    if active { 0xb99044 } else { 0xcdbfa9 },
                );
                self.text(s, b, 14, 500, tone, CENTER);
            }
            _ => {
                if pressed || active {
                    self.panel(b, 6, 0xf4ebd9, 0xf4ebd9);
                }
                let start = match id {
                    130..=134 => {
                        self.icon(201 + (id - 130) as usize, 10, mid - 8, 17);
                        33
                    }
                    113 => {
                        self.stroke(
                            &[
                                (26, mid - 3),
                                (23, mid - 6),
                                (17, mid - 6),
                                (14, mid - 2),
                                (14, mid + 2),
                                (17, mid + 6),
                                (23, mid + 6),
                                (26, mid + 3),
                            ],
                            tone,
                        );
                        self.stroke(&[(26, mid - 8), (26, mid - 3), (21, mid - 3)], tone);
                        34
                    }
                    122 => {
                        if DETAILS.load(Ordering::Relaxed) {
                            self.stroke(&[(8, mid - 2), (12, mid + 2), (16, mid - 2)], tone)
                        } else {
                            self.stroke(&[(10, mid - 4), (14, mid), (10, mid + 4)], tone)
                        }
                        26
                    }
                    123 => {
                        self.panel(
                            (32, mid - 8, 17, 17),
                            9,
                            if active { 0xf4ebd9 } else { PAPER },
                            tone,
                        );
                        self.text("?", (32, mid - 8, 17, 17), 11, 600, tone, CENTER);
                        56
                    }
                    _ => 0,
                };
                self.text(
                    s,
                    (start, 0, width - start, height),
                    13,
                    500,
                    tone,
                    if start == 0 { CENTER } else { LINE },
                );
            }
        }
    }
}

fn caption(hwnd: HWND) -> String {
    // SAFETY: length is bounded and GetWindowTextW receives the actual capacity.
    unsafe {
        let mut buf = vec![0; (GetWindowTextLengthW(hwnd).clamp(0, 65535) + 1) as usize];
        let n = GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32);
        String::from_utf16_lossy(&buf[..n.max(0) as usize])
    }
}

fn paint(dc: HDC, area: RECT, focused: bool, draw: impl FnOnce(&Canvas, Bounds)) {
    // SAFETY: callers own a live BeginPaint, print or DRAWITEM DC for this scope.
    unsafe {
        let saved = SaveDC(dc);
        if saved == 0 {
            return;
        }
        SetBkMode(dc, TRANSPARENT as i32);
        SetDCBrushColor(dc, rgb(PAPER));
        FillRect(dc, &area, GetStockObject(DC_BRUSH));
        let logical = |v: i32| (f64::from(v) / SCALE.get()).round() as i32;
        draw(
            &Canvas(dc),
            (0, 0, logical(area.right), logical(area.bottom)),
        );
        if focused {
            let mut focus = area;
            InflateRect(&mut focus, -px(3), -px(3));
            DrawFocusRect(dc, &focus);
        }
        RestoreDC(dc, saved);
    }
}
pub(super) fn draw(item: &DRAWITEMSTRUCT) {
    let focus = item.itemState & (ODS_FOCUS | ODS_NOFOCUSRECT) == ODS_FOCUS;
    let mut text = caption(item.hwndItem);
    if matches!(item.CtlID, 112 | 113 | 118 | 152 | 153) {
        text.retain(|c| c != '&');
    }
    paint(item.hDC, item.rcItem, focus, |c, b| {
        c.control(
            item.CtlID as i32,
            &text,
            b,
            item.itemState,
            HOT.get() == item.hwndItem,
        );
    });
}

pub(super) fn picker(hwnd: HWND, dc: HDC) {
    // SAFETY: only installed on the two CBS_DROPDOWNLIST controls. All text
    // belongs to the current selection, including changes made by keyboard.
    unsafe {
        let mut area = RECT::default();
        GetClientRect(hwnd, &mut area);
        let focus = GetFocus() == hwnd;
        let language = GetDlgCtrlID(hwnd) == 116;
        let enabled = IsWindowEnabled(hwnd) != 0;
        let current = caption(hwnd);
        let value = if !current.is_empty() {
            &current
        } else if language {
            "Select a language"
        } else {
            "Select Steam folder"
        };
        paint(dc, area, false, |c, b| {
            let (_, _, w, h) = b;
            let tone = if enabled && !current.is_empty() {
                INK
            } else {
                MUTED
            };
            let edge = if focus {
                0xb28328
            } else if HOT.get() == hwnd {
                0xb79d6e
            } else {
                0xd5cab9
            };
            c.panel(b, 7, if enabled { WHITE } else { 0xf2eee6 }, edge);
            c.icon(if language { 201 } else { 206 }, 13, h / 2 - 9, 18);
            c.text(
                value,
                (40, 0, w - 70, h),
                if language { 15 } else { 13 },
                400,
                tone,
                LINE | if language { 0 } else { DT_PATH_ELLIPSIS },
            );
            let (x, y) = (w - 19, h / 2);
            c.stroke(&[(x - 4, y - 2), (x, y + 2), (x + 4, y - 2)], LINKS);
            if focus {
                c.stroke(&[(6, h - 2), (w - 6, h - 2)], 0xb28328);
            }
        });
    }
}
