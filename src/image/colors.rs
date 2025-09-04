use core::panic;
use std::ops;

#[derive(Debug, Clone, PartialEq)]
pub struct Color {
    pub r: f32,
    pub g: f32,
    pub b: f32,
}

impl ops::Add for &Color {
    type Output = Color;

    fn add(self, other: &Color) -> Color {
        Color {
            r: self.r + other.r,
            g: self.g + other.g,
            b: self.b + other.b,
        }
    }
}

impl ops::Sub for &Color {
    type Output = Color;

    fn sub(self, other: &Color) -> Color {
        Color {
            r: self.r - other.r,
            g: self.g - other.g,
            b: self.b - other.b,
        }
    }
}

impl ops::Mul<f32> for &Color {
    type Output = Color;

    fn mul(self, scalar: f32) -> Color {
        Color {
            r: self.r * scalar,
            g: self.g * scalar,
            b: self.b * scalar,
        }
    }
}

impl ops::Mul<&Color> for &Color {
    type Output = Color;

    fn mul(self, other: &Color) -> Color {
        Color {
            r: self.r * other.r,
            g: self.g * other.g,
            b: self.b * other.b,
        }
    }
}

impl Color {
    pub fn new(r: f32, g: f32, b: f32) -> Self {
        let mut r = r;
        let mut g = g;
        let mut b = b;
        if r < 0. || g < 0. || b < 0. {
            panic!("Invalid colors");
        }
        if r > 1.0 {
            r = 1.0;
        }
        if g > 1.0 {
            g = 1.0
        }
        if b > 1.0 {
            b = 1.0;
        }
        Self { r, g, b }
    }
    
    pub fn new_vec(v: Vec<i32>) -> Self {
        if v.len() != 3 {
            panic!("Invalid Vec for colors")
        }
        let r = v[0];
        let g = v[1];
        let b = v[2];
        u32_to_color(r, g, b)
    }
}

pub fn color_to_u32(color: &Color) -> u32 {
    let r = (color.r.clamp(0., 1.0) * 255.0) as u32;
    let g = (color.g.clamp(0., 1.0) * 255.0) as u32;
    let b = (color.b.clamp(0., 1.0) * 255.0) as u32;

    // Combine les composantes en un format ARGB (avec alpha à 255)
    (255 << 24) | (r << 16) | (g << 8) | b
}

pub fn u32_to_color(r: i32, g: i32, b: i32) -> Color {
    let r = (r.clamp(0, 255) as f32 / 255.0) as f32;
    let g = (g.clamp(0, 255) as f32 / 255.0) as f32;
    let b = (b.clamp(0, 255) as f32 / 255.0) as f32;
    Color{r: r, g:g, b:b}
}
