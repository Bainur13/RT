use crate::mlx::bindings::*;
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
        })
    }

    pub fn setup_hooks(&self) {
        unsafe {
            mlx_key_hook(self.win_ptr, exit_key, self as *const _ as *mut c_void);
            mlx_hook(
                self.win_ptr,
                17,
                0,
                exit_window,
                self as *const _ as *mut c_void,
            );
            // Expose (12) / ExposureMask (1 << 15): redraw the stored image without re-rendering
            mlx_hook(
                self.win_ptr,
                12,
                1 << 15,
                expose_window,
                self as *const _ as *mut c_void,
            );
        }
    }
}
