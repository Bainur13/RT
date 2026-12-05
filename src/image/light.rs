use crate::EPSILON;
use crate::compute::comp::*;
use crate::compute::rays::*;
use crate::image::colors::*;
use crate::image::materia::*;
use crate::maths::tuples::*;
use crate::shapes::object::*;
use crate::shapes::world::*;

#[derive(Clone, Debug)]

pub struct Light {
    pub intensity: Color,
    pub position: Tuple,
}

impl Light {
    pub fn new(pos: Tuple, int: Color) -> Self {
        Light {
            position: pos,
            intensity: int,
        }
    }

    pub fn create_light(s_splitted: Vec<&str>) -> Self {
        let coord_vec: Vec<f32> = s_splitted[2]
            .split(",")
            .map(|x| x.parse().unwrap())
            .collect();
        let color_vec: Vec<i32> = s_splitted[3]
            .split(",")
            .map(|x| x.parse().unwrap())
            .collect();

        let coord = point(coord_vec[0], coord_vec[1], coord_vec[2]);
        let mut color = Color::new_vec(color_vec);
        let intensity: f32 = s_splitted[1].parse().unwrap();

        color = &color * intensity;
        Self {
            intensity: color,
            position: coord,
        }
    }
}

pub fn lightning(
    materia: &Materia,
    light: &Light,
    point: &Tuple,
    eye_v: &Tuple,
    normal_v: &Tuple,
    light_factor: f32,
    object: &Object,
) -> Color {
    let color = match materia.is_pattern {
        true => materia.pattern.compute_pattern(object, point),
        false => materia.color.clone(),
    };
    let effective_color = &color * &light.intensity;
    let light_v = normalize(&(&light.position - point));
    let ambient = &effective_color * materia.ambient;

    let light_dot_normal = dot(&light_v, normal_v);
    if light_dot_normal < 0. || light_factor <= 0. {
        return ambient;
    }

    let diffuse = &(&effective_color * materia.diffuse) * light_dot_normal;

    let reflect_v = reflect(&(&light_v * -1.0), normal_v);
    let reflect_dot_eye = dot(&reflect_v, eye_v);

    let specular = if reflect_dot_eye > 0. {
        let factor = reflect_dot_eye.powf(materia.shininess);
        &(&light.intensity * materia.specular) * factor
    } else {
        Color::new(0., 0., 0.)
    };
    // light_factor: share of the light that reaches the point (1 = lit, 0 = full shadow)
    &ambient + &(&(&diffuse + &specular) * light_factor)
}

// Share of the light reaching the point: each object between the point and the light
// lets through a fraction of the light equal to its transparency (opaque = 0).
pub fn shadow_factor(world: &World, point: &Tuple, light: &Light) -> f32 {
    let v = &light.position - point;
    let distance = magnitude(&v);
    let r = Ray::new(point.clone(), normalize(&v));
    let inter = r.intersect_world(world);

    let mut factor = 1.0;
    let mut crossed: Vec<&Object> = Vec::new();
    for i in &inter {
        if i.t > EPSILON && i.t < distance && !crossed.contains(&&i.object) {
            crossed.push(&i.object);
            factor *= i.object.materia().transparency;
            if factor <= 0. {
                return 0.;
            }
        }
    }
    factor
}

pub fn shade_hit(world: &World, comp: &Comp, remaining: u32) -> Color {
    let mut final_color = Color {
        r: 0.,
        g: 0.,
        b: 0.,
    };
    // let mut in_shadow = false;
    let materia = comp.object.materia();

    for light in &world.lights {
        // if in_shadow == false {
        let light_factor = shadow_factor(world, &comp.over_point, light);
        // }
        let surface = &lightning(
            materia,
            light,
            &comp.over_point,
            &comp.eyev,
            &comp.normalv,
            light_factor,
            &comp.object,
        );
        final_color = &final_color + surface;
    }
    // Reflection and refraction do not depend on the lights: add them once, not once per light
    let reflected = reflected_color(world, comp, remaining);
    let refracted = refracted_color(world, comp, remaining);
    if materia.reflective > 0. && materia.transparency > 0. {
        let reflectance = schlick(comp);
        final_color =
            &(&final_color + &(&reflected * reflectance)) + &(&refracted * (1.0 - reflectance));
    } else {
        final_color = &(&final_color + &reflected) + &refracted;
    }
    final_color
}

pub fn refracted_color(world: &World, comp: &Comp, remaining: u32) -> Color {
    let materia = comp.object.materia();
    if materia.transparency == 0. || remaining == 0 {
        return Color::new(0., 0., 0.);
    }
    let n_ratio = comp.n1 / comp.n2;
    let cos_i = dot(&comp.eyev, &comp.normalv);
    let sin2_t = n_ratio.powf(2.0) * (1.0 - cos_i.powf(2.0));
    if sin2_t > 1.0 {
        return Color::new(0., 0., 0.);
    }
    let cos_t = (1.0 - sin2_t).sqrt();
    let direction = &(&comp.normalv * (n_ratio * cos_i - cos_t)) - &(&comp.eyev * n_ratio);
    let refract_ray = Ray::new(comp.under_point.clone(), direction);
    &refract_ray.color_at(world, remaining - 1) * materia.transparency
}

pub fn reflected_color(world: &World, comp: &Comp, remaining: u32) -> Color {
    let reflection = comp.object.materia().reflective;
    let mut remain = remaining;
    if reflection == 0. || remain == 0 {
        return Color::new(0., 0., 0.);
    };
    remain -= 1;

    let reflect_ray = Ray::new(comp.over_point.clone(), comp.reflectv.clone());
    &reflect_ray.color_at(world, remain) * reflection
}

pub fn schlick(comp: &Comp) -> f32 {
    let mut cos = dot(&comp.eyev, &comp.normalv);
    if comp.n1 > comp.n2 {
        let sin2t = (comp.n1 / comp.n2).powf(2.) * (1. - cos.powf(2.));
        if sin2t > 1.0 {
            return 1.0;
        }
        cos = (1. - sin2t).sqrt();
    }
    let r0 = ((comp.n1 - comp.n2) / (comp.n1 + comp.n2)).powf(2.0);
    r0 + (1. - r0) * (1. - cos).powf(5.)
}
