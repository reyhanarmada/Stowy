//! Ikon asli dari Windows, seperti yang tampil di menu Start dan Explorer. Hasilnya data URL supaya bisa disimpan
//! bersama sesinya dan tetap tampil setelah aplikasinya dicopot.
use base64::{prelude::BASE64_STANDARD, Engine};
use std::path::Path;
use windows::core::HSTRING;
use windows::Win32::Foundation::SIZE;
use windows::Win32::Graphics::Gdi::{
    DeleteObject, GetDC, GetDIBits, GetObjectW, ReleaseDC, BITMAP, BITMAPINFO, BITMAPINFOHEADER, DIB_RGB_COLORS, HBITMAP,
};
use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED};
use windows::Win32::UI::Shell::{IShellItemImageFactory, SHCreateItemFromParsingName, SIIGBF_ICONONLY};

const SIZE_PX: i32 = 64;

/// Hanya gambar bitmap. SVG ditolak karena bisa memuat tautan dan skrip.
pub fn is_image(url: &str, limit: usize) -> bool {
    let data = ["png", "webp", "jpeg"].iter().find_map(|kind| url.strip_prefix(&format!("data:image/{kind};base64,")));
    let safe = |c: u8| c.is_ascii_alphanumeric() || b"+/=".contains(&c);
    url.len() <= limit && data.is_some_and(|d| !d.is_empty() && d.bytes().all(safe))
}

const DROP_LIMIT: u64 = 10_000_000;

/// Gambar yang diseret pengguna ke jendela Stowy. Halaman yang mengecilkannya.
pub fn dropped(file: &Path) -> Option<String> {
    let extension = file.extension()?.to_str()?.to_lowercase();
    let kind = match extension.as_str() {
        "png" | "webp" => extension.as_str(),
        "jpg" | "jpeg" => "jpeg",
        _ => return None,
    };
    if std::fs::metadata(file).ok()?.len() > DROP_LIMIT {
        return None;
    }
    Some(format!("data:image/{kind};base64,{}", BASE64_STANDARD.encode(std::fs::read(file).ok()?)))
}

/// `locator` boleh berupa lokasi file, folder, program, atau aplikasi di daftar aplikasi Windows.
pub fn of(locator: &str) -> Option<String> {
    let (width, height, pixels) = unsafe {
        let com = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let read = || {
            let item: IShellItemImageFactory = SHCreateItemFromParsingName(&HSTRING::from(locator), None).ok()?;
            // Ikon saja, supaya cuplikan isi foto atau dokumen tidak ikut tersimpan.
            let bitmap = item.GetImage(SIZE { cx: SIZE_PX, cy: SIZE_PX }, SIIGBF_ICONONLY).ok()?;
            let pixels = read_pixels(bitmap);
            let _ = DeleteObject(bitmap.into());
            pixels
        };
        let image = read();
        if com.is_ok() {
            CoUninitialize();
        }
        image?
    };
    let mut file = Vec::new();
    let mut encoder = png::Encoder::new(&mut file, width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.write_header().ok()?.write_image_data(&pixels).ok()?;
    Some(format!("data:image/png;base64,{}", BASE64_STANDARD.encode(file)))
}

unsafe fn read_pixels(bitmap: HBITMAP) -> Option<(u32, u32, Vec<u8>)> {
    let mut info = BITMAP::default();
    if GetObjectW(bitmap.into(), size_of::<BITMAP>() as i32, Some((&raw mut info).cast())) == 0 {
        return None;
    }
    let (width, height) = (info.bmWidth, info.bmHeight.abs());
    let mut pixels = vec![0u8; (width * height * 4) as usize];
    let mut format = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: width,
            // Negatif berarti baris pertama ada di atas.
            biHeight: -height,
            biPlanes: 1,
            biBitCount: 32,
            ..Default::default()
        },
        ..Default::default()
    };
    let screen = GetDC(None);
    let lines = GetDIBits(screen, bitmap, 0, height as u32, Some(pixels.as_mut_ptr().cast()), &mut format, DIB_RGB_COLORS);
    ReleaseDC(None, screen);
    if lines != height {
        return None;
    }
    // Ikon lama tidak punya data transparansi sama sekali.
    let opaque = pixels.chunks_exact(4).all(|p| p[3] == 0);
    for p in pixels.chunks_exact_mut(4) {
        p.swap(0, 2);
        match p[3] {
            _ if opaque => p[3] = 255,
            0 => {}
            // Windows memberi warna yang sudah dikalikan transparansinya, sedangkan PNG tidak.
            a => p[..3].iter_mut().for_each(|c| *c = (u32::from(*c) * 255 / u32::from(a)).min(255) as u8),
        }
    }
    Some((width as u32, height as u32, pixels))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_gives_each_target_its_own_icon() {
        let windows = std::env::var("SystemRoot").unwrap();
        let notepad = of(&format!(r"{windows}\System32\notepad.exe")).unwrap();
        let folder = of(&windows).unwrap();
        assert!(is_image(&notepad, 100_000) && is_image(&folder, 100_000));
        assert_ne!(notepad, folder);
        assert_eq!(of(r"C:\tidak\ada.exe"), None);
    }

    #[test]
    fn dropped_files_must_be_pictures() {
        let dir = tempfile::tempdir().unwrap();
        let file = |name: &str| {
            let path = dir.path().join(name);
            std::fs::write(&path, b"isi").unwrap();
            dropped(&path)
        };
        assert_eq!(file("a.JPG").as_deref(), Some("data:image/jpeg;base64,aXNp"));
        assert_eq!((file("a.svg"), file("a.docx"), dropped(&dir.path().join("hilang.png"))), (None, None, None));
    }

    #[test]
    fn only_small_bitmaps_are_images() {
        assert!(is_image("data:image/webp;base64,UklGRg==", 100));
        for bad in ["data:image/svg+xml;base64,PHN2Zz4=", "https://a.id/x.png", "data:image/png;base64,", "data:image/png;base64,a\"b"] {
            assert!(!is_image(bad, 100), "{bad}");
        }
        assert!(!is_image("data:image/png;base64,AAAA", 10));
    }
}
