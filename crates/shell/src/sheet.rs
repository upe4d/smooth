//! A picture over the whole screen in which text can be taken like in a document: drag over it, and it is copied.
use crate::jobs::{Link, Msg};
use smooth_compose::{Align, Bitmap, Gfx, Painter, TextStyle};
use smooth_core::color::Color;
use smooth_core::i18n::tr;
use smooth_core::reading::{picked, plain, Line};
use smooth_core::{rect, Rect};
use smooth_platform::image::{self, Pixels};
use smooth_platform::ocr;
use smooth_platform::util::{foreground, thread};
use std::cell::RefCell;
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::DwmFlush;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;

pub struct Found {
    at: (i32, i32),
    screen: Pixels,
    picture: Pixels,
    /// Where the picture goes on the screen, and the lines on it, in pixels of the screen.
    place: Rect,
    lines: Vec<Line>,
}

/// Find the text in this picture, to be shown on this screen.
pub fn start(link: &Link, path: String, (x, y, w, h): (i32, i32, i32, i32)) {
    let link = link.clone();
    thread("read", move || {
        link.send(Msg::Found(find(&path, x, y, w, h)));
    });
}
fn find(path: &str, x: i32, y: i32, w: i32, h: i32) -> std::result::Result<Found, String> {
    let picture = image::load(path, 0).map_err(|_| tr("That did not work"))?;
    let mut lines = ocr::read(&picture).map_err(|_| tr("Windows has no text recognition for your languages"))?;
    if lines.is_empty() {
        return Err(tr("No text found").into());
    }
    let (pw, ph) = (picture.w as f32, picture.h as f32);
    // Small ones are shown larger, or the words would be hard to hit.
    let k = ((w as f32 - 80.0) / pw).min((h as f32 - 180.0) / ph).min(2.0);
    let place = rect(0.0, 0.0, w as f32, h as f32).center((pw * k).round(), (ph * k).round());
    let put = |r: &mut Rect| *r = rect(place.x + r.x * k, place.y + r.y * k, r.w * k, r.h * k);
    for l in &mut lines {
        put(&mut l.r);
        l.words.iter_mut().for_each(put);
    }
    let screen = ocr::screen(x, y, w, h).ok_or(tr("That did not work"))?;
    Ok(Found { at: (x, y), screen, picture, place, lines })
}

pub fn show(gfx: &Gfx, f: Found, accent: Color, done: impl FnOnce(String) + Send + 'static) -> Result<()> {
    let bitmap = |p: Pixels| Bitmap::new(p.w, p.h, p.bgra);
    let (w, h) = (f.screen.w, f.screen.h);
    let (screen, picture) = (bitmap(f.screen), bitmap(f.picture));
    let bgra = gfx.offscreen(w, h, 1.0, |p| {
        p.image(&screen, p.area(), 0.0, 1.0);
        p.fill(p.area(), 0.0, Color::BLACK.alpha(0.66));
        p.image(&picture, f.place, 8.0, 1.0);
        for l in &f.lines {
            p.fill(l.r.inset(-3.0, -2.0), 4.0, accent.alpha(0.16));
        }
        badge(p, tr("Drag over the text to copy it. Enter copies all of it, Esc closes"));
    })?;
    lay(f.at, Pixels { w, h, bgra }, f.lines, accent, done);
    Ok(())
}
pub fn badge(p: &mut Painter, t: &str) {
    let w = p.measure(t, 14.0, 600) + 44.0;
    let r = rect((p.area().w - w) / 2.0, 22.0, w, 40.0);
    p.fill(r, 20.0, Color::BLACK.alpha(0.82));
    p.stroke(r, 20.0, 1.0, Color::WHITE.alpha(0.22));
    p.text(t, r, TextStyle { size: 14.0, weight: 600, align: Align::Center, color: Color::WHITE, wrap: false });
}

