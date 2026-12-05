use crate::PI;
use crate::image::colors::*;
use crate::maths::matrix::*;
use crate::maths::tuples::*;
use crate::shapes::object::*;

use noise::*;
use rand::Rng;

#[derive(Clone, Debug, PartialEq)]

pub enum Patterntype {
    Stripe,
    Square,
    Gradient,
    Ring,
    Perlin,
}

#[derive(Clone, Debug, PartialEq)]

pub struct Pattern {
    pub a: Color,
    pub b: Color,
    pub mat: Matrix,
    pub t: Patterntype,
}

impl Pattern {
    pub fn default() -> Self {
        Self {
            a: Color::new(0., 0., 0.),
            b: Color::new(1.0, 1.0, 1.0),
            mat: Matrix::identity(),
            t: Patterntype::Stripe,
        }
    }

    pub fn new(a: Color, b: Color, mat: Matrix, t: Patterntype) -> Self {
        Self {
            a: a,
            b: b,
            mat: mat,
            t: t,
        }
    }

    pub fn create_pattern(spl_spa: Vec<&str>) -> Pattern {
        let c1: Vec<i32> = spl_spa[1].split(",").map(|x| x.parse().unwrap()).collect();
        let c2: Vec<i32> = spl_spa[2].split(",").map(|x| x.parse().unwrap()).collect();
        let orient_vec: Vec<f32> = spl_spa[3]
            .split(",")
            .map(|x| x.parse().unwrap())
            .collect();
        let scale_n : f32 = spl_spa[4].parse().unwrap();  
        let orient = vector(orient_vec[0], orient_vec[1], orient_vec[2]);


        let scale = Matrix::scaling(scale_n, 1., 1.);
        let rot_x = Matrix::rotation_x(orient.x);
        let rot_y = Matrix::rotation_y(orient.y);
        let rot_z = Matrix::rotation_z(orient.z);

        let matrix = &rot_z * &(&rot_y * &(&rot_x * &scale));

        let pattern = match spl_spa[5] {
            "Stripe" => Patterntype::Stripe,
            "Perlin" => Patterntype::Perlin,
            "Gradient" => Patterntype::Gradient,
            "Ring" => Patterntype::Ring,
            "Square" => Patterntype::Square,
            _ => panic!("Invalid Pattern in parsing"),
        };
        return Pattern::new(Color::new_vec(c1), Color::new_vec(c2), matrix,pattern);
    }

    pub fn set_pattern_transform(&mut self, mat: &Matrix) {
        self.mat = &self.mat * mat;
    }

    pub fn compute_pattern(&self, obj: &Object, world_p: &Tuple) -> Color {
        obj.pattern_at(world_p, self)
    }

    pub fn square_at(&self, point: &Tuple) -> Color {
        if (point.x.floor() + point.y.floor() + point.z.floor()) % 2.0 == 0. {
            self.a.clone()
        } else {
            self.b.clone()
        }
    }

    pub fn stripe_at(&self, pos: &Tuple) -> Color {
        if (pos.x.floor() as i32) % 2 == 0 {
            self.a.clone()
        } else {
            self.b.clone()
        }
    }

    pub fn ring_at(&self, point: &Tuple) -> Color {
        if ((point.x.powf(2.0) + point.z.powf(2.0)).sqrt().floor() as i32) % 2 == 0 {
            self.a.clone()
        } else {
            self.b.clone()
        }
    }

    pub fn gradient_at(&self, point: &Tuple) -> Color {
        let d = normalize(&vector(point.x, point.y, point.z));
        let u: f32 = (d.z.atan2(d.x) + PI) / (2.0 * PI);
        let v: f32 = d.y.clamp(-1., 1.).acos() / PI;

        let t = (u + v) / 2.0;

        let smooth_t = t * t * (3.0 - 2.0 * t);

        let r = self.a.r + (self.b.r - self.a.r) * smooth_t;
        let g = self.a.g + (self.b.g - self.a.g) * smooth_t;
        let b = self.a.b + (self.b.b - self.a.b) * smooth_t;
        Color::new(r, g, b)
    }

    pub fn perlin_at(&self, point: &Tuple) -> Color {
        let perlin = Perlin::new(rand::rng().random_range(1..2));
        let scale = 5.0; // Plus petit = plus doux
        let n = perlin.get([
            (point.x as f64) * scale,
            (point.y as f64) * scale,
            (point.z as f64) * scale,
        ]);
        let t = ((n + 1.0) / 2.0) as f32; // t ∈ [0,1]
        let r = self.a.r + (self.b.r - self.a.r) * t;
        let g = self.a.g + (self.b.g - self.a.g) * t;
        let b = self.a.b + (self.b.b - self.a.b) * t;
        Color::new(r, g, b)
    }
}
