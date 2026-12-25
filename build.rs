use std::fs::File;
use std::io::Write;
use std::path::Path;

fn generate_rusty_ico(path: &Path) -> std::io::Result<()> {
    let size: u32 = 256;
    let w = size as usize;
    let h = size as usize;
    let mut bgra = vec![0u8; w * h * 4];
    let center = (size as f32 - 1.0) / 2.0;

    for y in 0..h {
        for x in 0..w {
            let dx = x as f32 - center;
            let dy = y as f32 - center;
            let dist = (dx * dx + dy * dy).sqrt();
            let radius = 118.0;

            // BMP inside ICO is stored bottom-up in BGRA order
            let bmp_y = h - 1 - y;
            let idx = (bmp_y * w + x) * 4;

            if dist <= radius {
                let in_play = (x as f32) >= 94.0
                    && (x as f32) <= 186.0
                    && (y as f32 - center).abs() <= (186.0 - x as f32) * 0.65;

                if in_play {
                    // Bright warm ember-orange play triangle
                    bgra[idx] = 52;      // B
                    bgra[idx + 1] = 115; // G
                    bgra[idx + 2] = 255; // R
                    bgra[idx + 3] = 255; // A
                } else if dist >= radius - 9.0 {
                    // Glowing orange outer ring
                    bgra[idx] = 48;
                    bgra[idx + 1] = 100;
                    bgra[idx + 2] = 238;
                    bgra[idx + 3] = 255;
                } else {
                    // Smooth midnight-to-ember gradient disc
                    let t = (x as f32 + y as f32) / (2.0 * size as f32);
                    let r = (14.0 + t * 28.0) as u8;
                    let g = (18.0 + t * 8.0) as u8;
                    let b = (34.0 + (1.0 - t) * 18.0) as u8;
                    bgra[idx] = b;
                    bgra[idx + 1] = g;
                    bgra[idx + 2] = r;
                    bgra[idx + 3] = 255;
                }
            }
        }
    }

    // Build standard Windows ICO (1 image: 256x256 32-bit BGRA DIB + AND mask)
    let and_mask_row_bytes = ((w + 31) / 32) * 4;
    let and_mask_size = and_mask_row_bytes * h;
    let dib_header_size: u32 = 40;
    let image_data_size = dib_header_size + (bgra.len() as u32) + (and_mask_size as u32);

    let mut f = File::create(path)?;
    // ICONDIR (6 bytes)
    f.write_all(&0u16.to_le_bytes())?; // reserved
    f.write_all(&1u16.to_le_bytes())?; // type = ICO
    f.write_all(&1u16.to_le_bytes())?; // count = 1

    // ICONDIRENTRY (16 bytes)
    f.write_all(&[0u8])?; // 0 means 256 width
    f.write_all(&[0u8])?; // 0 means 256 height
    f.write_all(&[0u8])?; // color count
    f.write_all(&[0u8])?; // reserved
    f.write_all(&1u16.to_le_bytes())?; // planes
    f.write_all(&32u16.to_le_bytes())?; // bit count
    f.write_all(&image_data_size.to_le_bytes())?;
    f.write_all(&22u32.to_le_bytes())?; // offset = 6 + 16

    // BITMAPINFOHEADER (40 bytes)
    f.write_all(&dib_header_size.to_le_bytes())?;
    f.write_all(&(size as i32).to_le_bytes())?;
    f.write_all(&((size * 2) as i32).to_le_bytes())?; // height * 2 for XOR + AND
    f.write_all(&1u16.to_le_bytes())?; // planes
    f.write_all(&32u16.to_le_bytes())?; // bpp
    f.write_all(&0u32.to_le_bytes())?; // BI_RGB
    f.write_all(&(bgra.len() as u32).to_le_bytes())?;
    f.write_all(&0i32.to_le_bytes())?;
    f.write_all(&0i32.to_le_bytes())?;
    f.write_all(&0u32.to_le_bytes())?;
    f.write_all(&0u32.to_le_bytes())?;

    // XOR bitmap (BGRA) + zeroed AND mask
    f.write_all(&bgra)?;
    f.write_all(&vec![0u8; and_mask_size])?;
    Ok(())
}

fn main() {
    #[cfg(windows)]
    {
        let out_dir = std::env::var("OUT_DIR").unwrap();
        let ico_path = Path::new(&out_dir).join("rusty_player.ico");
        let _ = generate_rusty_ico(&ico_path);

        let mut res = winresource::WindowsResource::new();
        res.set("ProductName", "Rusty Player");
        res.set("FileDescription", "Rusty Player — Fast Rust Media Player");
        if ico_path.exists() {
            res.set_icon(ico_path.to_str().unwrap());
        }
        let _ = res.compile();
    }
}
