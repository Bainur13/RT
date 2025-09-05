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
pub struct Cone {
    pub mat: Matrix,
    pub materia: Materia,
    pub min: f32,
    pub max: f32,
    pub closed: bool,
    pub radius: f32,
}

impl Cone {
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

    pub fn create_cone(s_splitted: Vec<&str>, mat_vec: &Vec<Materia>) -> Self {
        let coord_vec: Vec<f32> = s_splitted[1]
            .split(",")
            .map(|x| x.parse().unwrap())
            .collect();
        let orient_vec: Vec<f32> = s_splitted[2]
            .split(",")
            .map(|x| x.parse().unwrap())
            .collect();
        let radius: f32 = s_splitted[3].parse().unwrap();
        let height: f32 = s_splitted[4].parse().unwrap();
        let id_materia: usize = s_splitted[5].parse().unwrap();

        let coord = point(coord_vec[0], coord_vec[1], coord_vec[2]);
        let orient = vector(orient_vec[0], orient_vec[1], orient_vec[2]);

        // Ajout du scaling pour le radius et la hauteur
        let scale = Matrix::scaling(radius, height / 2., radius);
        let rot_x = Matrix::rotation_x(orient.x);
        let rot_y = Matrix::rotation_y(orient.y);
        let rot_z = Matrix::rotation_z(orient.z);
        let trans = Matrix::translation(coord.x, coord.y, coord.z);
        
        // Inclure le scaling dans la matrice de transformation
        let matrix = &trans * &(&rot_z * &(&rot_y * &(&rot_x * &scale)));
            
        Self {
            mat: matrix,
            materia: mat_vec[id_materia].clone(),
            min: -1.,       // Espace local unitaire
            max: 1.,        // Espace local unitaire
            closed: true, 
            radius: 1.,     // Espace local unitaire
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

        if self.closed && (object_p.y >= self.max - EPSILON) && (dist <= object_p.y.abs().powi(2)) {
            let object_normal = vector(0., 1., 0.);
            let mut world_normal = &inverse.transpose() * &object_normal;
            world_normal.w = 0.0;
            return normalize(&world_normal);
        } 
        
        if self.closed && (object_p.y <= self.min + EPSILON) && (dist <= object_p.y.abs().powi(2)) {
            let object_normal = vector(0., -1., 0.);
            let mut world_normal = &inverse.transpose() * &object_normal;
            world_normal.w = 0.0;
            return normalize(&world_normal);
        }
        
        // Normale sur la surface du cône
        let object_normal = vector(object_p.x, -object_p.y.signum() * dist.sqrt(), object_p.z);
        let mut world_normal = &inverse.transpose() * &object_normal;
        world_normal.w = 0.0;
        normalize(&world_normal)
    }

    fn check_cap(&self, ray: &Ray, t: f32, y: f32) -> bool {
        let x = ray.origin.x + t * ray.direction.x;
        let z = ray.origin.z + t * ray.direction.z;
        (x.powi(2) + z.powi(2)) <= y.abs().powi(2)
    }

    fn intersect_caps(&self, ray: &Ray, vec_intersec: &mut Vec<Intersection>) {
        if !self.closed || ray.direction.y.abs() < EPSILON {
        return;
        }
        let mut t = (self.min - ray.origin.y) / ray.direction.y;
        if self.check_cap(ray, t, self.min) {
            vec_intersec.push(Intersection {
                object: Object::Cone(self.clone()),
                t: t,
            });
        }
        t = (self.max - ray.origin.y) / ray.direction.y;
        if self.check_cap(ray, t, self.max) {
            vec_intersec.push(Intersection {
                object: Object::Cone(self.clone()),
                t: t,
            });
        }
    }

    pub fn intersect(&self, ray: &Ray, vec_intersec: &mut Vec<Intersection>) {
        let mat_cone_inv = self.mat.try_inversion();
        let r2 = ray.ray_transform(&mat_cone_inv);
        self.intersect_caps(&r2, vec_intersec);
        let dis = match r2.discrim_cone() {
            Some(dis) => dis,
            None => return,
        };
        if dis.a.abs() == 0.0 && dis.b.abs() > 0. {
            vec_intersec.push(Intersection {
                object: Object::Cone(self.clone()),
                t: -dis.c / (2. * dis.b),
            });
            return;
        };

        let mut t1 = (-(dis.b) - dis.result.abs().sqrt()) / (2.0 * dis.a);
        let mut t2 = (-(dis.b) + dis.result.abs().sqrt()) / (2.0 * dis.a);
        if t1 > t2 {
            swap(&mut t1, &mut t2)
        }
        let y0 = r2.origin.y + t1 * r2.direction.y;
        if self.min < y0 && y0 < self.max {
            vec_intersec.push(Intersection {
                object: Object::Cone(self.clone()),
                t: t1,
            });
        }
        let y1 = r2.origin.y + t2 * r2.direction.y;
        if self.min < y1 && y1 < self.max {
            vec_intersec.push(Intersection {
                object: Object::Cone(self.clone()),
                t: t2,
            });
        }
    }

    pub fn comp(&self, inter: &Intersection, ray: &Ray) -> Comp {
        Comp::comp_cone(self, inter, ray)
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
