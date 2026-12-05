use crate::mlx::effects::save_ppm;
use crate::mlx::my_mlx::Window;
use libc::free;
use std::os::raw::{c_char, c_int, c_void};
use x11::keysym::*;

unsafe extern "C" {
    // Initialisation de MiniLibX
    pub fn mlx_init() -> *mut c_void;

    // Création d'une fenêtre
    pub fn mlx_new_window(
        mlx_ptr: *mut c_void,
        width: c_int,
        height: c_int,
        title: *const c_char,
    ) -> *mut c_void;

    // Boucle principale
    pub fn mlx_loop(mlx_ptr: *mut c_void) -> c_int;

    // Dessiner un pixel
    pub fn mlx_pixel_put(
        mlx_ptr: *mut c_void,
        win_ptr: *mut c_void,
        x: c_int,
        y: c_int,
        color: c_int,
    ) -> c_int;

    // Gestion des événements
    pub fn mlx_hook(
        win_ptr: *mut c_void,
        x_event: c_int,
        x_mask: c_int,
        funct: extern "C" fn(*mut c_void) -> c_int,
        param: *mut c_void,
    ) -> c_int;

    pub fn mlx_key_hook(
        win_ptr: *mut c_void,
        funct_ptr: extern "C" fn(c_int, *mut c_void) -> c_int,
        param: *mut c_void,
    ) -> c_int;

    pub fn mlx_mouse_hook(
        win_ptr: *mut c_void,
        funct_ptr: extern "C" fn(c_int, c_int, c_int, *mut c_void) -> c_int,
        param: *mut c_void,
    ) -> c_int;

    pub fn mlx_loop_hook(
        mlx_ptr: *mut c_void,
        funct_ptr: extern "C" fn(*mut c_void) -> c_int,
        param: *mut c_void,
    ) -> c_int;

    // Gestion des images
    pub fn mlx_new_image(mlx_ptr: *mut c_void, width: c_int, height: c_int) -> *mut c_void;

    pub fn mlx_get_data_addr(
        img_ptr: *mut c_void,
        bits_per_pixel: *mut c_int,
        size_line: *mut c_int,
        endian: *mut c_int,
    ) -> *mut c_char;

    pub fn mlx_put_image_to_window(
        mlx_ptr: *mut c_void,
        win_ptr: *mut c_void,
        img_ptr: *mut c_void,
        x: c_int,
        y: c_int,
    ) -> c_int;

    // Gestion des couleurs
    pub fn mlx_get_color_value(mlx_ptr: *mut c_void, color: c_int) -> c_int;

    // Gestion des fenêtres
    pub fn mlx_clear_window(mlx_ptr: *mut c_void, win_ptr: *mut c_void) -> c_int;

    pub fn mlx_destroy_window(mlx_ptr: *mut c_void, win_ptr: *mut c_void) -> c_int;

    // Gestion des images
    pub fn mlx_destroy_image(mlx_ptr: *mut c_void, img_ptr: *mut c_void) -> c_int;

    pub fn mlx_destroy_display(mlx_ptr: *mut c_void) -> c_int;

    // Taille de l'écran
    pub fn mlx_get_screen_size(
        mlx_ptr: *mut c_void,
        width: *mut c_int,
        height: *mut c_int,
    ) -> c_int;
}

// Esc: quit / S: save the image as a PPM file / F: toggle the sepia filter
pub extern "C" fn key_press(keycode: c_int, param: *mut c_void) -> c_int {
    let key = keycode as u32;
    if key == XK_Escape {
        exit_window(param);
    }
    let window = unsafe { &mut *(param as *mut Window) };
    if key == XK_s {
        let shown: Vec<u32> = (0..window.pixels.len())
            .map(|i| window.shown_pixel(i))
            .collect();
        match save_ppm(&shown, window.width, window.height) {
            Ok(name) => println!("Image saved to {name}"),
            Err(e) => println!("Error while saving the image : {e}"),
        }
    } else if key == XK_f {
        window.sepia = !window.sepia;
        window.display();
    }
    0
}

pub extern "C" fn expose_window(param: *mut c_void) -> c_int {
    unsafe {
        let window = &*(param as *mut Window);
        mlx_put_image_to_window(window.mlx_ptr, window.win_ptr, window.img_ptr, 0, 0);
    }
    0
}

pub extern "C" fn exit_window(param: *mut c_void) -> c_int {
    unsafe {
        let window = &*(param as *mut Window);

        mlx_clear_window(window.mlx_ptr, window.win_ptr);
        mlx_destroy_window(window.mlx_ptr, window.win_ptr);
        mlx_destroy_image(window.mlx_ptr, window.img_ptr);
        mlx_destroy_display(window.mlx_ptr);
        free(window.mlx_ptr);
        std::process::exit(0); // Quitte le programme
    }
}
