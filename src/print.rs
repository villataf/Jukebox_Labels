//! Stampa diretta, senza passare dal PDF a mano.
//! Windows: la finestra di stampa del sistema, poi le pagine disegnate a strisce alla risoluzione
//! della stampante. macOS e Linux: il PDF viene mandato al sistema di stampa (CUPS, comando `lp`).

use crate::model::{Paper, Sheet, LABEL_H, LABEL_W};
use crate::pdf::{self, Layout};
use crate::raster;
use crate::scene::Scene;
use std::process::Command;
use tiny_skia::{Color, FillRule, LineCap, Mask, Paint, PathBuilder, Pixmap, Stroke, Transform};

/// Le pagine da stampare: per ognuna, le etichette nell'ordine del foglio (copie comprese).
pub fn pages<'a>(scenes: &'a [Scene], sheet: &Sheet) -> (Layout, Vec<Vec<&'a Scene>>) {
    let lay = pdf::layout(sheet);
    let copies = sheet.copies.clamp(1, 50) as usize;
    let all: Vec<&Scene> = scenes.iter().flat_map(|s| std::iter::repeat(s).take(copies)).collect();
    let pages = all.chunks(lay.per_page().max(1)).map(|c| c.to_vec()).collect();
    (lay, pages)
}

/// Una striscia di pagina, alta `h` pixel a partire dalla riga `y0`, a `k` pixel per mm.
pub fn render_band(page: &[&Scene], lay: &Layout, sheet: &Sheet, k: f32, y0: u32, w: u32, h: u32) -> Option<Pixmap> {
    let mut pm = Pixmap::new(w, h)?;
    pm.fill(Color::WHITE);
    // mm della pagina → pixel della striscia
    let base = Transform::from_scale(k, k).post_translate(0.0, -(y0 as f32));
    let multi = sheet.paper != Paper::Single;
    let line = |pm: &mut Pixmap, path: &tiny_skia::Path, grey: u8, width_mm: f32| {
        let mut paint = Paint::default();
        paint.set_color_rgba8(grey, grey, grey, 255);
        paint.anti_alias = true;
        let st = Stroke { width: width_mm, line_cap: LineCap::Butt, ..Stroke::default() };
        pm.stroke_path(path, &paint, &st, base, None);
    };
    for (i, scene) in page.iter().enumerate() {
        let (col, row) = (i % lay.cols, i / lay.cols);
        let ox = lay.x0 + col as f32 * (LABEL_W + lay.gap);
        let oy = lay.y0 + row as f32 * (LABEL_H + lay.gap);
        let (top, bottom) = (oy * k - y0 as f32, (oy + LABEL_H) * k - y0 as f32);
        if bottom < 0.0 || top > h as f32 {
            continue;
        }
        // ogni etichetta resta nel suo rettangolo, come nel PDF
        let rect = tiny_skia::Rect::from_xywh(ox, oy, LABEL_W, LABEL_H)?;
        let mut clip = Mask::new(w, h)?;
        clip.fill_path(&PathBuilder::from_rect(rect), FillRule::Winding, false, base);
        raster::draw(&mut pm, scene, Transform::from_translate(ox, oy).post_concat(base), Some(&clip));
        if sheet.cut_lines && multi {
            line(&mut pm, &PathBuilder::from_rect(rect), 153, 0.09);
        }
    }
    if sheet.crop_marks && multi {
        for (x1, y1, x2, y2) in pdf::crop_marks(lay, page.len()) {
            let mut pb = PathBuilder::new();
            pb.move_to(x1, y1);
            pb.line_to(x2, y2);
            if let Some(p) = pb.finish() {
                line(&mut pm, &p, 0, 0.15);
            }
        }
    }
    Some(pm)
}

// ---------------------------------------------------------------- per tutti i sistemi

/// Le stampanti installate.
pub fn list_printers() -> Vec<String> {
    #[cfg(windows)]
    {
        win::printers()
    }
    #[cfg(not(windows))]
    {
        cups_printers()
    }
}

