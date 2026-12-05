use crate::EPSILON;
use crate::compute::rays::*;
use crate::maths::tuples::*;
use crate::shapes::cone::*;
use crate::shapes::cube::*;
use crate::shapes::cylinder::*;
use crate::shapes::object::*;
use crate::shapes::plane::*;
use crate::shapes::sphere::*;
use crate::shapes::triangle::*;

#[derive(Debug, Clone)]

pub struct Comp {
    pub object: Object,
    pub eyev: Tuple,
    pub point: Tuple,
    pub normalv: Tuple,
    pub reflectv: Tuple,
    pub over_point: Tuple,
    pub under_point: Tuple,
    pub inside: bool,
    pub t: f32,
    pub n1: f32,
    pub n2: f32,
}

impl Comp {
    pub fn comp_sphere(sphere: &Sphere, inter: &Intersection, ray: &Ray) -> Self {
        let point_value: Tuple = ray.position(inter.t);
        let mut new_comp = Comp {
            t: inter.t,
            object: Object::Sphere(sphere.clone()),
            point: point_value.clone(),
            eyev: -&(ray.direction),
            normalv: sphere.normal_at(&point_value),
            inside: true,
            over_point: point(0., 0., 0.),
            reflectv: vector(0., 0., 0.),
            n1: 0.,
            n2: 0.,
            under_point: point(0., 0., 0.),
        };
        if dot(&new_comp.normalv, &new_comp.eyev) < 0. {
            new_comp.normalv = -&new_comp.normalv;
        } else {
            new_comp.inside = false;
        }
        new_comp.reflectv = reflect(&ray.direction, &new_comp.normalv);
        new_comp.over_point = &new_comp.point + &(&new_comp.normalv * EPSILON);
        new_comp.under_point = &new_comp.point - &(&new_comp.normalv * EPSILON);
        new_comp
    }

    pub fn comp_plane(plane: &Plane, inter: &Intersection, ray: &Ray) -> Self {
        let point_value: Tuple = ray.position(inter.t);
        let mut new_comp = Comp {
            t: inter.t,
            object: Object::Plane(plane.clone()),
            point: point_value.clone(),
            eyev: -&(ray.direction),
            normalv: plane.normal_at(point_value),
            inside: true,
            over_point: point(0., 0., 0.),
            reflectv: vector(0., 0., 0.),
            n1: 0.,
            n2: 0.,
            under_point: point(0., 0., 0.),
        };
        if dot(&new_comp.normalv, &new_comp.eyev) < 0. {
            new_comp.normalv = -&new_comp.normalv;
        } else {
            new_comp.inside = false;
        }
        new_comp.reflectv = reflect(&ray.direction, &new_comp.normalv);
        new_comp.over_point = &new_comp.point + &(&new_comp.normalv * EPSILON);
        new_comp.under_point = &new_comp.point - &(&new_comp.normalv * EPSILON);
        new_comp
    }

    pub fn comp_cube(cube: &Cube, inter: &Intersection, ray: &Ray) -> Self {
        let point_value: Tuple = ray.position(inter.t);
        let mut new_comp = Comp {
            t: inter.t,
            object: Object::Cube(cube.clone()),
            point: point_value.clone(),
            eyev: -&(ray.direction),
            normalv: cube.normal_at(&point_value),
            inside: true,
            over_point: point(0., 0., 0.),
            reflectv: vector(0., 0., 0.),
            n1: 0.,
            n2: 0.,
            under_point: point(0., 0., 0.),
        };
        if dot(&new_comp.normalv, &new_comp.eyev) < 0. {
            new_comp.normalv = -&new_comp.normalv;
        } else {
            new_comp.inside = false;
        }
        new_comp.reflectv = reflect(&ray.direction, &new_comp.normalv);
        new_comp.over_point = &new_comp.point + &(&new_comp.normalv * EPSILON);
        new_comp.under_point = &new_comp.point - &(&new_comp.normalv * EPSILON);
        new_comp
    }