struct Sheet {
    picture: Pixels,
    lines: Vec<Line>,
    accent: COLORREF,
    /// Where the button went down, and what has been dragged over since.
    from: Option<(f32, f32)>,
    chosen: Vec<Line>,
}
thread_local! {
    static SHEET: RefCell<Option<Sheet>> = const { RefCell::new(None) };
}

impl Sheet {
    /// Mark what lies between the button and the pointer.
    fn drag(&mut self, h: HWND, to: (f32, f32)) {
        let Some(from) = self.from else { return };
        let now = picked(&self.lines, from, to);
        if now == self.chosen {
            return;
        }
        for l in self.chosen.iter().chain(&now) {
            let _ = unsafe { InvalidateRect(Some(h), Some(&edges(l.r)), false) };
        }
        self.chosen = now;
    }
    fn paint(&self, dc: HDC, part: RECT) {
        let (w, h) = (self.picture.w as i32, self.picture.h as i32);
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, ..Default::default() },
            ..Default::default()
        };
        unsafe {
            // Put together out of sight, or the marks would flicker.
            let (pw, ph) = (part.right - part.left, part.bottom - part.top);
            let mem = CreateCompatibleDC(Some(dc));
            let bmp = CreateCompatibleBitmap(dc, pw, ph);
            let old = SelectObject(mem, bmp.into());
            let _ = SetViewportOrgEx(mem, -part.left, -part.top, None);
            StretchDIBits(mem, 0, 0, w, h, 0, 0, w, h, Some(self.picture.bgra.as_ptr() as _), &info, DIB_RGB_COLORS, SRCCOPY);
            let ink = CreateCompatibleDC(Some(dc));
            let dot = CreateCompatibleBitmap(dc, 1, 1);
            let was = SelectObject(ink, dot.into());
            let _ = SetPixelV(ink, 0, 0, self.accent);
            for l in &self.chosen {
                let r = edges(l.r);
                let _ = GdiAlphaBlend(mem, r.left, r.top, r.right - r.left, r.bottom - r.top, ink, 0, 0, 1, 1, BLENDFUNCTION { SourceConstantAlpha: 120, ..Default::default() });
            }
            let _ = BitBlt(dc, part.left, part.top, pw, ph, Some(mem), part.left, part.top, SRCCOPY);
            SelectObject(ink, was);
            SelectObject(mem, old);
            let _ = (DeleteObject(dot.into()), DeleteObject(bmp.into()), DeleteDC(ink), DeleteDC(mem));
        }
    }
}
fn edges(r: Rect) -> RECT {
    RECT { left: r.x as i32 - 3, top: r.y as i32 - 2, right: r.right().ceil() as i32 + 3, bottom: r.bottom().ceil() as i32 + 2 }
}

unsafe extern "system" fn proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let at = || ((l.0 & 0xffff) as i16 as f32, (l.0 >> 16 & 0xffff) as i16 as f32);
    // `None` while a call from in here comes back to us.
    let with = |f: &mut dyn FnMut(&mut Sheet)| SHEET.with(|s| s.try_borrow_mut().ok().and_then(|mut s| s.as_mut().map(f)));
    let mut text = false;
    with(&mut |s| text = !s.lines.is_empty());
    unsafe {
        match m {
            WM_PAINT => {
                let mut ps = PAINTSTRUCT::default();
                let dc = BeginPaint(h, &mut ps);
                with(&mut |s| s.paint(dc, ps.rcPaint));
                let _ = EndPaint(h, &ps);
            }
            WM_SETCURSOR if text => {
                SetCursor(LoadCursorW(None, IDC_IBEAM).ok());
                return LRESULT(1);
            }
            WM_LBUTTONDOWN if text => {
                SetCapture(h);
                with(&mut |s| s.from = Some(at()));
            }
            WM_MOUSEMOVE => {
                with(&mut |s| s.drag(h, at()));
            }
            WM_LBUTTONUP if text => {
                let mut done = false;
                with(&mut |s| {
                    s.drag(h, at());
                    // A click beside the text closes. Who dragged and missed it may try again.
                    done = !s.chosen.is_empty() || s.from.take().is_some_and(|f| (f.0 - at().0).abs().max((f.1 - at().1).abs()) < 5.0);
                });
                let _ = ReleaseCapture();
                if done {
                    PostQuitMessage(0);
                }
            }
            WM_KEYDOWN if text && [VK_RETURN.0, b'A' as u16, b'C' as u16].contains(&(w.0 as u16)) => {
                with(&mut |s| s.chosen = s.lines.clone());
                PostQuitMessage(0);
            }
            WM_KEYDOWN if text && w.0 as u16 != VK_ESCAPE.0 => {}
            WM_KEYDOWN | WM_SYSKEYDOWN | WM_LBUTTONUP | WM_RBUTTONUP | WM_KILLFOCUS | WM_CLOSE => PostQuitMessage(0),
            _ => return DefWindowProcW(h, m, w, l),
        }
    }
    LRESULT(0)
}

