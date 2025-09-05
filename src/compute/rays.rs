use crate::compute::comp::*;
use crate::image::colors::*;
use crate::image::light::*;
use crate::maths::matrix::*;
use crate::maths::tuples::*;
use crate::shapes::object::*;
use crate::shapes::world::*;

use std::f32::EPSILON;
use std::vec;

#[derive(Debug)]
pub struct Ray {
    pub origin: Tuple,
    pub direction: Tuple,
}

#[derive(Debug)]
pub struct Discriminant {
    pub a: f32,
    pub b: f32,
    pub c: f32,
    pub result: f32,
}

#[derive(Debug, PartialEq, Clone)]
pub struct Intersection {
    pub object: Object,
    pub t: f32,
}

#[derive(Debug)]
pub enum IntersectionError {
    InvalidIntersection,
}

impl Ray {
    pub fn new(orig: Tuple, direct: Tuple) -> Self {
        Self {
            origin: orig,
            direction: direct,
        }
    }

    pub fn position(&self, t: f32) -> Tuple {
        &(self.origin) + &(&(self.direction) * t)
    }

    pub fn discrim_sphere(&self) -> Discriminant {
        let sphere_to_ray = &(self.origin) - &point(0., 0., 0.);

        let mut discrim = Discriminant {
            a: dot(&(self.direction), &(self.direction)),
            b: 2.0 * dot(&(self.direction), &sphere_to_ray),
            c: dot(&sphere_to_ray, &sphere_to_ray) - 1.0,
            result: 0.,
        };
        discrim.result = discrim.b.powi(2) - 4.0 * discrim.a * discrim.c;
        discrim
    }

    pub fn discrim_cylinder(&self, radius: f32) -> Option<Discriminant> {
        let a = self.direction.x.powf(2.) + self.direction.z.powf(2.);
        if a < EPSILON {
            return None;
        }
        let b = 2. * self.origin.x * self.direction.x + 2. * self.origin.z * self.direction.z;
        let c = self.origin.x.powf(2.) + self.origin.z.powf(2.) - radius.powi(2);
        let res = b.powf(2.) - 4. * a * c;
        if res < 0. {
            return None;
        }
        return Some(Discriminant {
            a: a,
            b: b,
            c: c,
            result: res,
        });
    }

    pub fn discrim_cone(&self) -> Option<Discriminant> {
        let a = self.direction.x.powf(2.) - self.direction.y.powf(2.) + self.direction.z.powf(2.);
        let b = 2. * self.origin.x * self.direction.x - 2. * self.origin.y * self.direction.y
            + 2. * self.origin.z * self.direction.z;

        if a.abs() < EPSILON && b.abs() < EPSILON {
            return None;
        }
        let c = self.origin.x.powf(2.) - self.origin.y.powf(2.) + self.origin.z.powf(2.);
        let res = b.powf(2.) - 4. * a * c;
        if res < 0. {
            return None;
        }

        return Some(Discriminant {
            a: a,
            b: b,
            c: c,
            result: res,
        });
    }

    pub fn intersect_world(&self, world: &World) -> Vec<Intersection> {
        let mut vec_intersec: Vec<Intersection> = vec![];

        for elem in &world.objects {
            elem.intersect(self, &mut vec_intersec);
        }
        vec_intersec.sort_by(|a, b| a.t.partial_cmp(&b.t).unwrap_or(std::cmp::Ordering::Equal));
        vec_intersec
    }

    pub fn ray_transform(&self, mat: &Matrix) -> Self {
        Ray {
            direction: &(self.direction) * mat,
            origin: &(self.origin) * mat,
        }
    }

    pub fn color_at(&self, world: &World, remaining: u32) -> Color {
        let mut xs = self.intersect_world(world);
        let hit = match hit(&mut xs) {
            Ok(i) => i,
            Err(_) => {
                return Color {
                    r: 0.,
                    g: 0.,
                    b: 0.,
                };
            }
        };
        let c = hit.prepare_computation(self, &xs);
        shade_hit(world, &c, remaining)
    }
}

impl Intersection {
    pub fn prepare_computation(&self, ray: &Ray, xs: &Vec<Intersection>) -> Comp {
        let mut new_comp = self.object.comp(self, ray);
        new_comp.calcul_transparency(xs);
        new_comp
    }
}

pub fn hit(vec_intersec: &mut Vec<Intersection>) -> Result<Intersection, IntersectionError> {
    for elem in vec_intersec {
        if elem.t >= 0. {
            return Ok(Intersection {
                t: elem.t,
                object: elem.object.clone(),
            });
        }
    }
    return Err(IntersectionError::InvalidIntersection);
}