    pub fn comp_cylinder(cylinder: &Cylinder, inter: &Intersection, ray: &Ray) -> Self {
        let point_value: Tuple = ray.position(inter.t);
        let mut new_comp = Comp {
            t: inter.t,
            object: Object::Cylinder(cylinder.clone()),
            point: point_value.clone(),
            eyev: -&(ray.direction),
            normalv: cylinder.normal_at(&point_value),
            inside: true,
            over_point: point(0., 0., 0.),
            reflectv: vector(0., 0., 0.),
            n1: 0.,
            n2: 0.,
            under_point: point(0., 0., 0.),
        };
        if dot(&new_comp.normalv, &new_comp.eyev) < 0. {
            new_comp.normalv = -&new_comp.normalv;
        } else {
            new_comp.inside = false;
        }
        new_comp.reflectv = reflect(&ray.direction, &new_comp.normalv);
        new_comp.over_point = &new_comp.point + &(&new_comp.normalv * EPSILON);
        new_comp.under_point = &new_comp.point - &(&new_comp.normalv * EPSILON);
        new_comp
    }

    pub fn comp_cone(cone: &Cone, inter: &Intersection, ray: &Ray) -> Self {
        let point_value: Tuple = ray.position(inter.t);
        let mut new_comp = Comp {
            t: inter.t,
            object: Object::Cone(cone.clone()),
            point: point_value.clone(),
            eyev: -&(ray.direction),
            normalv: cone.normal_at(&point_value),
            inside: true,
            over_point: point(0., 0., 0.),
            reflectv: vector(0., 0., 0.),
            n1: 0.,
            n2: 0.,
            under_point: point(0., 0., 0.),
        };
        if dot(&new_comp.normalv, &new_comp.eyev) < 0. {
            new_comp.normalv = -&new_comp.normalv;
        } else {
            new_comp.inside = false;
        }
        new_comp.reflectv = reflect(&ray.direction, &new_comp.normalv);
        new_comp.over_point = &new_comp.point + &(&new_comp.normalv * EPSILON);
        new_comp.under_point = &new_comp.point - &(&new_comp.normalv * EPSILON);
        new_comp
    }

    pub fn comp_triangle(triangle: &Triangle, inter: &Intersection, ray: &Ray) -> Self {
        let point_value: Tuple = ray.position(inter.t);
        let mut new_comp = Comp {
            t: inter.t,
            object: Object::Triangle(triangle.clone()),
            point: point_value.clone(),
            eyev: -&(ray.direction),
            normalv: triangle.normal_at(),
            inside: true,
            over_point: point(0., 0., 0.),
            reflectv: vector(0., 0., 0.),
            n1: 0.,
            n2: 0.,
            under_point: point(0., 0., 0.),
        };
        if dot(&new_comp.normalv, &new_comp.eyev) < 0. {
            new_comp.normalv = -&new_comp.normalv;
        } else {
            new_comp.inside = false;
        }
        new_comp.reflectv = reflect(&ray.direction, &new_comp.normalv);
        new_comp.over_point = &new_comp.point + &(&new_comp.normalv * EPSILON);
        new_comp.under_point = &new_comp.point - &(&new_comp.normalv * EPSILON);
        new_comp
    }

    pub fn calcul_transparency(&mut self, xs: &Vec<Intersection>) {
        let mut container: Vec<Intersection> = Vec::new();

        for item in xs {
            if item.t == self.t {
                self.n1 = match container.last() {
                    Some(last) => last.object.materia().refractive_index,
                    None => 1.0,
                };
            }
            match container
                .iter()
                .position(|inter| inter.object == item.object)
            {
                // Already inside this object: the ray is leaving it
                Some(index) => {
                    container.remove(index);
                }
                // Entering a new object
                None => container.push(item.clone()),
            }
            if item.t == self.t {
                self.n2 = match container.last() {
                    Some(last) => last.object.materia().refractive_index,
                    None => 1.0,
                };
                break;
            }
        }
    }
}