/// Lay a picture over the screen until the user has seen enough. `done` gets what was chosen of the lines.
pub fn lay(at: (i32, i32), picture: Pixels, lines: Vec<Line>, accent: Color, done: impl FnOnce(String) + Send + 'static) {
    thread("sheet", move || unsafe {
        let class = w!("SmoothSheet");
        let module = GetModuleHandleW(None).unwrap_or_default();
        RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(proc), hInstance: module.into(), lpszClassName: class, hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(), ..Default::default() });
        let style = WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_LAYERED;
        let (w, h) = (picture.w as i32, picture.h as i32);
        let byte = |v: f32| (v * 255.0) as u32;
        let accent = COLORREF(byte(accent.r) | byte(accent.g) << 8 | byte(accent.b) << 16);
        SHEET.set(Some(Sheet { picture, lines, accent, from: None, chosen: vec![] }));
        let Ok(h) = CreateWindowExW(style, class, w!("Smooth"), WS_POPUP, at.0, at.1, w, h, None, None, Some(module.into()), None) else { return };
        let shade = |a: f32| {
            let _ = SetLayeredWindowAttributes(h, COLORREF(0), (a * 255.0) as u8, LWA_ALPHA);
            let _ = DwmFlush();
        };
        shade(0.0);
        let _ = ShowWindow(h, SW_SHOW);
        foreground(h);
        let _ = UpdateWindow(h);
        let since = std::time::Instant::now();
        loop {
            let t = (since.elapsed().as_secs_f32() / 0.16).min(1.0);
            shade(1.0 - (1.0 - t).powi(3));
            if t >= 1.0 {
                break;
            }
        }
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&m);
            DispatchMessageW(&m);
        }
        let chosen = SHEET.take().map(|s| s.chosen).unwrap_or_default();
        let _ = DestroyWindow(h);
        if !chosen.is_empty() {
            done(plain(&chosen));
        }
    });
}

#[cfg(test)]
mod tests {
    /// Shows the picture `SMOOTH_PICTURE` on the first screen, and prints what was taken from it.
    #[test]
    #[ignore]
    fn live_sheet() {
        use windows::Win32::System::WinRT::*;
        unsafe { RoInitialize(RO_INIT_SINGLETHREADED).unwrap() };
        let m = smooth_platform::util::monitors().remove(0);
        let f = super::find(&std::env::var("SMOOTH_PICTURE").unwrap(), m.x, m.y, m.w, m.h).unwrap_or_else(|e| panic!("{e}"));
        let options = DispatcherQueueOptions { dwSize: size_of::<DispatcherQueueOptions>() as u32, threadType: DQTYPE_THREAD_CURRENT, apartmentType: DQTAT_COM_STA };
        let _q = unsafe { CreateDispatcherQueueController(options).unwrap() };
        let gfx = super::Gfx::new().unwrap();
        let (tell, hear) = std::sync::mpsc::channel();
        super::show(&gfx, f, super::Color { r: 0.4, g: 0.6, b: 1.0, a: 1.0 }, move |t| tell.send(t).unwrap()).unwrap();
        println!("taken: {:?}", hear.recv());
    }
}
