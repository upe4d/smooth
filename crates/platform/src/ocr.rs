//! Reading text out of a picture, with what Windows has for it. Nothing leaves the computer here.
use crate::image::Pixels;
use smooth_core::reading::{best, Line};
use smooth_core::rect;
use windows::core::*;
use windows::Graphics::Imaging::{BitmapAlphaMode, BitmapPixelFormat, SoftwareBitmap};
use windows::Media::Ocr::OcrEngine;
use windows::Storage::Streams::DataWriter;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;

/// Every language Windows can read tries it at the same time, and line by line the one that makes sense wins.
/// Blocks for some tenths of a second.
pub fn read(p: &Pixels) -> Result<Vec<Line>> {
    let langs: Vec<_> = OcrEngine::AvailableRecognizerLanguages()?.into_iter().collect();
    if langs.is_empty() {
        return Err(E_NOTIMPL.into());
    }
    // Small print is read better when it is larger, as long as Windows takes it.
    let limit = OcrEngine::MaxImageDimension()?;
    let k = if p.w.max(p.h) * 2 <= limit.min(4200) { 2 } else { 1 };
    let big = if k == 2 { twice(p) } else { p.clone() };
    let done: Vec<Result<Vec<Line>>> = std::thread::scope(|s| {
        let all: Vec<_> = langs
            .iter()
            .map(|l| {
                let big = &big;
                s.spawn(move || {
                    let w = DataWriter::new()?;
                    w.WriteBytes(&big.bgra)?;
                    let bmp = SoftwareBitmap::CreateCopyWithAlphaFromBuffer(&w.DetachBuffer()?, BitmapPixelFormat::Bgra8, big.w as i32, big.h as i32, BitmapAlphaMode::Premultiplied)?;
                    lines(&OcrEngine::TryCreateFromLanguage(l)?, &bmp, k as f32)
                })
            })
            .collect();
        all.into_iter().map(|t| t.join().unwrap_or_else(|_| Err(E_FAIL.into()))).collect()
    });
    if done.iter().all(|d| d.is_err()) {
        return done.into_iter().next().unwrap();
    }
    Ok(best(done.into_iter().flatten().collect()))
}

fn lines(engine: &OcrEngine, bmp: &SoftwareBitmap, k: f32) -> Result<Vec<Line>> {
    let mut out = vec![];
    for l in engine.RecognizeAsync(bmp)?.join()?.Lines()? {
        // Words far apart are different things that happen to be at the same height.
        let mut run: Option<Line> = None;
        for w in l.Words()? {
            let (t, b) = (w.Text()?.to_string(), w.BoundingRect()?);
            let r = rect(b.X / k, b.Y / k, b.Width / k, b.Height / k);
            match &mut run {
                Some(o) if r.x - o.r.right() < o.r.h.max(r.h) * 0.95 => {
                    let y = o.r.y.min(r.y);
                    o.r = rect(o.r.x, y, r.right() - o.r.x, o.r.bottom().max(r.bottom()) - y);
                    o.text += " ";
                    o.text += &t;
                    o.words.push(r);
                }
                _ => out.extend(run.replace(Line { text: t, r, words: vec![r] })),
            }
        }
        out.extend(run);
    }
    Ok(out)
}
fn twice(p: &Pixels) -> Pixels {
    let mut out = Vec::with_capacity(p.bgra.len() * 4);
    for row in p.bgra.chunks_exact(p.w as usize * 4) {
        let wide: Vec<u8> = row.as_chunks::<4>().0.iter().flat_map(|c| [*c, *c]).flatten().collect();
        out.extend_from_slice(&wide);
        out.extend_from_slice(&wide);
    }
    Pixels { w: p.w * 2, h: p.h * 2, bgra: out }
}

/// A picture of a part of the screen.
pub fn screen(x: i32, y: i32, w: i32, h: i32) -> Option<Pixels> {
    unsafe {
        let from = GetDC(None);
        let to = CreateCompatibleDC(Some(from));
        let bmp = CreateCompatibleBitmap(from, w, h);
        let old = SelectObject(to, bmp.into());
        let ok = BitBlt(to, 0, 0, w, h, Some(from), x, y, SRCCOPY | CAPTUREBLT);
        SelectObject(to, old);
        let mut info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, ..Default::default() },
            ..Default::default()
        };
        let mut px = vec![0u8; (w * h * 4) as usize];
        let n = GetDIBits(to, bmp, 0, h as u32, Some(px.as_mut_ptr() as _), &mut info, DIB_RGB_COLORS);
        let _ = DeleteObject(bmp.into());
        let _ = DeleteDC(to);
        ReleaseDC(None, from);
        // The screen has no transparency, whatever is in the fourth byte.
        px.iter_mut().skip(3).step_by(4).for_each(|a| *a = 255);
        (ok.is_ok() && n == h).then_some(Pixels { w: w as u32, h: h as u32, bgra: px })
    }
}

#[cfg(test)]
mod tests {
    /// Shows what is read in the picture `SMOOTH_PICTURE`.
    #[test]
    #[ignore]
    fn live_reading() {
        let _ = unsafe { windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_MULTITHREADED) };
        let p = crate::image::load(&std::env::var("SMOOTH_PICTURE").unwrap(), 0).unwrap();
        let t = std::time::Instant::now();
        for l in super::read(&p).unwrap() {
            println!("{:4.0} {:4.0} {:3.0}  {}", l.r.x, l.r.y, l.r.h, l.text);
        }
        println!("{:?}", t.elapsed());
    }
}