/// La stampante predefinita del sistema, se c'è.
pub fn default_printer() -> Option<String> {
    #[cfg(windows)]
    {
        win::default_printer()
    }
    #[cfg(not(windows))]
    {
        // "system default destination: Nome"
        let out = Command::new("lpstat").arg("-d").output().ok()?;
        let s = String::from_utf8_lossy(&out.stdout).to_string();
        s.split_once(':').map(|(_, n)| n.trim().to_string()).filter(|n| !n.is_empty())
    }
}

/// Stampa senza altre finestre sulla stampante scelta, `copies` copie di tutto.
/// Restituisce quante pagine ha ogni copia.
pub fn print_to(printer: &str, copies: u32, scenes: &[Scene], sheet: &Sheet) -> Result<usize, String> {
    let n = pages(scenes, sheet).1.len();
    #[cfg(windows)]
    {
        win::print_to(printer, copies, scenes, sheet)?;
    }
    #[cfg(not(windows))]
    {
        let bytes = pdf::build_pdf(scenes, sheet);
        print_lp(&bytes, printer, copies)?;
    }
    Ok(n)
}

// ---------------------------------------------------------------- macOS e Linux (CUPS)

/// Le stampanti conosciute dal sistema di stampa (vuoto se non c'è).
#[cfg_attr(windows, allow(dead_code))]
fn cups_printers() -> Vec<String> {
    let run = |args: &[&str]| -> Option<String> {
        let out = Command::new("lpstat").args(args).output().ok()?;
        out.status.success().then(|| String::from_utf8_lossy(&out.stdout).to_string())
    };
    if let Some(s) = run(&["-e"]) {
        let v: Vec<String> = s.lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect();
        if !v.is_empty() {
            return v;
        }
    }
    run(&["-a"])
        .map(|s| s.lines().filter_map(|l| l.split_whitespace().next().map(String::from)).collect())
        .unwrap_or_default()
}

/// Manda il PDF alla stampante (quella predefinita se `printer` è vuoto), alle sue dimensioni vere.
#[cfg_attr(windows, allow(dead_code))]
fn print_lp(pdf_bytes: &[u8], printer: &str, copies: u32) -> Result<(), String> {
    let path = std::env::temp_dir().join(format!("jukebox-etichette-{}.pdf", std::process::id()));
    std::fs::write(&path, pdf_bytes).map_err(|e| e.to_string())?;
    let file = path.to_string_lossy().to_string();
    let copies = copies.clamp(1, 99).to_string();
    let mut lp = Command::new("lp");
    lp.args(["-o", "print-scaling=none", "-o", "fit-to-page=false", "-n", &copies]);
    if !printer.is_empty() {
        lp.args(["-d", printer]);
    }
    let result = match lp.arg(&file).output() {
        Ok(out) if out.status.success() => Ok(()),
        Ok(out) => Err(String::from_utf8_lossy(&out.stderr).trim().to_string()),
        // senza `lp`, prova `lpr`
        Err(_) => {
            let mut lpr = Command::new("lpr");
            lpr.args(["-#", &copies]);
            if !printer.is_empty() {
                lpr.args(["-P", printer]);
            }
            match lpr.arg(&file).output() {
                Ok(out) if out.status.success() => Ok(()),
                Ok(out) => Err(String::from_utf8_lossy(&out.stderr).trim().to_string()),
                Err(e) => Err(e.to_string()),
            }
        }
    };
    // il sistema di stampa ha già copiato il file
    let _ = std::fs::remove_file(&path);
    result
}

// ---------------------------------------------------------------- Windows

#[cfg(not(windows))]
pub fn print_windows(_owner: isize, _scenes: &[Scene], _sheet: &Sheet) -> Result<usize, String> {
    Err("solo su Windows".into())
}

/// Windows: la finestra di stampa del sistema (con formato e orientamento già scelti), poi stampa.
/// Restituisce quante pagine sono state stampate, 0 se la persona ha annullato.
#[cfg(windows)]
pub fn print_windows(owner: isize, scenes: &[Scene], sheet: &Sheet) -> Result<usize, String> {
    win::system_dialog(owner, scenes, sheet)
}

