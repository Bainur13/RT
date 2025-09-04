use crate::maths::matrix::*;
use std::ops;

const EPSILON: f32 = 0.0001;

#[derive(Debug, Clone, PartialEq)]
pub struct Tuple {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}

impl ops::Add for &Tuple {
    type Output = Tuple;

    fn add(self, other: &Tuple) -> Tuple {
        Tuple {
            x: self.x + other.x,
            y: self.y + other.y,
            z: self.z + other.z,
            w: self.w + other.w, // Vous pouvez ajuster cette ligne selon vos besoins
        }
    }
}

impl ops::Sub for &Tuple {
    type Output = Tuple;

    fn sub(self, other: &Tuple) -> Tuple {
        Tuple {
            x: self.x - other.x,
            y: self.y - other.y,
            z: self.z - other.z,
            w: self.w - other.w, // Vous pouvez ajuster cette ligne selon vos besoins
        }
    }
}

impl ops::Mul<f32> for &Tuple {
    type Output = Tuple;

    fn mul(self, scalar: f32) -> Tuple {
        Tuple {
            x: self.x * scalar,
            y: self.y * scalar,
            z: self.z * scalar,
            w: self.w * scalar, // Vous pouvez ajuster cette ligne selon vos besoins
        }
    }
}

impl ops::Mul<&Matrix> for &Tuple {
    type Output = Tuple;

    fn mul(self, mat: &Matrix) -> Tuple {
        Tuple {
            x: mat.get(0, 0) * self.x
                + mat.get(0, 1) * self.y
                + mat.get(0, 2) * self.z
                + mat.get(0, 3) * self.w,
            y: mat.get(1, 0) * self.x
                + mat.get(1, 1) * self.y
                + mat.get(1, 2) * self.z
                + mat.get(1, 3) * self.w,
            z: mat.get(2, 0) * self.x
                + mat.get(2, 1) * self.y
                + mat.get(2, 2) * self.z
                + mat.get(2, 3) * self.w,
            w: mat.get(3, 0) * self.x
                + mat.get(3, 1) * self.y
                + mat.get(3, 2) * self.z
                + mat.get(3, 3) * self.w,
        }
    }
}

impl ops::Div<f32> for &Tuple {
    type Output = Tuple;

    fn div(self, scalar: f32) -> Tuple {
        Tuple {
            x: self.x / scalar,
            y: self.y / scalar,
            z: self.z / scalar,
            w: self.w / scalar, // Vous pouvez ajuster cette ligne selon vos besoins
        }
    }
}

impl ops::Neg for &Tuple {
    type Output = Tuple;

    fn neg(self) -> Tuple {
        Tuple {
            x: -self.x,
            y: -self.y,
            z: -self.z,
            w: -self.w,
        }
    }
}

pub fn point(x_: f32, y_: f32, z_: f32) -> Tuple {
    Tuple {
        x: x_,
        y: y_,
        z: z_,
        w: 1.0,
    }
}

pub fn vector(x_: f32, y_: f32, z_: f32) -> Tuple {
    Tuple {
        x: x_,
        y: y_,
        z: z_,
        w: 0.,
    }
}

pub fn equal(a: f32, b: f32) -> bool {
    if (a - b).abs() < EPSILON {
        return true;
    } else {
        return false;
    }
}

pub fn magnitude(vec: &Tuple) -> f32 {
    (vec.x * vec.x + vec.y * vec.y + vec.z * vec.z).sqrt()
}

pub fn normalize(vec: &Tuple) -> Tuple {
    let magnitude = magnitude(&vec);

    if magnitude == 0. {
        return vec.clone();
    }
    vec * (1. / magnitude)
}

pub fn dot(vec1: &Tuple, vec2: &Tuple) -> f32 {
    vec1.x * vec2.x + vec1.y * vec2.y + vec1.z * vec2.z
}

pub fn cross(vec1: &Tuple, vec2: &Tuple) -> Tuple {
    Tuple {
        x: vec1.y * vec2.z - vec1.z * vec2.y,
        y: vec1.z * vec2.x - vec1.x * vec2.z,
        z: vec1.x * vec2.y - vec1.y * vec2.x,
        w: 0.,
    }
}

pub fn reflect(in_v: &Tuple, normal: &Tuple) -> Tuple {
    in_v - &(&(normal * 2.0) * dot(in_v, normal))
}
