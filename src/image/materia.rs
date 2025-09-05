use crate::image::colors::*;
use crate::image::pattern::*;
use crate::maths::matrix::*;

#[derive(Clone, Debug, PartialEq)]

pub struct Materia {
    pub color: Color,
    pub ambient: f32,
    pub diffuse: f32,
    pub specular: f32,
    pub shininess: f32,
    pub is_pattern: bool,
    pub pattern: Pattern,
    pub reflective: f32,
    pub transparency: f32,
    pub refractive_index: f32,
}

impl Materia {
    pub fn default() -> Self {
        Self {
            color: Color {
                r: 1.0,
                g: 1.0,
                b: 1.0,
            },
            ambient: 0.1,
            diffuse: 0.9,
            specular: 0.9,
            shininess: 200.,
            is_pattern: false,
            pattern: Pattern::default(),
            reflective: 0.,
            transparency: 0.,
            refractive_index: 1.0,
        }
    }

    pub fn new(
        amb: f32,
        dif: f32,
        spec: f32,
        shin: f32,
        c: Color,
        refl: f32,
        transp: f32,
        refr: f32,
    ) -> Self {
        if amb < 0. || dif < 0. || spec < 0. || shin < 0. || refl < 0. || transp < 0. || refr < 0. {
            println!("Invalid data for materia, set up default");
            return Materia::default();
        }

        if amb > 1.0
            || dif > 1.0
            || spec > 1.0
            || shin > 200.
            || refl > 1.0
            || transp > 1.0
            || refr > 1.0
        {
            println!("Invalid data for materia, set up default");
            return Materia::default();
        }

        Self {
            color: c,
            ambient: amb,
            diffuse: dif,
            specular: spec,
            shininess: shin,
            is_pattern: false,
            pattern: Pattern::default(),
            reflective: refl,
            transparency: transp,
            refractive_index: refr,
        }
    }

    pub fn set_pattern(&mut self, color1: Color, color2: Color, t: Patterntype) {
        self.pattern = Pattern::new(color1, color2, Matrix::identity(), t);
        self.is_pattern = true;
    }

    pub fn set_pattern_transform(&mut self, mat: &Matrix) {
        self.pattern.set_pattern_transform(mat);
    }
}