#[cfg(windows)]
mod win {
    use super::*;
    use std::mem::{size_of, zeroed};
    use windows_sys::Win32::Foundation::{GlobalFree, HANDLE, HWND};
    use windows_sys::Win32::Graphics::Gdi::*;
    use windows_sys::Win32::Graphics::Printing::*;
    use windows_sys::Win32::Storage::Xps::{AbortDoc, EndDoc, EndPage, StartDocW, StartPage, DOCINFOW};
    use windows_sys::Win32::System::Memory::{GlobalLock, GlobalUnlock};
    use windows_sys::Win32::UI::Controls::Dialogs::*;

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    unsafe fn from_wide(p: *const u16) -> String {
        if p.is_null() {
            return String::new();
        }
        let mut n = 0;
        while *p.add(n) != 0 {
            n += 1;
        }
        String::from_utf16_lossy(std::slice::from_raw_parts(p, n))
    }

    /// Mette nelle impostazioni della stampante il formato, l'orientamento e le copie.
    unsafe fn apply_sheet(dm: *mut DEVMODEW, sheet: &Sheet, copies: Option<u32>) {
        let p = &mut (*dm).Anonymous1.Anonymous1;
        let paper = match sheet.paper {
            Paper::A3 => Some(DMPAPER_A3),
            Paper::A4 => Some(DMPAPER_A4),
            Paper::A5 => Some(DMPAPER_A5),
            Paper::A6 => Some(DMPAPER_A6),
            Paper::Letter => Some(DMPAPER_LETTER),
            Paper::Single => None,
        };
        match paper {
            Some(size) => {
                p.dmPaperSize = size as i16;
                (*dm).dmFields |= DM_PAPERSIZE;
            }
            None => {
                // decimi di millimetro
                p.dmPaperWidth = (LABEL_W * 10.0) as i16;
                p.dmPaperLength = (LABEL_H * 10.0) as i16;
                (*dm).dmFields |= DM_PAPERWIDTH | DM_PAPERLENGTH;
            }
        }
        let landscape = sheet.landscape && sheet.paper != Paper::Single;
        p.dmOrientation = if landscape { DMORIENT_LANDSCAPE } else { DMORIENT_PORTRAIT } as i16;
        (*dm).dmFields |= DM_ORIENTATION;
        if let Some(c) = copies {
            p.dmCopies = c.clamp(1, 99) as i16;
            (*dm).dmFields |= DM_COPIES;
        }
    }

