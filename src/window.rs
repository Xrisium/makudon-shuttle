use anyhow::{Context, Result, bail};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::{cell::Cell, io, ptr, rc::Rc};
use windows_sys::Win32::{
    Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM},
    Graphics::Gdi::{CreateRoundRectRgn, DeleteObject, PtInRect, ScreenToClient, SetWindowRgn},
    UI::{
        Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass},
        WindowsAndMessaging::{
            GetClientRect, GetWindowRect, HTBOTTOM, HTBOTTOMLEFT, HTBOTTOMRIGHT, HTCAPTION,
            HTCLIENT, HTLEFT, HTRIGHT, HTTOP, HTTOPLEFT, HTTOPRIGHT, IsIconic, IsZoomed,
            NCCALCSIZE_PARAMS, PostMessageW, SPI_GETCLIENTAREAANIMATION, SWP_NOSIZE,
            SystemParametersInfoW, WINDOWPOS, WM_CLOSE, WM_NCCALCSIZE, WM_NCDESTROY, WM_NCHITTEST,
            WM_SIZE, WM_WINDOWPOSCHANGING,
        },
    },
};

const SUBCLASS_ID: usize = 1;
const CORNER_RADIUS: f32 = 18.0;
const RESIZE_BORDER: f32 = 6.0;

pub fn animations_enabled() -> bool {
    let mut enabled = 0_i32;
    // SPI_GETCLIENTAREAANIMATION writes a BOOL. Prefer an immediate change if the query fails.
    let result = unsafe {
        SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, (&raw mut enabled).cast(), 0)
    };
    result != 0 && enabled != 0
}

#[derive(Default)]
struct Chrome {
    // Height and space reserved for the controls, both in client pixels.
    caption: Cell<(i32, i32)>,
    scale: Cell<Option<f32>>,
    region: Cell<Option<(i32, i32, i32)>>,
}

pub struct Window {
    hwnd: HWND,
    chrome: Rc<Chrome>,
}

impl Window {
    pub fn attach(cc: &eframe::CreationContext<'_>) -> Result<Self> {
        let handle = cc.window_handle().context("无法取得窗口句柄")?;
        let RawWindowHandle::Win32(handle) = handle.as_raw() else {
            bail!("无法识别 Windows 窗口句柄");
        };
        let hwnd = handle.hwnd.get() as HWND;
        let chrome = Rc::new(Chrome::default());
        let data = Rc::into_raw(chrome.clone());
        // The subclass owns this Rc reference until WM_NCDESTROY and runs on the window thread.
        if unsafe { SetWindowSubclass(hwnd, Some(window_proc), SUBCLASS_ID, data as usize) } == 0 {
            unsafe { drop(Rc::from_raw(data)) };
            bail!("无法安装自绘窗口处理程序");
        }
        Ok(Self { hwnd, chrome })
    }

    pub fn layout(&self, height: f32, controls_width: f32, scale: f32, native_scale: f32) {
        self.chrome.caption.set((
            (height * scale).round() as i32,
            (controls_width * scale).ceil() as i32,
        ));
        if self.chrome.scale.replace(Some(native_scale)) != Some(native_scale) {
            self.chrome.update_region(self.hwnd);
        }
    }

    pub fn request_close(&self) -> io::Result<()> {
        // Enter eframe's ordinary close-request path, including cancellation of active jobs.
        if unsafe { PostMessageW(self.hwnd, WM_CLOSE, 0, 0) } == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }
}

impl Chrome {
    fn update_region(&self, hwnd: HWND) {
        let mut rect = RECT::default();
        if unsafe { IsIconic(hwnd) != 0 || GetWindowRect(hwnd, &mut rect) == 0 } {
            return;
        }
        let region = if unsafe { IsZoomed(hwnd) } == 0 {
            let width = rect.right - rect.left;
            let height = rect.bottom - rect.top;
            if width <= 0 || height <= 0 {
                return;
            }
            let diameter = (2.0 * CORNER_RADIUS * self.scale.get().unwrap_or(1.0)).round() as i32;
            Some((width, height, diameter))
        } else {
            None
        };
        let previous = self.region.get();
        if region == previous {
            return;
        }

        let handle = match region {
            Some((width, height, diameter)) => {
                let handle =
                    unsafe { CreateRoundRectRgn(0, 0, width + 1, height + 1, diameter, diameter) };
                if handle.is_null() {
                    eprintln!("无法创建窗口圆角区域");
                    return;
                }
                handle
            }
            None => ptr::null_mut(),
        };
        // SetWindowRgn can synchronously send size messages. Windows owns the region on success.
        self.region.set(region);
        if unsafe { SetWindowRgn(hwnd, handle, 1) } == 0 {
            self.region.set(previous);
            if !handle.is_null() {
                unsafe { DeleteObject(handle) };
            }
            eprintln!("无法应用窗口圆角区域");
        }
    }

