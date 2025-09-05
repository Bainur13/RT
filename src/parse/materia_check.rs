use crate::parse::main_check::*;
use crate::parse::utils_check::*;

#[derive(Debug)]
struct MateriaCheck {
    color: bool,
    ambient: bool,
    specular: bool,
    shininess: bool,
}


impl MateriaCheck {
    fn new() -> Self {
        Self {
            color: false,
            ambient: false,
            specular: false,
            shininess: false,
        }
    }
}


impl Check {



    fn error_setter(&mut self, line: &str, status: bool, error: ErrorParsing) -> bool {
        if status == false {
            self.line = line.to_string();
            self.err = error;
            return false;
        }
        return true;
    }


    fn check_pattern(&mut self, s: &str) -> bool {
        let spl_spa: Vec<&str> = s.split(" ").filter(|x| !x.is_empty()).collect();

        if spl_spa.len() != 6 {
            self.err = ErrorParsing::InvalidDataNumber;
            self.line = s.to_string();
            return false;
        }
        if !check_color(spl_spa[1]) || !check_color(spl_spa[2]) {
            self.err = ErrorParsing::InvalidColor;
            self.line = s.to_string();
            return false;
        }
        if !check_coord(spl_spa[3]) {
            self.err = ErrorParsing::InvalidCoord;
            self.line = s.to_string();
            return false
        }
        if !check_float_range(spl_spa[4], 0.1, 100.) {
            self.err = ErrorParsing::BadRange;
            self.line = s.to_string();
            return false
        }
        let dic_pattern = ["Stripe", "Square", "Gradient", "Ring", "Perlin"];
        if !dic_pattern.contains(&spl_spa[5]) {
            self.err = ErrorParsing::UnknownPattern;
            self.line = s.to_string();
            return false;
        }
        true
    }


    pub fn materia_decryptor(&mut self, s: String) -> bool {
        if is_empty(&s) {
            return true;
        }
        let splitted_content: Vec<&str> = s.split("\n").filter(|x| !is_empty(x)).collect();
        let mut i = 0;
        while i < splitted_content.len() {
            if is_empty(splitted_content[i]) {
                i += 1;
                continue;
            }
            if splitted_content[i] != "materia {" {
                self.err = ErrorParsing::InvalidSyntax;
                self.line = splitted_content[i].to_string();
                return false;
            }
            let mut mcheck = MateriaCheck::new();
            for j in i + 1..splitted_content.len() {
                let spl_spa: Vec<&str> = splitted_content[j]
                    .split(" ")
                    .filter(|x| !x.is_empty())
                    .collect();
                if spl_spa.len() < 2 && spl_spa[0] != "}" {
                    self.err = ErrorParsing::MissingElementMateria;
                    self.line = splitted_content[j].to_string();
                    return false;
                }
                let status = match spl_spa[0] {
                    "" => continue,
                    "color" => {
                        mcheck.color = true;
                        self.error_setter(
                            splitted_content[j],
                            check_color(spl_spa[1]),
                            ErrorParsing::InvalidColor,
                        )
                    }
                    "ambient" => {
                        mcheck.ambient = true;
                        self.error_setter(
                            splitted_content[j],
                            check_float_range(spl_spa[1], 0.0, 1.0),
                            ErrorParsing::BadRange,
                        )
                    }
                    "specular" => {
                        mcheck.specular = true;
                        self.error_setter(
                            splitted_content[j],
                            check_float_range(spl_spa[1], 0.0, 1.0),
                            ErrorParsing::BadRange,
                        )
                    }
                    "shininess" => {
                        mcheck.shininess = true;
                        self.error_setter(
                            splitted_content[j],
                            check_float_range(spl_spa[1], 0.0, 200.0),
                            ErrorParsing::BadRange,
                        )
                    }
                    "reflective" => self.error_setter(
                        splitted_content[j],
                        check_float_range(spl_spa[1], 0.0, 1.0),
                        ErrorParsing::BadRange,
                    ),
                    "transparency" => self.error_setter(
                        splitted_content[j],
                        check_float_range(spl_spa[1], 0.0, 1.0),
                        ErrorParsing::BadRange,
                    ),
                    "refractive_index" => self.error_setter(
                        splitted_content[j],
                        check_float_range(spl_spa[1], 0.0, 5.0),
                        ErrorParsing::BadRange,
                    ),
                    "pattern" => self.check_pattern(splitted_content[j]),
                    "}" => {
                        if !mcheck.color || !mcheck.ambient || !mcheck.specular || !mcheck.shininess
                        {
                            self.err = ErrorParsing::MissingElementMateria;
                            self.line = splitted_content[j].to_string();
                            return false;
                        }
                        self.materia_max_id += 1;
                        i = j; // Maintenant ça marche !
                        break;
                    },
                    _ => {
                        self.err = ErrorParsing::UnknownObject;
                        self.line = splitted_content[j].to_string();
                        false
                    },
                };
                if status == false {
                    return false;
                }
            }
            i += 1; // Incrémenter pour la prochaine itération
        }
        true
    }
}