    /// Disegna tutte le pagine sulla stampante. Chiude `hdc`.
    unsafe fn render_to_dc(hdc: HDC, scenes: &[Scene], sheet: &Sheet) -> Result<usize, String> {
        let (lay, pages) = pages(scenes, sheet);
        let dpi_x = GetDeviceCaps(hdc, LOGPIXELSX as i32).max(72) as f32;
        let dpi_y = GetDeviceCaps(hdc, LOGPIXELSY as i32).max(72) as f32;
        let off_x = GetDeviceCaps(hdc, PHYSICALOFFSETX as i32) as f32;
        let off_y = GetDeviceCaps(hdc, PHYSICALOFFSETY as i32) as f32;
        // le pagine si disegnano a 600 dpi al massimo, poi la stampante le porta alla sua risoluzione
        let render_dpi = dpi_x.min(600.0);
        let k = render_dpi / 25.4;
        let (sx, sy) = (dpi_x / render_dpi, dpi_y / render_dpi);
        let page_w = (lay.page_w * k).ceil() as u32;
        let page_h = (lay.page_h * k).ceil() as u32;

        let name = wide("Etichette Jukebox");
        let mut di: DOCINFOW = zeroed();
        di.cbSize = size_of::<DOCINFOW>() as i32;
        di.lpszDocName = name.as_ptr();
        if StartDocW(hdc, &di) <= 0 {
            DeleteDC(hdc);
            return Err("la stampante non ha accettato il documento".into());
        }
        SetStretchBltMode(hdc, HALFTONE);

        const BAND: u32 = 256;
        let mut printed = 0;
        for page in &pages {
            if StartPage(hdc) <= 0 {
                AbortDoc(hdc);
                DeleteDC(hdc);
                return Err("la stampante non ha accettato la pagina".into());
            }
            let mut y0 = 0;
            while y0 < page_h {
                let h = BAND.min(page_h - y0);
                let Some(band) = render_band(page, &lay, sheet, k, y0, page_w, h) else { break };
                // da RGBA a BGRA, righe dall'alto (altezza negativa)
                let mut bgra = band.data().to_vec();
                for px in bgra.chunks_exact_mut(4) {
                    px.swap(0, 2);
                }
                let mut bmi: BITMAPINFO = zeroed();
                bmi.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
                bmi.bmiHeader.biWidth = page_w as i32;
                bmi.bmiHeader.biHeight = -(h as i32);
                bmi.bmiHeader.biPlanes = 1;
                bmi.bmiHeader.biBitCount = 32;
                bmi.bmiHeader.biCompression = BI_RGB;
                // coordinate della stampante: l'origine è l'angolo dell'area stampabile, non del foglio
                let top = (y0 as f32 * sy - off_y).round() as i32;
                let bottom = ((y0 + h) as f32 * sy - off_y).round() as i32;
                StretchDIBits(
                    hdc,
                    (-off_x).round() as i32,
                    top,
                    (page_w as f32 * sx).round() as i32,
                    bottom - top,
                    0,
                    0,
                    page_w as i32,
                    h as i32,
                    bgra.as_ptr() as *const _,
                    &bmi,
                    DIB_RGB_COLORS,
                    SRCCOPY,
                );
                y0 += h;
            }
            EndPage(hdc);
            printed += 1;
        }
        EndDoc(hdc);
        DeleteDC(hdc);
        Ok(printed)
    }

    pub fn printers() -> Vec<String> {
        unsafe {
            let flags = PRINTER_ENUM_LOCAL | PRINTER_ENUM_CONNECTIONS;
            let (mut needed, mut count) = (0u32, 0u32);
            EnumPrintersW(flags, std::ptr::null(), 4, std::ptr::null_mut(), 0, &mut needed, &mut count);
            if needed == 0 {
                return Vec::new();
            }
            // buffer allineato per le strutture PRINTER_INFO_4W
            let mut buf = vec![0u64; (needed as usize).div_ceil(8)];
            if EnumPrintersW(flags, std::ptr::null(), 4, buf.as_mut_ptr() as *mut u8, needed, &mut needed, &mut count) == 0 {
                return Vec::new();
            }
            let infos = std::slice::from_raw_parts(buf.as_ptr() as *const PRINTER_INFO_4W, count as usize);
            let mut v: Vec<String> = infos.iter().map(|i| from_wide(i.pPrinterName)).filter(|n| !n.is_empty()).collect();
            v.sort_by_key(|n| n.to_lowercase());
            v
        }
    }

    pub fn default_printer() -> Option<String> {
        unsafe {
            let mut n = 0u32;
            GetDefaultPrinterW(std::ptr::null_mut(), &mut n);
            if n == 0 {
                return None;
            }
            let mut buf = vec![0u16; n as usize];
            if GetDefaultPrinterW(buf.as_mut_ptr(), &mut n) == 0 {
                return None;
            }
            Some(from_wide(buf.as_ptr())).filter(|s| !s.is_empty())
        }
    }

