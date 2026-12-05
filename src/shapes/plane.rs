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
pub struct Plane {
    pub mat: Matrix,
    pub materia: Materia,
}

impl Plane {
    pub fn new() -> Self {
        Self {
            mat: Matrix::identity(),
            materia: Materia::default(),
        }
    }

    pub fn create_plane(s_splitted: Vec<&str>, mat_vec: &[Materia]) -> Self {
        let coord_vec: Vec<f32> = s_splitted[1]
            .split(",")
            .map(|x| x.parse().unwrap())
            .collect();
        let orient_vec: Vec<f32> = s_splitted[2]
            .split(",")
            .map(|x| x.parse().unwrap())
            .collect();
        let id_materia: usize = s_splitted[3].parse().unwrap();

        let coord = point(coord_vec[0], coord_vec[1], coord_vec[2]);
        let orient = vector(orient_vec[0], orient_vec[1], orient_vec[2]);

        let rot_x = Matrix::rotation_x(orient.x);
        let rot_y = Matrix::rotation_y(orient.y);
        let rot_z = Matrix::rotation_z(orient.z);
        let trans = Matrix::translation(coord.x, coord.y, coord.z);

        let matrix = &trans * &(&rot_z * &(&rot_y * &rot_x));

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

    pub fn intersect(&self, ray: &Ray, vec_intersec: &mut Vec<Intersection>) {
        let mat_sphere_inv = self.mat.try_inversion();
        let r2 = ray.ray_transform(&mat_sphere_inv);
        if r2.direction.y.abs() < EPSILON {
            return;
        }
        vec_intersec.push(Intersection {
            t: (-&r2.origin.y) / r2.direction.y,
            object: Object::Plane(self.clone()),
        });
    }

    pub fn normal_at(&self, _point: Tuple) -> Tuple {
        let local_normal = vector(0., 1.0, 0.);
        let mut world_normal = &self.mat.try_inversion().transpose() * &local_normal;
        world_normal.w = 0.;
        normalize(&world_normal)
    }

    pub fn comp(&self, inter: &Intersection, ray: &Ray) -> Comp {
        Comp::comp_plane(self, inter, ray)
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

impl Default for Plane {
    fn default() -> Self {
        Self::new()
    }
}
