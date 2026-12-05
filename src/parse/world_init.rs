use crate::image::camera::*;
use crate::image::colors::*;
use crate::image::light::*;
use crate::image::materia::*;
use crate::image::pattern::*;
use crate::shapes::cube::Cube;
use crate::shapes::object::*;
use crate::shapes::plane::Plane;

use crate::shapes::cone::Cone;
use crate::shapes::cylinder::Cylinder;
use crate::shapes::triangle::Triangle;

use crate::parse::utils_check::*;
use crate::shapes::sphere::*;
use crate::shapes::world::World;

fn parse_materia(mat_cont: String) -> Vec<Materia> {
    let mut materia_vec = Vec::new();
    let splitted_content: Vec<&str> = mat_cont.split("\n").filter(|x| !is_empty(x)).collect();
    let mut i = 0;
    while i < splitted_content.len() {
        let mut mat = Materia::default();
        for (j, line) in splitted_content.iter().enumerate().skip(i + 1) {
            let spl_spa: Vec<&str> = line.split(" ").filter(|x| !x.is_empty()).collect();
            match spl_spa[0] {
                "color" => {
                    let c: Vec<i32> = spl_spa[1].split(",").map(|x| x.parse().unwrap()).collect();
                    mat.color = Color::new_vec(c);
                }
                "ambient" => mat.ambient = spl_spa[1].parse().unwrap(),
                "specular" => mat.specular = spl_spa[1].parse().unwrap(),
                "shininess" => mat.shininess = spl_spa[1].parse().unwrap(),
                "reflective" => mat.reflective = spl_spa[1].parse().unwrap(),
                "transparency" => mat.transparency = spl_spa[1].parse().unwrap(),
                "refractive_index" => mat.refractive_index = spl_spa[1].parse().unwrap(),
                "pattern" => {
                    mat.pattern = Pattern::create_pattern(spl_spa);
                    mat.is_pattern = true;
                }
                "}" => {
                    i = j;
                    break;
                }
                _ => {
                    i += 1;
                    continue;
                }
            };
        }
        materia_vec.push(mat);
        i += 1;
    }
    materia_vec
}

fn parse_world(cont: String, mat_vec: Vec<Materia>) -> World {
    let mut w = World::new();
    let mut c = Camera::default();
    let split_cont: Vec<&str> = cont.split("\n").filter(|x| !is_empty(x)).collect();
    let first_line_s: Vec<&str> = split_cont[0].split(" ").filter(|x| !is_empty(x)).collect();
    w.x_size = first_line_s[0].parse().unwrap();
    w.y_size = first_line_s[1].parse().unwrap();
    let mut i = 1;
    while i < split_cont.len() {
        let s_splitted: Vec<&str> = split_cont[i].split(" ").filter(|x| !is_empty(x)).collect();
        match s_splitted[0] {
            "C" => c = Camera::create_camera(s_splitted, w.x_size, w.y_size),
            "L" => w.lights.push(Light::create_light(s_splitted)),
            "sp" => w
                .objects
                .push(Object::Sphere(Sphere::create_sphere(s_splitted, &mat_vec))),
            "pl" => w
                .objects
                .push(Object::Plane(Plane::create_plane(s_splitted, &mat_vec))),
            "cy" => w.objects.push(Object::Cylinder(Cylinder::create_cylinder(
                s_splitted, &mat_vec,
            ))),
            "co" => w
                .objects
                .push(Object::Cone(Cone::create_cone(s_splitted, &mat_vec))),
            "cu" => w
                .objects
                .push(Object::Cube(Cube::create_cube(s_splitted, &mat_vec))),
            "tr" => w.objects.push(Object::Triangle(Triangle::create_triangle(
                s_splitted, &mat_vec,
            ))),
            _ => panic!("Unknown Object check is not good"),
        }
        i += 1;
    }
    w.camera = c;
    w
}

pub fn world_init(files_content: (String, String)) -> World {
    let materia_vec = parse_materia(files_content.1);

    parse_world(files_content.0, materia_vec)
}
