use rayon::prelude::*;
use rt::image::colors::*;
use rt::mlx::bindings::*;
use rt::mlx::my_mlx::*;
use rt::shapes::world::*;
// use std::time::Instant;
use rt::parse::parsing;

fn put_pixel(win: &Window, x: u32, y: u32, color: u32) {
    if (x > SIZE_X as u32) || (y > SIZE_Y as u32) {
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
            put_pixel(win, x as u32, y as u32, color);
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

    // let mut floor: Plane = Plane::new();
    // // floor.materia.set_pattern(
    // //     Color::new(0., 0., 0.),
    // //     Color::new(1.0, 1.0, 1.0),
    // //     Patterntype::Square,
    // // );
    // // floor.materia.color = Color::new(0.3, 0.3, 1.0);
    // // floor.materia.transparency = 1.0;
    // // floor.materia.reflective = 1.0;
    // // floor.materia.diffuse = 0.2;
    // // floor.materia.ambient = 0.1;
    // // floor.materia.refractive_index = 1.5;
    // let mut wall = Plane::new();
    // wall.set_transform(&(&Matrix::translation(0., 0., 10.) * &Matrix::rotation_x(PI / 2.0)));

    // let mut ceiling = Plane::new();
    // ceiling.set_transform(&Matrix::translation(0., 20., 0.));
    // //     ceiling.materia.set_pattern(
    // //         Color::new(0., 0., 0.),
    // //         Color::new(1.0, 1.0, 1.0),
    // //         Patterntype::Square,
    // // );

    // let mut right = Sphere::new();
    // right.set_transform(&(&Matrix::translation(1.5, -2.5, -0.5) * &Matrix::scaling(1.0, 1.0, 1.0)));

    // // right.materia.set_pattern(
    // //     Color::new(1.0, 0.3, 0.1),
    // //     Color::new(1.0, 1.0, 0.),
    // //     Patterntype::Perlin,
    // // );
    // // right.materia.set_pattern_transform(&Matrix::scaling(0.1, 0.1, 0.1));
    // right.materia.color = Color::new(0.5, 1.0, 0.1);
    // right.materia.diffuse = 0.7;
    // right.materia.specular = 1.0;
    // right.materia.transparency = 1.0;
    // right.materia.refractive_index = 0.;
    // let mut middle = Cube::new();
    // middle.set_transform(&Matrix::translation(0., 1.5, 1.5));
    // // middle.materia.reflective = 0.2;

    // // middle.materia.color = Color::new(0.1, 1.0, 0.5);
    // // middle.materia.diffuse = 0.7;
    // // middle.materia.specular = 1.0;
    // // middle.materia.transparency = 1.0;
    // // middle.materia.refractive_index = 0.;

    // let mut left: Sphere = Sphere::new();
    // left.materia.set_pattern(
    //     Color::new(0., 0.3, 0.1),
    //     Color::new(0.2, 0., 0.5),
    //     Patterntype::Perlin,
    // );

    // left.set_transform(
    //     &(&Matrix::translation(-1.5, 0.33, -0.75) * &Matrix::scaling(0.33, 0.33, 0.33)),
    // );
    // left.materia.color = Color::new(1.0, 0.8, 0.1);
    // left.materia.diffuse = 0.7;
    // left.materia.specular = 1.0;

    // let mut co = Cone::new();
    // co.min = 1.;
    // co.max = 2.;
    // co.closed = true;
    // co.materia.ambient = 0.1;
    // co.set_transform(&Matrix::translation(0.0, 2., 0.0));
    // co.materia.ambient = 0.3;
    // co.materia.set_pattern(
    //     Color::new(0.0, 0., 0.),
    //     Color::new(1., 1., 1.),
    //     Patterntype::Stripe,
    // );
    // let mut world = World::new();
    // world.objects.push(Object::Plane(floor));
    // world.objects.push(Object::Plane(wall));
    // world.objects.push(Object::Plane(ceiling));
    // world.objects.push(Object::Cone(co));

    // // world.objects.push(Object::Sphere(right));
    // // world.objects.push(Object::Cube(middle));
    // // world.objects.push(Object::Sphere(left));

    // world
    //     .lights
    //     .push(Light::new(point(-0.0, 2., -4.0), Color::new(1.0, 1.0, 1.0)));


    // let t = Triangle::new(&point(0.0, 1.0, 0.0), &point(-1.0, 0.0, 0.0), &point(1.0, 0.0, 0.0));
    // let r = Ray::new(point(0.0, 0.5, -2.0), point(0.0, 0.0, 1.0));
    // let mut x  = Vec::new();
    // t.intersect(&r, &mut x);
    // print!("{:?}", x);
    // let mut cam = Camera::new(500, 500, PI / 3.0);
    // cam.transform = view_transform(
    //     point(0.0, 7.0, -10.0),
    //     point(0., 0., 0.),
    //     vector(0., 1.0, 0.),
    // );
    // let start = Instant::now(); // Début de la mesure
    // // render(&window, &cam, &world);
    // let duration = start.elapsed(); // Fin de la mesure
    // println!("Temps d'exécution total : {:?}", duration);
    // println!("end");

   
    unsafe {
        mlx_put_image_to_window(window.mlx_ptr, window.win_ptr, window.img_ptr, 0, 0); // Vert
    }

    window.setup_hooks();
    // Boucle principale
    unsafe {
        mlx_loop(window.mlx_ptr);
    }
}

// fn main() { // tests for world
//     let new_world = World::default();
//     let ray = Ray {
//         origin: point(0., 0., -5.0),
//         direction: vector(0., 0., 1.0),
//     };
//     let xs = ray.intersect_world(&new_world);
//     for intersection in &xs {
//         println!("t: {}", intersection.t);
//     }
// }

// fn main() { // tests for computation
//     // let ray = Ray {
//     //     origin: point(0., 0., 0.75),
//     //     direction: vector(0., 0., -1.0),
//     // };
//     // let mut world = World::default();
//     // if let Object::Sphere(ref mut sphere) = world.objects[0] {
//     //     sphere.materia.ambient = 1.0; // Modify the ambient property
//     //     println!("{:?}", sphere.materia.color);
//     // }
//     // if let Object::Sphere(ref mut sphere) = world.objects[1] {
//     //     sphere.materia.ambient = 1.0; // Modify the ambient property
//     //     println!("{:?}", sphere.materia.color);
//     // }
//     // let i = ray.color_at(&world);
//     // println!("{:?}", i);

//     // let from = point(1.0, 3.0, 2.0);
//     // let to = point(4.0, -2.0, 8.0);
//     // let up = vector(1.0, 1.0, 0.);

//     // let t = view_transform(from, to, up);
//     // println!("{:?}", t);

//     let c = Camera::new(201, 101, PI/2.0);
// }

// BASIC CALCUL FUNCTION TESTS
// assert_eq!(&point(3.0, -2.0, 5.0) + &vector(-2.0, 3.0, 1.0), point(1.0, 1.0, 6.0));
// println!("---------ADD TEST GOOD----------");
// assert_eq!(&point(3.0, 2.0, 1.0) - &vector(5.0, 6.0, 7.0), point(-2.0, -4.0, -6.0));
// println!("---------SUB TEST GOOD----------");
// assert_eq!(-&Tuple{x:1.0,y:-2.0,z:3.0,w:-4.0,}, Tuple{x:-1.0,y:2.0,z:-3.0,w:4.0,});
// println!("---------NEG TEST GOOD----------");
// assert_eq!(&Tuple{x:1.0,y:-2.0,z:3.0,w:-4.0,} * 3.5, Tuple{x:3.5,y:-7.0,z:10.5,w:-14.0,});
// assert_eq!(&Tuple{x:1.0,y:-2.0,z:3.0,w:-4.0,} * 0.5, Tuple{x:0.5,y:-1.0,z:1.5,w:-2.0,});
// println!("---------MUL TESTS GOOD----------");
// assert_eq!(&Tuple{x:1.0,y:-2.0,z:3.0,w:-4.0,} / 2.0, Tuple{x:0.5,y:-1.0,z:1.5,w:-2.0,});
// println!("---------DIV TEST GOOD----------");
// assert_eq!(magnitude(&vector(1.0, 0., 0.)), 1.0);
// assert_eq!(magnitude(&vector(0., 1.0, 0.)), 1.0);
// assert_eq!(magnitude(&vector(0., 0., 1.0)), 1.0);
// assert_eq!(magnitude(&vector(1.0, 2.0, 3.0)), 14.0_f32.sqrt());
// assert_eq!(magnitude(&vector(-1.0, -2.0, -3.0)), 14.0_f32.sqrt());
// println!("---------MAGN TESTS GOOD----------");
// assert_eq!(normalize(&vector(4.0, 0., 0.)), vector(1.0, 0., 0.));
// println!("---------NORM TESTS GOOD----------");
// assert_eq!(dot(&vector(1.0, 2.0, 3.0), &vector(2.0, 3.0, 4.0)), 20.);
// println!("---------DOTP TESTS GOOD----------");
// assert_eq!(cross(&vector(1.0, 2.0, 3.0), &vector(2.0, 3.0, 4.0)), vector(-1.0,2.0,-1.0));
// assert_eq!(cross(&vector(2.0, 3.0, 4.0), &vector(1.0, 2.0, 3.0)), vector(1.0,-2.0,1.0));
// println!("---------CROSS TESTS GOOD----------");

// println!("\x1b[32m---------EVERYTHING GOOD----------\x1b[0m");