    /// Stampa sulla stampante chiamata `name`, senza altre finestre.
    pub fn print_to(name: &str, copies: u32, scenes: &[Scene], sheet: &Sheet) -> Result<usize, String> {
        let wname = wide(name);
        unsafe {
            let mut h: HANDLE = std::ptr::null_mut();
            if OpenPrinterW(wname.as_ptr(), &mut h, std::ptr::null()) == 0 || h.is_null() {
                return Err(format!("stampante non trovata: {name}"));
            }
            // le impostazioni della stampante, con formato, orientamento e copie scelti
            let size = DocumentPropertiesW(std::ptr::null_mut(), h, wname.as_ptr(), std::ptr::null_mut(), std::ptr::null(), 0);
            let mut dm_buf: Vec<u64> = Vec::new();
            let mut dm: *mut DEVMODEW = std::ptr::null_mut();
            if size > 0 {
                dm_buf = vec![0u64; (size as usize).div_ceil(8)];
                dm = dm_buf.as_mut_ptr() as *mut DEVMODEW;
                if DocumentPropertiesW(std::ptr::null_mut(), h, wname.as_ptr(), dm, std::ptr::null(), DM_OUT_BUFFER) < 0 {
                    dm = std::ptr::null_mut();
                } else {
                    apply_sheet(dm, sheet, Some(copies));
                    // il driver controlla e completa le impostazioni
                    DocumentPropertiesW(std::ptr::null_mut(), h, wname.as_ptr(), dm, dm, DM_IN_BUFFER | DM_OUT_BUFFER);
                }
            }
            ClosePrinter(h);
            let driver = wide("WINSPOOL");
            let hdc = CreateDCW(driver.as_ptr(), wname.as_ptr(), std::ptr::null(), dm);
            if hdc.is_null() {
                return Err(format!("non riesco ad aprire la stampante {name}"));
            }
            let result = render_to_dc(hdc, scenes, sheet);
            drop(dm_buf);
            result
        }
    }

    pub fn system_dialog(owner: isize, scenes: &[Scene], sheet: &Sheet) -> Result<usize, String> {
        unsafe {
            let mut pd: PRINTDLGW = zeroed();
            pd.lStructSize = size_of::<PRINTDLGW>() as u32;
            pd.hwndOwner = owner as HWND;
            // 1) le impostazioni della stampante predefinita, 2) formato e orientamento del foglio scelto
            pd.Flags = PD_RETURNDEFAULT;
            if PrintDlgW(&mut pd) != 0 && !pd.hDevMode.is_null() {
                let dm = GlobalLock(pd.hDevMode) as *mut DEVMODEW;
                if !dm.is_null() {
                    apply_sheet(dm, sheet, None);
                    GlobalUnlock(pd.hDevMode);
                }
            }
            pd.Flags = PD_RETURNDC | PD_NOSELECTION | PD_NOPAGENUMS | PD_USEDEVMODECOPIESANDCOLLATE;
            pd.nCopies = 1;
            let chosen = PrintDlgW(&mut pd) != 0;
            let result = if chosen && !pd.hDC.is_null() { render_to_dc(pd.hDC, scenes, sheet) } else { Ok(0) };
            if !pd.hDevMode.is_null() {
                GlobalFree(pd.hDevMode);
            }
            if !pd.hDevNames.is_null() {
                GlobalFree(pd.hDevNames);
            }
            result
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::designs::render_label;
    use crate::model::Project;

    #[test]
    fn band_has_labels_and_marks() {
        let project = Project::default();
        let scenes: Vec<Scene> = project.labels.iter().map(render_label).collect();
        let sheet = Sheet::default();
        let (lay, pages) = pages(&scenes, &sheet);
        let k = 100.0 / 25.4;
        let w = (lay.page_w * k).ceil() as u32;
        // la prima striscia contiene la prima riga di etichette
        let band = render_band(&pages[0], &lay, &sheet, k, 0, w, (60.0 * k) as u32).unwrap();
        let non_white = band.pixels().iter().filter(|p| p.red() < 250 || p.green() < 250 || p.blue() < 250).count();
        assert!(non_white > 5000, "{non_white}");
        // fuori dalle etichette e dai segni la carta resta bianca
        let corner = band.pixel(2, 2).unwrap();
        assert_eq!((corner.red(), corner.green(), corner.blue()), (255, 255, 255));
    }
}
