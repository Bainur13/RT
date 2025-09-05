use rayon::prelude::*;
use rt::image::colors::*;
use rt::mlx::bindings::*;
use rt::mlx::my_mlx::*;
use rt::shapes::world::*;
// use std::time::Instant;
use rt::parse::parsing;

fn put_pixel(win: &Window, x: u32, y: u32, color: u32, xy: (u32, u32)) {
    if (x > xy.1 as u32) || (y > xy.0 as u32) {
        return;
    }
    unsafe {
        // Calcule l'adresse de destination
        let dst = win
            .addr
            .offset((y * win.line_length as u32 + x * (win.bpp as u32 / 8)) as isize);

        // Écrit la couleur à l'adresse calculée
        *(dst as *mut u32) = color;
    }
}

// fn render(win: &Window, cam: &Camera, world: &World) {
//     for y in 0..cam.vsize - 1 {
//         for x in 0..cam.hsize - 1 {
//             let r = cam.ray_for_pixel(x, y);
//             // println!("ray number : {}   origin {:?}     direction {:?}", y, r.origin, r.direction);
//             let color = r.color_at(world);
//             put_pixel(win, x, y, color_to_u32(&color));
//         }
//     }
// }

fn render(win: &Window, world: &World) {
    let pixel_tot = world.camera.vsize * world.camera.hsize;

    let image: Vec<u32> = (0..pixel_tot)
        .into_par_iter()
        .map(|i| {
            let x = i %  world.camera.hsize; // Coordonnée x basée sur la largeur
            let y = i /  world.camera.hsize; // Coordonnée y basée sur la hauteur
            let r =  world.camera.ray_for_pixel(x as u32, y as u32); // Rayon pour le pixel
            let color = r.color_at(world, 5); // Calcul de la couleur

            color_to_u32(&color) // Conversion en u32
        })
        .collect();

    for y in 0.. world.camera.vsize {
        for x in 0.. world.camera.hsize {
            let color = image[(y *  world.camera.hsize + x) as usize];
            put_pixel(win, x as u32, y as u32, color, (world.camera.vsize, world.camera.hsize));
        }
    }
}

fn main() {
    
    let world = match parsing::launch() {
        Some(w) => w, 
        None => return,
    };
    
    let window = match Window::init_mlx(world.x_size, world.y_size) {
        Ok(win) => win,
        Err(err) => {
            eprintln!("Error initializing Mlx : {:?}", err);
            return;
        }
    };

    render(&window, &world);

   
    unsafe {
        mlx_put_image_to_window(window.mlx_ptr, window.win_ptr, window.img_ptr, 0, 0); // Vert
    }

    window.setup_hooks();
    // Boucle principale
    unsafe {
        mlx_loop(window.mlx_ptr);
    }
}
