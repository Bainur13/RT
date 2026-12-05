use rayon::prelude::*;
use rt::image::colors::*;
use rt::mlx::bindings::*;
use rt::mlx::my_mlx::*;
use rt::shapes::world::*;
// use std::time::Instant;
use rt::parse::parsing;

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

fn render(world: &World) -> Vec<u32> {
    let pixel_tot = world.camera.vsize * world.camera.hsize;

    (0..pixel_tot)
        .into_par_iter()
        .map(|i| {
            let x = i % world.camera.hsize; // Coordonnée x basée sur la largeur
            let y = i / world.camera.hsize; // Coordonnée y basée sur la hauteur
            let r = world.camera.ray_for_pixel(x, y); // Rayon pour le pixel
            let color = r.color_at(world, 5); // Calcul de la couleur

            color_to_u32(&color) // Conversion en u32
        })
        .collect()
}

fn main() {
    let world = match parsing::launch() {
        Some(w) => w,
        None => return,
    };

    let mut window = match Window::init_mlx(world.x_size, world.y_size) {
        Ok(win) => win,
        Err(err) => {
            eprintln!("Error initializing Mlx : {:?}", err);
            return;
        }
    };

    // The scene is computed once; expose, sepia and screenshot reuse these pixels
    window.pixels = render(&world);
    window.display();
    println!("Keys: Esc quit | S save image (PPM) | F sepia filter on/off");

    window.setup_hooks();
    // Boucle principale
    unsafe {
        mlx_loop(window.mlx_ptr);
    }
}
