use crate::mlx::bindings::*;
use crate::mlx::effects::sepia;
use std::ffi::CString;
use std::ffi::c_void;

#[derive(Debug)]
pub enum MlxError {
    InitFailed,
    WindowCreationFailed,
}

#[derive(Debug)]
pub struct Window {
    pub mlx_ptr: *mut c_void,
    pub win_ptr: *mut c_void,
    pub img_ptr: *mut c_void,
    pub addr: *mut i8,
    pub bpp: i32,
    pub line_length: i32,
    pub endian: i32,
    pub width: u32,
    pub height: u32,
    // Rendered image, kept so that filters and screenshots never re-render the scene
    pub pixels: Vec<u32>,
    pub sepia: bool,
}

pub const SIZE_X: i32 = 500;
pub const SIZE_Y: i32 = 500;

impl Window {
    pub fn init_mlx(x_size: i32, y_size: i32) -> Result<Self, MlxError> {
        let mut bpp: i32 = 0;
        let mut line_length: i32 = 0;
        let mut endian: i32 = 0;

        let mlx_ptr = unsafe { mlx_init() };
        if mlx_ptr.is_null() {
            eprintln!("Failed to initialize MiniLibX");
            return Err(MlxError::InitFailed);
        }
        let title = CString::new("RT").unwrap();
        let win_ptr = unsafe { mlx_new_window(mlx_ptr, x_size, y_size, title.as_ptr()) };
        if win_ptr.is_null() {
            eprintln!("Failed to create a new window");
            return Err(MlxError::WindowCreationFailed);
        }
        let img_ptr = unsafe { mlx_new_image(mlx_ptr, x_size, y_size) };
        let addr: *mut i8 =
            unsafe { mlx_get_data_addr(img_ptr, &mut bpp, &mut line_length, &mut endian) };
        Ok(Self {
            mlx_ptr,
            win_ptr,
            img_ptr,
            addr,
            bpp,
            line_length,
            endian,
            width: x_size as u32,
            height: y_size as u32,
            pixels: Vec::new(),
            sepia: false,
        })
    }

    // Pixel as shown on screen: the rendered one, filtered if sepia is on
    pub fn shown_pixel(&self, i: usize) -> u32 {
        if self.sepia {
            sepia(self.pixels[i])
        } else {
            self.pixels[i]
        }
    }

    // Copies the stored pixels into the MLX image and puts it in the window
    pub fn display(&self) {
        for y in 0..self.height {
            for x in 0..self.width {
                let i = (y * self.width + x) as usize;
                if i >= self.pixels.len() {
                    return;
                }
                let offset = y * self.line_length as u32 + x * (self.bpp as u32 / 8);
                unsafe {
                    *(self.addr.offset(offset as isize) as *mut u32) = self.shown_pixel(i);
                }
            }
        }
        unsafe {
            mlx_put_image_to_window(self.mlx_ptr, self.win_ptr, self.img_ptr, 0, 0);
        }
    }

    pub fn setup_hooks(&mut self) {
        let param = self as *mut _ as *mut c_void;
        unsafe {
            mlx_key_hook(self.win_ptr, key_press, param);
            mlx_hook(self.win_ptr, 17, 0, exit_window, param);
            // Expose (12) / ExposureMask (1 << 15): redraw the stored image without re-rendering
            mlx_hook(self.win_ptr, 12, 1 << 15, expose_window, param);
        }
    }
}
