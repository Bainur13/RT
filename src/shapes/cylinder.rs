use std::f32::INFINITY;

use crate::EPSILON;
use crate::compute::comp::*;
use crate::compute::rays::*;
use crate::image::colors::*;
use crate::image::materia::*;
use crate::image::pattern::*;
use crate::maths::matrix::*;
use crate::maths::tuples::*;
use crate::shapes::object::*;
use std::mem::swap;

#[derive(Clone, Debug, PartialEq)]
pub struct Cylinder {
    pub mat: Matrix,
    pub materia: Materia,
    pub min: f32,
    pub max: f32,
    pub closed: bool,
    pub radius: f32,
}

impl Cylinder {
    pub fn new() -> Self {
        Self {
            mat: Matrix::identity(),
            materia: Materia::default(),
            min: -INFINITY,
            max: INFINITY,
            closed: false,
            radius: 1.,
        }
    }

    pub fn create_cylinder(s_splitted: Vec<&str>, mat_vec: &Vec<Materia>) -> Self {
        let coord_vec: Vec<f32> = s_splitted[1]
            .split(",")
            .map(|x| x.parse().unwrap())
            .collect();
        let orient_vec: Vec<f32> = s_splitted[2]
            .split(",")
            .map(|x| x.parse().unwrap())
            .collect();
        let diameter: f32 = s_splitted[3].parse().unwrap();
        let height: f32 = s_splitted[4].parse().unwrap();
        let id_materia: usize = s_splitted[5].parse().unwrap();

        let coord = point(coord_vec[0], coord_vec[1], coord_vec[2]);
        let orient = vector(orient_vec[0], orient_vec[1], orient_vec[2]);

        let scale = Matrix::scaling(diameter / 2., height / 2., diameter / 2.);
        let rot_x = Matrix::rotation_x(orient.x);
        let rot_y = Matrix::rotation_y(orient.y);
        let rot_z = Matrix::rotation_z(orient.z);
        let trans = Matrix::translation(coord.x, coord.y, coord.z);
        
        let matrix = &trans * &(&rot_z * &(&rot_y * &(&rot_x * &scale)));
            
        Self {
            mat: matrix,
            materia: mat_vec[id_materia].clone(),
            min: -1.0,  // Espace local
            max: 1.0,   // Espace local
            closed: true, 
            radius: 1.0, // Espace local
        }
    }

    pub fn set_transform(&mut self, mat_transf: &Matrix) {
        self.mat = mat_transf * &(self.mat);
    }

    pub fn set_materia(&mut self, new_mat: &Materia) {
        self.materia = new_mat.clone();
    }

    pub fn normal_at(&self, p: &Tuple) -> Tuple {
        let inverse = self.mat.try_inversion();
        let object_p = p * &inverse;
        let dist = object_p.x.powi(2) + object_p.z.powi(2);

        if self.closed && (object_p.y >= self.max - EPSILON) && (dist <= self.radius.powi(2))
        {
            return Self::to_world(&inverse, vector(0., 1., 0.));
        }
        if self.closed && (object_p.y <= self.min + EPSILON) && (dist <= self.radius.powi(2))
        {
            return Self::to_world(&inverse, vector(0., -1., 0.));
        }
        Self::to_world(&inverse, vector(object_p.x, 0., object_p.z))
    }

    // Object-space normal -> world space with the transpose of the inverse
    fn to_world(inverse: &Matrix, object_n: Tuple) -> Tuple {
        let mut world_n = &inverse.transpose() * &object_n;
        world_n.w = 0.;
        normalize(&world_n)
    }

    fn check_cap(&self, ray: &Ray, t: f32) -> bool {
        let x = ray.origin.x + t * ray.direction.x;
        let z = ray.origin.z + t * ray.direction.z;
        return (x.powi(2) + z.powi(2)) <= self.radius.powi(2);
    }

    fn intersect_caps(&self, ray: &Ray, vec_intersec: &mut Vec<Intersection>) {
        if !self.closed || ray.direction.y.abs() < EPSILON {
            return;
        }
        let mut t = (self.min - ray.origin.y) / ray.direction.y;
        if self.check_cap(ray, t) {
            vec_intersec.push(Intersection {
                object: Object::Cylinder(self.clone()),
                t: t,
            });
        }
        t = (self.max - ray.origin.y) / ray.direction.y;
        if self.check_cap(ray, t) {
            vec_intersec.push(Intersection {
                object: Object::Cylinder(self.clone()),
                t: t,
            });
        }
    }

    pub fn intersect(&self, ray: &Ray, vec_intersec: &mut Vec<Intersection>) {
        let mat_cylinder_inv = self.mat.try_inversion();
        let r2 = ray.ray_transform(&mat_cylinder_inv);

        self.intersect_caps(&r2, vec_intersec);
        let dis = match r2.discrim_cylinder(self.radius) {
            Some(dis) => dis,
            None => return,
        };
        let mut t1 = (-(dis.b) - dis.result.sqrt()) / (2.0 * dis.a);
        let mut t2 = (-(dis.b) + dis.result.sqrt()) / (2.0 * dis.a);
        if t1 > t2 {
            swap(&mut t1, &mut t2)
        }
        let y0 = r2.origin.y + t1 * r2.direction.y;
        if self.min < y0 && y0 < self.max {
            vec_intersec.push(Intersection {
                object: Object::Cylinder(self.clone()),
                t: t1,
            });
        }
        let y1 = r2.origin.y + t2 * r2.direction.y;
        if self.min < y1 && y1 < self.max {
            vec_intersec.push(Intersection {
                object: Object::Cylinder(self.clone()),
                t: t2,
            });
        }
    }

    pub fn comp(&self, inter: &Intersection, ray: &Ray) -> Comp {
        Comp::comp_cylinder(self, inter, ray)
    }

    pub fn pattern_at(&self, pos: &Tuple, pat: &Pattern) -> Color {
        let obj_point = normalize(&(pos * &self.mat.try_inversion()));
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
