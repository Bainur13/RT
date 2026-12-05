use crate::PI;
use crate::compute::comp::*;
use crate::compute::rays::*;
use crate::image::colors::*;
use crate::image::materia::*;
use crate::image::pattern::*;
use crate::maths::matrix::*;
use crate::maths::tuples::*;
use crate::shapes::object::*;

#[derive(Clone, Debug, PartialEq)]
pub struct Sphere {
    pub mat: Matrix,
    pub materia: Materia,
}

impl Sphere {
    pub fn new() -> Self {
        Self {
            mat: Matrix::identity(),
            materia: Materia::default(),
        }
    }

    pub fn create_sphere(s_splitted: Vec<&str>, mat_vec: &[Materia]) -> Self {
        let coord_vec: Vec<f32> = s_splitted[1]
            .split(",")
            .map(|x| x.parse().unwrap())
            .collect();
        let scale: f32 = s_splitted[2].parse().unwrap();
        let id_materia: usize = s_splitted[3].parse().unwrap();

        let coord = point(coord_vec[0], coord_vec[1], coord_vec[2]);
        let matrix =
            &Matrix::translation(coord.x, coord.y, coord.z) * &Matrix::scaling(scale, scale, scale);
        Self {
            materia: mat_vec[id_materia].clone(),
            mat: matrix,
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
        let object_n = &object_p - &point(0., 0., 0.);
        let mut world_n = &object_n * &(inverse.transpose());
        world_n.w = 0.;
        normalize(&world_n)
    }

    pub fn intersect(&self, ray: &Ray, vec_intersec: &mut Vec<Intersection>) {
        let mat_sphere_inv = self.mat.try_inversion();
        let r2 = ray.ray_transform(&mat_sphere_inv);
        let dis: Discriminant = r2.discrim_sphere();
        if dis.result < 0. {
            return;
        }

        let t1 = Intersection {
            t: (-(dis.b) - dis.result.sqrt()) / (2.0 * dis.a),
            object: Object::Sphere(self.clone()),
        };

        let t2 = Intersection {
            t: (-(dis.b) + dis.result.sqrt()) / (2.0 * dis.a),
            object: Object::Sphere(self.clone()),
        };

        vec_intersec.push(t1);
        vec_intersec.push(t2);
    }

    pub fn comp(&self, inter: &Intersection, ray: &Ray) -> Comp {
        Comp::comp_sphere(self, inter, ray)
    }

    pub fn pattern_square(&self, pos: &Tuple, pat: &Pattern) -> Color {
        // Spherical (u, v) mapping of the direction from the center
        let d = normalize(&vector(pos.x, pos.y, pos.z));
        let u: f32 = (d.z.atan2(d.x) + PI) / (2.0 * PI);
        let v: f32 = d.y.clamp(-1., 1.).acos() / PI;
        if ((u * 10.).floor() + (v * 10.).floor()) % 2.0 == 0. {
            pat.a.clone()
        } else {
            pat.b.clone()
        }
    }

    pub fn pattern_at(&self, pos: &Tuple, pat: &Pattern) -> Color {
        let obj_point = pos * &self.mat.try_inversion();
        let pattern_p = &pat.mat.try_inversion() * &obj_point;
        match pat.t {
            Patterntype::Gradient => pat.gradient_at(&pattern_p),
            Patterntype::Square => self.pattern_square(&obj_point, pat),
            Patterntype::Stripe => pat.stripe_at(&pattern_p),
            Patterntype::Ring => pat.ring_at(&pattern_p),
            Patterntype::Perlin => pat.perlin_at(&pattern_p),
        }
    }
}

impl Default for Sphere {
    fn default() -> Self {
        Self::new()
    }
}
