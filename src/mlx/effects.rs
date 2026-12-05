use std::fs::{File, OpenOptions};
use std::io::{self, Write};
use std::time::{SystemTime, UNIX_EPOCH};

// Pixels are stored as 0xAARRGGBB, the format MiniLibX expects
fn channels(pixel: u32) -> (u32, u32, u32) {
    ((pixel >> 16) & 0xFF, (pixel >> 8) & 0xFF, pixel & 0xFF)
}

// Sepia filter: each output channel is a weighted sum of the input channels,
// clamped to 255 (standard sepia matrix)
pub fn sepia(pixel: u32) -> u32 {
    let (r, g, b) = channels(pixel);
    let (r, g, b) = (r as f32, g as f32, b as f32);
    let nr = (0.393 * r + 0.769 * g + 0.189 * b).min(255.) as u32;
    let ng = (0.349 * r + 0.686 * g + 0.168 * b).min(255.) as u32;
    let nb = (0.272 * r + 0.534 * g + 0.131 * b).min(255.) as u32;
    (255 << 24) | (nr << 16) | (ng << 8) | nb
}

// Writes the image as a binary PPM (P6): a text header "P6 width height 255"
// followed by 3 bytes (r, g, b) per pixel. Returns the name of the file written.
pub fn save_ppm(pixels: &[u32], width: u32, height: u32) -> io::Result<String> {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let mut data = format!("P6\n{width} {height}\n255\n").into_bytes();
    for &p in pixels {
        let (r, g, b) = channels(p);
        data.extend_from_slice(&[r as u8, g as u8, b as u8]);
    }
    let (name, mut file) = create_unique_file(stamp)?;
    file.write_all(&data)?;
    Ok(name)
}

// create_new fails if the file already exists, so two saves in the same second never
// overwrite each other: the second one gets a _1 suffix, the next _2, and so on
fn create_unique_file(stamp: u64) -> io::Result<(String, File)> {
    for n in 0..1000 {
        let name = match n {
            0 => format!("screenshot_{stamp}.ppm"),
            _ => format!("screenshot_{stamp}_{n}.ppm"),
        };
        match OpenOptions::new().write(true).create_new(true).open(&name) {
            Ok(file) => return Ok((name, file)),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
    }
    Err(io::Error::other(
        "too many screenshots with the same timestamp",
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sepia_keeps_black_and_clamps_white() {
        assert_eq!(sepia(0xFF000000), 0xFF000000);
        assert_eq!(sepia(0xFFFFFFFF), 0xFFFFFFEE);
    }
}
