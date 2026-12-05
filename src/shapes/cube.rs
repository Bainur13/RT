use std::mem::swap;

use crate::EPSILON;
use crate::compute::comp::*;
use crate::compute::rays::*;
use crate::image::colors::*;
use crate::image::materia::*;
use crate::image::pattern::*;
use crate::maths::matrix::*;
use crate::maths::tuples::*;
use crate::shapes::object::*;

#[derive(Clone, Debug, PartialEq)]

pub struct Cube {
    pub mat: Matrix,
    pub materia: Materia,
}

pub fn check_axis(origin: f32, direction: f32, min: f32, max: f32) -> (f32, f32) {
    let tmin_numerator = min - origin;
    let tmax_operator = max - origin;
    let mut tmin: f32;
    let mut tmax: f32;

    if direction.abs() >= EPSILON {
        tmin = tmin_numerator / direction;
        tmax = tmax_operator / direction;
    } else {
        tmin = tmin_numerator / 1. * 10.0f32.powf(10.);
        tmax = tmax_operator / 1. * 10.0f32.powf(10.);
    }

    if tmin > tmax {
        swap(&mut tmin, &mut tmax);
    }
    (tmin, tmax)
}

impl Cube {
    pub fn new() -> Self {
        Self {
            mat: Matrix::identity(),
            materia: Materia::default(),
        }
    }

    pub fn create_cube(s_splitted: Vec<&str>, mat_vec: &[Materia]) -> Self {
        let coord_vec: Vec<f32> = s_splitted[1]
            .split(",")
            .map(|x| x.parse().unwrap())
            .collect();
        let orient_vec: Vec<f32> = s_splitted[2]
            .split(",")
            .map(|x| x.parse().unwrap())
            .collect();
        let scale: f32 = s_splitted[3].parse().unwrap();
        let id_materia: usize = s_splitted[4].parse().unwrap();

        let coord = point(coord_vec[0], coord_vec[1], coord_vec[2]);
        let orient = vector(orient_vec[0], orient_vec[1], orient_vec[2]);

        let rot_x = Matrix::rotation_x(orient.x);
        let rot_y = Matrix::rotation_y(orient.y);
        let rot_z = Matrix::rotation_z(orient.z);
        let trans = Matrix::translation(coord.x, coord.y, coord.z);
        let scale = Matrix::scaling(scale, scale, scale);

        let matrix = &trans * &(&rot_z * &(&rot_y * &(&rot_x * &scale)));

        Self {
            mat: matrix,
            materia: mat_vec[id_materia].clone(),
        }
    }

    pub fn set_transform(&mut self, mat_transf: &Matrix) {
        self.mat = mat_transf * &(self.mat);
    }

    pub fn set_materia(&mut self, new_mat: &Materia) {
        self.materia = new_mat.clone();
    }

    pub fn normal_at(&self, world_point: &Tuple) -> Tuple {
        let inverse = self.mat.try_inversion();
        let object_point = &inverse * world_point;
        let maxc = f32::max(
            f32::max(object_point.x.abs(), object_point.y.abs()),
            object_point.z.abs(),
        );
        let mut object_normal = vector(0., 0., 0.);
        if maxc == object_point.x.abs() {
            object_normal.x = object_point.x;
        } else if maxc == object_point.y.abs() {
            object_normal.y = object_point.y;
        } else {
            object_normal.z = object_point.z;
        }
        // Re-transforme la normale dans l’espace monde
        let mut world_normal = &inverse.transpose() * &object_normal;
        world_normal.w = 0.0;
        normalize(&world_normal)
    }

    pub fn intersect(&self, ray: &Ray, vec_intersec: &mut Vec<Intersection>) {
        let mat_sphere_inv = self.mat.try_inversion();
        let r2 = ray.ray_transform(&mat_sphere_inv);

        let (xtmin, xtmax) = check_axis(r2.origin.x, r2.direction.x, -1., 1.);
        let (ytmin, ytmax) = check_axis(r2.origin.y, r2.direction.y, -1., 1.);
        let (ztmin, ztmax) = check_axis(r2.origin.z, r2.direction.z, -1., 1.);

        let tmin = f32::max(f32::max(xtmin, ytmin), ztmin);
        let tmax = f32::min(f32::min(xtmax, ytmax), ztmax);
        if tmin > tmax {
            return;
        }
        vec_intersec.push(Intersection {
            t: tmin,
            object: Object::Cube(self.clone()),
        });
        vec_intersec.push(Intersection {
            t: tmax,
            object: Object::Cube(self.clone()),
        });
    }

    pub fn comp(&self, inter: &Intersection, ray: &Ray) -> Comp {
        Comp::comp_cube(self, inter, ray)
    }

    pub fn pattern_at(&self, pos: &Tuple, pat: &Pattern) -> Color {
        let obj_point = pos * &self.mat.try_inversion();
        let pattern_p = &pat.mat.try_inversion() * &obj_point;
        match pat.t {
            Patterntype::Gradient => pat.gradient_at(&pattern_p),
            Patterntype::Square => pat.square_at(&pattern_p),
            Patterntype::Stripe => pat.stripe_at(&pattern_p),
            Patterntype::Ring => pat.ring_at(&pattern_p),
            Patterntype::Perlin => pat.perlin_at(&pattern_p),
        }
    }
}

impl Default for Cube {
    fn default() -> Self {
        Self::new()
    }
}
