use std::{
    ffi::c_void,
    ptr::{null, null_mut},
};
use windows_sys::{Win32::Networking::WinHttp::*, core::w};

struct Handle(*mut c_void);
impl Handle {
    fn take(p: *mut c_void) -> Option<Self> {
        (!p.is_null()).then_some(Self(p))
    }
}
impl Drop for Handle {
    fn drop(&mut self) {
        // SAFETY: only live handles returned by WinHTTP are retained.
        if !self.0.is_null() {
            unsafe {
                WinHttpCloseHandle(self.0);
            }
        }
    }
}

pub fn available() -> Option<bool> {
    // SAFETY: synchronous WinHTTP on a dedicated thread, stack buffers stay
    // alive throughout the calls. The public game page is the sole endpoint.
    unsafe {
        let session = Handle::take(WinHttpOpen(
            w!("VN Revival"),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            null(),
            null(),
            0,
        ))?;
        WinHttpSetTimeouts(session.0, 4000, 4000, 4000, 6000);
        let server = Handle::take(WinHttpConnect(session.0, w!("vnrevival.fun"), 443, 0))?;
        let req = Handle::take(WinHttpOpenRequest(
            server.0,
            w!("GET"),
            w!("/ru/games/the-murder-of-sonic-the-hedgehog"),
            null(),
            null(),
            null(),
            WINHTTP_FLAG_SECURE,
        ))?;
        let disabled = WINHTTP_DISABLE_REDIRECTS | WINHTTP_DISABLE_COOKIES;
        if WinHttpSetOption(
            req.0,
            WINHTTP_OPTION_DISABLE_FEATURE,
            (&disabled as *const u32).cast(),
            4,
        ) == 0
            || WinHttpSendRequest(req.0, null(), 0, null(), 0, 0, 0) == 0
            || WinHttpReceiveResponse(req.0, null_mut()) == 0
        {
            return None;
        }
        let mut status = 0u32;
        let mut size = 4;
        if WinHttpQueryHeaders(
            req.0,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            null(),
            (&mut status as *mut u32).cast(),
            &mut size,
            null_mut(),
        ) == 0
            || status != 200
        {
            return None;
        }
        let mut data = Vec::new();
        while data.len() <= 4194304 {
            let mut buf = [0u8; 8192];
            let mut count = 0;
            if WinHttpReadData(req.0, buf.as_mut_ptr().cast(), 8192, &mut count) == 0 {
                return None;
            }
            if count == 0 {
                return Some(sonic_installer::newer(std::str::from_utf8(&data).ok()?));
            }
            data.extend_from_slice(&buf[..count as usize]);
        }
        None
    }
}
