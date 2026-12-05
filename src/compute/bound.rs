use crate::compute::rays::*;
use crate::maths::matrix::Matrix;
use crate::maths::tuples::*;
use crate::shapes::cube::*;
use crate::shapes::object::*;
use core::panic;

pub struct BoundingBox {
    pub min: Tuple,
    pub max: Tuple,
}

impl BoundingBox {
    pub fn new() -> Self {
        Self {
            min: point(f32::INFINITY, f32::INFINITY, f32::INFINITY),
            max: point(-f32::INFINITY, -f32::INFINITY, -f32::INFINITY),
        }
    }

    pub fn set_new(min: &Tuple, max: &Tuple) -> Self {
        Self {
            min: min.clone(),
            max: max.clone(),
        }
    }

    pub fn add_point(&mut self, p: Tuple) {
        self.min.x = if p.x < self.min.x { p.x } else { self.min.x };
        self.min.y = if p.y < self.min.y { p.y } else { self.min.y };
        self.min.z = if p.z < self.min.z { p.z } else { self.min.z };

        self.max.x = if p.x > self.max.x { p.x } else { self.max.x };
        self.max.y = if p.y > self.max.y { p.y } else { self.max.y };
        self.max.z = if p.z > self.max.z { p.z } else { self.max.z };
    }

    pub fn point_in_box(&self, point: &Tuple) -> bool {
        // println!("point.x = {} and min.x = {} and max.x = {} | Computer result {}", point.x, self.min.x, self.max.x, (self.min.x..=self.max.x).contains(&point.x));
        // println!("point.y = {} and min.y = {} and may.y = {} | Computer result {}", point.y, self.min.y, self.max.y, (self.min.y..=self.max.y).contains(&point.y));
        // println!("point.z = {} and min.z = {} and maz.z = {} | Computer result = {}", point.z, self.min.z, self.max.z, (self.min.z..=self.max.z).contains(&point.z));

        (self.min.x..=self.max.x).contains(&point.x)
            && (self.min.y..=self.max.y).contains(&point.y)
            && (self.min.z..=self.max.z).contains(&point.z)
    }

    pub fn box_in_box(&self, other_box: &BoundingBox) -> bool {
        self.point_in_box(&other_box.max) && self.point_in_box(&other_box.min)
    }

    pub fn set_transform(&self, mat: &Matrix) -> Self {
        let p1 = self.min.clone();
        let p2 = point(self.min.x, self.min.y, self.max.z);
        let p3 = point(self.min.x, self.max.y, self.min.z);
        let p4 = point(self.min.x, self.max.y, self.max.z);
        let p5 = point(self.max.x, self.min.y, self.min.z);
        let p6 = point(self.max.x, self.min.y, self.max.z);
        let p7 = point(self.max.x, self.max.y, self.min.z);
        let p8 = self.max.clone();

        let mut new_bbox = BoundingBox::new();
        for p in [p1, p2, p3, p4, p5, p6, p7, p8].to_vec() {
            new_bbox.add_point(mat * &p);
        }
        new_bbox
    }

    pub fn intersect(&self, ray: &Ray) -> bool {
        let (xtmin, xtmax) = check_axis(ray.origin.x, ray.direction.x, self.min.x, self.max.x);
        let (ytmin, ytmax) = check_axis(ray.origin.y, ray.direction.y, self.min.y, self.max.y);
        let (ztmin, ztmax) = check_axis(ray.origin.z, ray.direction.z, self.min.z, self.max.z);

        let tmin = f32::max(f32::max(xtmin, ytmin), ztmin);
        let tmax = f32::min(f32::min(xtmax, ytmax), ztmax);
        tmin <= tmax
    }

    pub fn test_shape() -> Self {
        BoundingBox {
            min: point(-1., -1., -1.),
            max: point(1., 1., 1.),
        }
    }
}

impl Default for BoundingBox {
    fn default() -> Self {
        Self::new()
    }
}

pub fn bound_of(obj: &Object) -> BoundingBox {
    let mut bbox = BoundingBox::new();
    let coord: (Tuple, Tuple) = match obj {
        Object::Sphere(_s) => (point(-1., -1., -1.), point(1., 1., 1.)),
        Object::Plane(_p) => (
            point(-f32::INFINITY, 0., -f32::INFINITY),
            point(f32::INFINITY, 0., f32::INFINITY),
        ),
        Object::Cube(_cu) => (point(-1., -1., -1.), point(1., 1., 1.)),
        Object::Cylinder(cy) => (point(-1., cy.min, -1.), point(1., cy.max, 1.)),
        Object::Cone(co) => {
            let a = co.min.abs();
            let b = co.max.abs();
            let limit = a.max(b);
            (point(-limit, co.min, -limit), point(limit, co.max, limit))
        }
        Object::Triangle(t) => {
            bbox.add_point(t.p1.clone());
            bbox.add_point(t.p2.clone());
            bbox.add_point(t.p3.clone());
            return bbox;
        }
        Object::None => panic!("No bound available for inexistent object"),
    };
    bbox.min = coord.0;
    bbox.max = coord.1;
    bbox
}

pub fn space_bounds_of(obj: &Object) -> BoundingBox {
    bound_of(obj).set_transform(obj.transform_matrice())
}
