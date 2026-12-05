use crate::compute::rays::*;
use crate::maths::matrix::*;
use crate::maths::tuples::*;
use crate::PI;

#[derive(Clone, Debug)]
pub struct Camera {
    pub hsize: u32,
    pub vsize: u32,
    pub fov: f32,
    pub transform: Matrix,
    pub half_view: f32,
    pub half_width: f32,
    pub half_height: f32,
    pub pixel_size: f32,
}

impl Camera {
    pub fn new(hsize: u32, vsize: u32, fov: f32) -> Self {
        let half_view = (fov / 2.0).tan();
        let aspect: f32 = hsize as f32 / vsize as f32;
        let (half_width, half_height) = if aspect >= 1.0 {
            (half_view, half_view / aspect)
        } else {
            (half_view * aspect, half_view)
        };
        let pixel_size = (half_width * 2.0) / hsize as f32;

        Self {
            hsize: hsize,
            vsize: vsize,
            fov: fov,
            transform: Matrix::identity(),
            half_view: half_view,
            half_width: half_width,
            half_height: half_height,
            pixel_size: pixel_size,
        }
    }

    pub fn default() -> Self {
        let half_view = ((PI / 3.0) / 2.0).tan();
        let aspect: f32 = 500 as f32 / 500 as f32;
        let (half_width, half_height) = if aspect >= 1.0 {
            (half_view, half_view / aspect)
        } else {
            (half_view * aspect, half_view)
        };
        let pixel_size = (half_width * 2.0) / 500 as f32;

        Self {
            hsize: 500,
            vsize: 500,
            fov: PI / 3.0,
            transform: Matrix::identity(),
            half_view: half_view,
            half_width: half_width,
            half_height: half_height,
            pixel_size: pixel_size,
        }    
    }

    pub fn create_camera(s_splitted: Vec<&str>, hsize: i32, vsize: i32) -> Self {
        let from_vec : Vec<f32> = s_splitted[1].split(",").map(|x| x.parse().unwrap()).collect();
        let to_vec : Vec<f32> = s_splitted[2].split(",").map(|x| x.parse().unwrap()).collect();

        let from = point(from_vec[0], from_vec[1], from_vec[2]);
        let to = point(to_vec[0], to_vec[1], to_vec[2]);
        let up = vector(0., 1.0, 0.);
        let half_view = ((PI / 3.0) / 2.0).tan();
        let aspect: f32 = hsize as f32 / vsize as f32;
        let (half_width, half_height) = if aspect >= 1.0 {
            (half_view, half_view / aspect)
        } else {
            (half_view * aspect, half_view)
        };
        let pixel_size = (half_width * 2.0) / hsize as f32;
        Self {
            hsize: hsize as u32,
            vsize: vsize as u32,
            fov: PI / 3.0,
            transform: view_transform(from, to, up),
            half_view: half_view,
            half_width: half_width,
            half_height: half_height,
            pixel_size: pixel_size,
        }    
    }   

    pub fn ray_for_pixel(&self, px: u32, py: u32) -> Ray {
        let xoffset = (px as f32 + 0.5) * self.pixel_size;
        let yoffset = (py as f32 + 0.5) * self.pixel_size;

        let world_x = self.half_width - xoffset;
        let world_y = self.half_height - yoffset;

        let pixel = &point(world_x, world_y, -1.0) * &self.transform.try_inversion();
        let origin = &point(0., 0., 0.) * &self.transform.try_inversion();
        let direction = normalize(&(&pixel - &origin));
        Ray {
            origin: origin,
            direction: direction,
        }
    }
}

pub fn view_transform(from: Tuple, to: Tuple, up: Tuple) -> Matrix {
    let forward = normalize(&(&to - &from));
    let mut upn = normalize(&up);
    // Looking straight up or down: forward is parallel to up and the cross product is null,
    // which would make the matrix singular. Pick another up vector in that case.
    if magnitude(&cross(&forward, &upn)) < 1e-6 {
        upn = vector(0., 0., 1.);
    }
    let left = cross(&forward, &upn);
    let true_up = cross(&left, &forward);

    let orientation = Matrix::new(
        4,
        4,
        [
            left.x, left.y, left.z, 0., true_up.x, true_up.y, true_up.z, 0., -forward.x,
            -forward.y, -forward.z, 0., 0., 0., 0., 1.0,
        ]
        .to_vec(),
    );
    &orientation * &Matrix::translation(-from.x, -from.y, -from.z)
}