    fn hit_test(&self, hwnd: HWND, lparam: LPARAM) -> Option<u32> {
        // WM_NCHITTEST gives signed screen coordinates, including on monitors left of the primary.
        let mut point = POINT {
            x: i32::from(lparam as i16),
            y: i32::from((lparam >> 16) as i16),
        };
        let mut rect = RECT::default();
        if unsafe {
            ScreenToClient(hwnd, &mut point) == 0
                || GetClientRect(hwnd, &mut rect) == 0
                || PtInRect(&rect, point) == 0
        } {
            return None;
        }
        let right = rect.right - 1 - point.x;
        let bottom = rect.bottom - 1 - point.y;
        if unsafe { IsZoomed(hwnd) } == 0 {
            let scale = self.scale.get().unwrap_or(1.0);
            let border = (RESIZE_BORDER * scale).ceil() as i32;
            let corner = (CORNER_RADIUS * scale).ceil() as i32;
            let edge = match (
                point.x < border,
                right < border,
                point.y < border,
                bottom < border,
            ) {
                (true, _, _, _) if point.y < corner => HTTOPLEFT,
                (true, _, _, _) if bottom < corner => HTBOTTOMLEFT,
                (_, true, _, _) if point.y < corner => HTTOPRIGHT,
                (_, true, _, _) if bottom < corner => HTBOTTOMRIGHT,
                (_, _, true, _) if point.x < corner => HTTOPLEFT,
                (_, _, true, _) if right < corner => HTTOPRIGHT,
                (_, _, _, true) if point.x < corner => HTBOTTOMLEFT,
                (_, _, _, true) if right < corner => HTBOTTOMRIGHT,
                (true, _, _, _) => HTLEFT,
                (_, true, _, _) => HTRIGHT,
                (_, _, true, _) => HTTOP,
                (_, _, _, true) => HTBOTTOM,
                _ => HTCLIENT,
            };
            if edge != HTCLIENT {
                return Some(edge);
            }
        }
        let (height, controls_width) = self.caption.get();
        Some(if point.y < height && right >= controls_width {
            HTCAPTION
        } else {
            HTCLIENT
        })
    }
}

unsafe extern "system" fn window_proc(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    id: usize,
    data: usize,
) -> LRESULT {
    let data = data as *const Chrome;
    match message {
        WM_WINDOWPOSCHANGING if lparam != 0 && unsafe { IsIconic(hwnd) != 0 } => {
            // Keep the window offscreen at its current size. Otherwise winit renders into
            // the tiny minimized bounds and Windows stretches that frame on restore.
            let pos = unsafe { &mut *(lparam as *mut WINDOWPOS) };
            pos.flags |= SWP_NOSIZE;
        }
        WM_NCCALCSIZE if wparam != 0 && lparam != 0 && unsafe { IsIconic(hwnd) != 0 } => {
            // A maximized window has invisible borders. Carry its client rect along
            // with the window so even this transition preserves the exact drawable size.
            let rects = unsafe { &mut (*(lparam as *mut NCCALCSIZE_PARAMS)).rgrc };
            let [new, old, client] = *rects;
            rects[0] = RECT {
                left: new.left + (client.left - old.left),
                top: new.top + (client.top - old.top),
                right: new.right - (old.right - client.right),
                bottom: new.bottom - (old.bottom - client.bottom),
            };
            return 0;
        }
        WM_SIZE => {
            // Hold a reference across native calls in case the window is destroyed reentrantly.
            let chrome = unsafe {
                Rc::increment_strong_count(data);
                Rc::from_raw(data)
            };
            chrome.update_region(hwnd);
        }
        WM_NCHITTEST => {
            if let Some(hit) = unsafe { &*data }.hit_test(hwnd, lparam) {
                return hit as LRESULT;
            }
        }
        WM_NCDESTROY => unsafe {
            RemoveWindowSubclass(hwnd, Some(window_proc), id);
            drop(Rc::from_raw(data));
        },
        _ => {}
    }
    unsafe { DefSubclassProc(hwnd, message, wparam, lparam) }
}
