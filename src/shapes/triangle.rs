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

pub struct Triangle {
    pub p1: Tuple,
    pub p2: Tuple,
    pub p3: Tuple,
    pub e1: Tuple,
    pub e2: Tuple,
    pub materia: Materia,
    pub normal: Tuple,
    pub mat: Matrix,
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

impl Triangle {
    pub fn new(p1: &Tuple, p2: &Tuple, p3: &Tuple) -> Self {
        Self {
            p1: p1.clone(),
            p2: p2.clone(),
            p3: p3.clone(),
            e1: p2 - p1,
            e2: p3 - p1,
            normal: { normalize(&cross(&(p2 - p1), &(p3 - p1))) },
            materia: Materia::default(),
            mat: Matrix::identity(),
        }
    }

    pub fn create_triangle(s_splitted: Vec<&str>, mat_vec: &[Materia]) -> Self {
        let coord_p1_vec: Vec<f32> = s_splitted[1]
            .split(",")
            .map(|x| x.parse().unwrap())
            .collect();
        let coord_p2_vec: Vec<f32> = s_splitted[2]
            .split(",")
            .map(|x| x.parse().unwrap())
            .collect();
        let coord_p3_vec: Vec<f32> = s_splitted[3]
            .split(",")
            .map(|x| x.parse().unwrap())
            .collect();
        let id_materia: usize = s_splitted[4].parse().unwrap();

        let coord_p1 = point(coord_p1_vec[0], coord_p1_vec[1], coord_p1_vec[2]);
        let coord_p2 = point(coord_p2_vec[0], coord_p2_vec[1], coord_p2_vec[2]); // ✅ Corrigé
        let coord_p3 = point(coord_p3_vec[0], coord_p3_vec[1], coord_p3_vec[2]); // ✅ Corrigé

        Self {
            e1: &coord_p2 - &coord_p1,
            e2: &coord_p3 - &coord_p1,
            normal: normalize(&cross(&(&coord_p2 - &coord_p1), &(&coord_p3 - &coord_p1))),
            p1: coord_p1,
            p2: coord_p2,
            p3: coord_p3,
            materia: mat_vec[id_materia].clone(),
            mat: Matrix::identity(),
        }
    }

    pub fn set_transform(&mut self, mat_transf: &Matrix) {
        self.mat = mat_transf * &(self.mat);
    }

    pub fn set_materia(&mut self, new_mat: &Materia) {
        self.materia = new_mat.clone();
    }

    pub fn normal_at(&self) -> Tuple {
        self.normal.clone()
    }

    pub fn intersect(&self, ray: &Ray, vec_intersec: &mut Vec<Intersection>) {
        let dir_cross_e2 = cross(&ray.direction, &self.e2);
        let det = dot(&self.e1, &dir_cross_e2);

        if det.abs() < EPSILON {
            return;
        }

        let f = 1.0 / det;
        let p1_to_origin = &ray.origin - &self.p1;
        let u = f * dot(&p1_to_origin, &dir_cross_e2);
        if u < 0. || u > 1. {
            return;
        }

        let origin_cross_e1 = cross(&p1_to_origin, &self.e1);
        let v = f * dot(&ray.direction, &origin_cross_e1);
        if v < 0. || (u + v) > 1. {
            return;
        }

        vec_intersec.push(Intersection {
            t: f * dot(&self.e2, &origin_cross_e1),
            object: Object::Triangle(self.clone()),
        });
    }

    pub fn comp(&self, inter: &Intersection, ray: &Ray) -> Comp {
        Comp::comp_triangle(self, inter, ray)
    }

    pub fn pattern_at(&self, pos: &Tuple, pat: &Pattern) -> Color {
        let obj_point = pos.clone();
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
