use crate::image::colors::*;
use crate::image::light::*;
use crate::maths::matrix::*;
use crate::maths::tuples::*;
use crate::image::camera::*;
use crate::shapes::object::*;
use crate::shapes::sphere::*;

#[derive(Clone, Debug)]

pub struct World {
    pub objects: Vec<Object>,
    pub lights: Vec<Light>,
    pub camera: Camera,
    pub x_size: i32,
    pub y_size: i32,
}

impl World {
    pub fn new() -> Self {
        Self {
            objects: vec![],
            lights: vec![],
            x_size: 500,
            y_size: 500,
            camera: Camera::default(),
        }
    }

    pub fn default() -> Self {
        let new_light = Light {
            intensity: Color {
                r: 1.0,
                g: 1.0,
                b: 1.0,
            },
            position: point(-10., 10., -10.),
        };
        let mut sphere1 = Sphere::new();
        sphere1.materia.color = Color {
            r: 0.8,
            g: 1.0,
            b: 0.6,
        };
        sphere1.materia.diffuse = 0.7;
        sphere1.materia.specular = 0.2;

        let mut sphere2 = Sphere::new();
        sphere2.set_transform(&Matrix::scaling(0.5, 0.5, 0.5));

        let mut obj_vec = Vec::new();
        obj_vec.push(Object::Sphere(sphere1));
        obj_vec.push(Object::Sphere(sphere2));

        Self {
            lights: vec![new_light],
            objects: obj_vec,
            x_size: 500,
            y_size: 500,
            camera: Camera::default(),
        }
    }
}
