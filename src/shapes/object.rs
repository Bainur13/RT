use core::panic;

use crate::{
    compute::{bound::*, comp::*, rays::*}, image::{colors::*, materia::{*}, pattern::*}, maths::{matrix::Matrix, tuples::*}, shapes::{cone::*, cube::*, cylinder::*, plane::*, sphere::*, triangle::*},
};

#[derive(Clone, Debug, PartialEq)]

pub enum Object {
    Sphere(Sphere),
    Plane(Plane),
    Cube(Cube),
    Cylinder(Cylinder),
    Cone(Cone),
    Triangle(Triangle),
    None,
}

impl Object {
    pub fn materia(&self) -> &Materia {
        match self {
            Object::Sphere(s) => &s.materia,
            Object::Plane(p) => &p.materia,
            Object::Cube(c) => &c.materia,
            Object::Cylinder(cy) => &cy.materia,
            Object::Cone(co) => &co.materia,
            Object::Triangle(t) => &t.materia,
            Object::None => panic!("No object found"),
        }
    }

    pub fn transform_matrice(&self) -> &Matrix {
        match self {
            Object::Sphere(s) => &s.mat,
            Object::Plane(p) => &p.mat,
            Object::Cube(c) => &c.mat,
            Object::Cylinder(cy) => &cy.mat,
            Object::Cone(co) => &co.mat,
            Object::Triangle(t) => &t.mat,
            Object::None => panic!("No object found"),
        }
    }

    pub fn pattern_at(&self, pos: &Tuple, pat: &Pattern) -> Color {
        match self {
            Object::Sphere(s) => s.pattern_at(pos, pat),
            Object::Plane(p) => p.pattern_at(pos, pat),
            Object::Cube(c) => c.pattern_at(pos, pat),
            Object::Cylinder(cy) => cy.pattern_at(pos, pat),
            Object::Cone(co) => co.pattern_at(pos, pat),
            Object::Triangle(t) => t.pattern_at(pos, pat),
            Object::None => panic!("No object found"),
        }
    }

    pub fn intersect(&self, ray: &Ray, vec_intersec: &mut Vec<Intersection>) {
        if !BoundingBox::intersect(&space_bounds_of(self), ray) {
            return ;
        }
        match self {
            Object::Sphere(s) => s.intersect(ray, vec_intersec),
            Object::Plane(p) => p.intersect(ray, vec_intersec),
            Object::Cube(c) => c.intersect(ray, vec_intersec),
            Object::Cylinder(cy) => cy.intersect(ray, vec_intersec),
            Object::Cone(co) => co.intersect(ray, vec_intersec),
            Object::Triangle(t) => t.intersect(ray, vec_intersec),
            Object::None => panic!("No object found"),
        };
    }

    pub fn comp(&self, int: &Intersection, ray: &Ray) -> Comp {
        match self {
            Object::Sphere(s) => s.comp(int, ray),
            Object::Plane(p) => p.comp(int, ray),
            Object::Cube(c) => c.comp(int, ray),
            Object::Cylinder(cy) => cy.comp(int, ray),
            Object::Cone(co) => co.comp(int, ray),
            Object::Triangle(t) => t.comp(int, ray),
            Object::None => panic!("No object found"),
        }
    }

    pub fn set_transform(&mut self, mat: &Matrix) {
        match self {
            Object::Sphere(s) => s.set_transform(mat),
            Object::Plane(p) => p.set_transform(mat),
            Object::Cube(c) => c.set_transform(mat),
            Object::Cylinder(cy) => cy.set_transform(mat),
            Object::Cone(co) => co.set_transform(mat),
            Object::Triangle(t) => t.set_transform(mat),
            Object::None => panic!("No matrice for this object"),
        }
    }

    pub fn is_none(&self) -> bool {
        match self {
            Object::None => true,
            _ => false,
        }
    }
}
