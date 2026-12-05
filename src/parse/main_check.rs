use crate::parse::utils_check::*;


pub struct Check {
    cam: bool,
    pub err: ErrorParsing,
    pub line: String,
    pub materia_max_id: u8,
}

#[derive(PartialEq)]
pub enum ErrorParsing {
    NoError,
    InvalidSyntax,
    MissingElementMateria,
    UnknownPattern,
    TooMuchCamera,
    UnknownObject,
    InvalidCoord,
    InvalidDataNumber,
    InvalidColor,
    InvalidOrientation,
    BadRange,
    InvalidMateriaId,
    XYNotSet,
    NoCamera,
}


impl Check {
    pub fn new() -> Self {
        Self {
            cam: false,
            err: ErrorParsing::NoError,
            line: "".to_string(),
            materia_max_id: 0,
        }
    }

    pub fn handle_error(self) {
        let s = match self.err {
            ErrorParsing::NoError => "Problem in code, not an error in file",
            ErrorParsing::InvalidSyntax => "Invalid word found",
            ErrorParsing::MissingElementMateria => "Missing elements in materia def",
            ErrorParsing::UnknownPattern => "Invalid Pattern",
            ErrorParsing::TooMuchCamera => "Too much camera in the file",
            ErrorParsing::UnknownObject => "Unknown object",
            ErrorParsing::InvalidCoord => "Coordinates are invalid",
            ErrorParsing::InvalidDataNumber => "Requires less or more data to init object",
            ErrorParsing::InvalidColor => "Color is not set properly",
            ErrorParsing::BadRange => "A number range is badly set",
            ErrorParsing::InvalidMateriaId => "This materia id doesn't exist",
            ErrorParsing::InvalidOrientation => "Orientation is invalid",
            ErrorParsing::XYNotSet => "Need to set window size correctly",
            ErrorParsing::NoCamera => "A camera (C) is required",
        };
        println!("Error : {}", s);
        println!("Line : {}", self.line);
        println!("Type \"cargo run help\" to get documentation");
    }

    pub fn check_camera_present(&mut self) -> bool {
        if !self.cam {
            self.err = ErrorParsing::NoCamera;
            self.line = "".to_string();
            return false;
        }
        true
    }

    fn check_camera(&mut self, split_s: Vec<&str>) {
        if self.cam == true {
            self.err = ErrorParsing::TooMuchCamera;
            return;
        }
        self.cam = true;
        if split_s.len() != 3 {
            self.err = ErrorParsing::InvalidDataNumber;
            return;
        }
        if !check_coord(split_s[1]) || !check_coord(split_s[2]) {
            self.err = ErrorParsing::InvalidCoord;
            return;
        }
    }

    fn check_light(&mut self, split_s: Vec<&str>) {
        if split_s.len() != 4 {
            self.err = ErrorParsing::InvalidDataNumber;
            return;
        }
        if !check_float_range(split_s[1], 0.0, 1.0) {
            self.err = ErrorParsing::BadRange;
            return;
        }
        if !check_coord(split_s[2]) {
            self.err = ErrorParsing::InvalidCoord;
            return;
        }
        if !check_color(split_s[3]) {
            self.err = ErrorParsing::InvalidColor;
            return;
        }
    }

    fn check_sphere(&mut self, split_s: Vec<&str>) {
        if split_s.len() != 4 {
            self.err = ErrorParsing::InvalidDataNumber;
            return;
        }
        if !check_coord(split_s[1]) {
            self.err = ErrorParsing::InvalidCoord;
            return;
        }
        if !check_float_range(split_s[2], 0.1, 100.0) {
            self.err = ErrorParsing::BadRange;
            return;
        }
        if !check_id(split_s[3], self.materia_max_id) {
            self.err = ErrorParsing::InvalidMateriaId;
            return;
        }
    }

    fn check_plan(&mut self, split_s: Vec<&str>) {
        if split_s.len() != 4 {
            self.err = ErrorParsing::InvalidDataNumber;
            return;
        }
        if !check_coord(split_s[1]) {
            self.err = ErrorParsing::InvalidCoord;
            return;
        }
        if !check_coord(split_s[2]) {
            self.err = ErrorParsing::InvalidOrientation;
            return;
        }
        if !check_id(split_s[3], self.materia_max_id) {
            self.err = ErrorParsing::InvalidMateriaId;
            return;
        }
    }

    fn check_cylinder(&mut self, split_s: Vec<&str>) {
        if split_s.len() != 6 {
            self.err = ErrorParsing::InvalidDataNumber;
            return;
        }
        if !check_coord(split_s[1]) {
            self.err = ErrorParsing::InvalidCoord;
            return;
        }
        if !check_coord(split_s[2]) {
            self.err = ErrorParsing::InvalidOrientation;
            return;
        }
        if !check_float_range(split_s[3], 0.0, 100.) || !check_float_range(split_s[4], -500., 500.)
        {
            self.err = ErrorParsing::BadRange;
            return;
        }
        if !check_id(split_s[5], self.materia_max_id) {
            self.err = ErrorParsing::InvalidMateriaId;
            return;
        }
    }

    fn check_cube(&mut self, split_s: Vec<&str>) {
        if split_s.len() != 5 {
            self.err = ErrorParsing::InvalidDataNumber;
            return;
        }
        if !check_coord(split_s[1]) {
            self.err = ErrorParsing::InvalidCoord;
            return;
        }
        if !check_coord(split_s[2]) {
            self.err = ErrorParsing::InvalidOrientation;
            return;
        }
        if !check_float_range(split_s[3], 0.1, 100.) {
            self.err = ErrorParsing::BadRange;
            return;
        }
        if !check_id(split_s[4], self.materia_max_id) {
            self.err = ErrorParsing::InvalidMateriaId;
            return;
        }
    }

    fn check_triangle(&mut self, split_s: Vec<&str>) {
        if split_s.len() != 5 {
            self.err = ErrorParsing::InvalidDataNumber;
            return;
        }
        // Vérifier les 3 points (coordonnées)
        if !check_coord(split_s[1]) || !check_coord(split_s[2]) || !check_coord(split_s[3]) {
            self.err = ErrorParsing::InvalidCoord;
            return;
        }
        // Vérifier l'ID du matériau
        if !check_id(split_s[4], self.materia_max_id) {
            self.err = ErrorParsing::InvalidMateriaId;
            return;
        }
    }

    pub fn checker_first_line(&mut self, s: &str) -> bool {
        let s_splitted : Vec<&str> = s.split(" ").filter(|x| !x.is_empty()).collect();
        if s_splitted.len() != 2 {
            self.err = ErrorParsing::XYNotSet;
            self.line = s.to_string();
            return false
        }
        if !check_int_range(s_splitted[0], 100, 1000) || !check_int_range(s_splitted[1], 100, 1000) {
            self.err = ErrorParsing::XYNotSet;
            self.line = s.to_string();
            return false;
        }
        true
    }

    // fn color_check()

    pub fn letter_decryptor(&mut self, s: &str) -> bool {
        let s_splitted: Vec<&str> = s.split(" ").filter(|x| !x.is_empty()).collect();
        match s_splitted[0] {
            "C" => self.check_camera(s_splitted),
            "L" => self.check_light(s_splitted),
            "sp" => self.check_sphere(s_splitted),
            "pl" => self.check_plan(s_splitted),
            "cy" => self.check_cylinder(s_splitted),
            "co" => self.check_cylinder(s_splitted),
            "cu" => self.check_cube(s_splitted),
            "tr" => self.check_triangle(s_splitted),
            _ => {
                self.err = ErrorParsing::UnknownObject;
                return false;
            }
        };
        if self.err != ErrorParsing::NoError {
            self.line = s.to_string();
            return false;
        }
        return true;
    }

    
}
    



// fn main() {
//     let mut s1 = String::from("hello");

//     let r1 = &s1;

//     print!("r1 = {r1}");
//     let r2 = &mut s1;
//     print!("r2 = {r2}");
//     print!("r1 = {r1}"); // the use of a reference is bound from the declaration to the last use, so another declaration after the last bound works

// }

/////////////////////////

// fn first_word(s : &String) -> &str
// {
//     let bytes = s.as_bytes();

//     for (i, &item) in bytes.iter().enumerate()
//     {
//         if item == b' '
//         {
//             return &s[..i];
//         }
//     }
//     &s[..]
// }
// fn main()
// {
//     let string = String::from("coucou c moi");

//     let s = first_word(&string);

//     let e = first_word(&string);

//     print!("first word = {s} and {e}, whole sentence = {string}\n");

// }

/////////////////////////

// #[derive(Debug)]

// struct Rectangle {
//     width: u32,
//     height: u32,
// }

// // fn calculate_area(rect : &Rectangle) -> u32
// // {
// //     rect.width * rect.height
// // }

// impl Rectangle
// {
//     fn area(&self) -> u32
//     {
//         self.width * self.height
//     }
// }

// fn main()
// {
//     let rect = Rectangle {
//         width: 30,
//         height: 50,
//     };

//     dbg!(&rect);
//     print!("Area of rectangle = {}\n", rect.area());

// }

// `print_refs` takes two references to `i32` which have different
// lifetimes `'a` and `'b`. These two lifetimes must both be at
// least as long as the function `print_refs`.
// fn print_refs<'a>(x: &'a i32, y: &'a i32) -> &'a i32 {
//     println!("x is {} and y is {}", x, y);
//     if x > y {
//         return x;
//     } else {
//         return y;
//     }
// }

// fn main() {
//     // Create variables to be borrowed below.
//     let (four, nine) = (4, 9);

//     {
//         let result = print_refs(&four, &nine);
//     }

//     // Borrows (`&`) of both variables are passed into the function.
//     // print_refs(four, nine);
//     println!("The largest number is {}", result);
//     // Any input which is borrowed must outlive the borrower.
//     // In other words, the lifetime of `four` and `nine` must
//     // be longer than that of `print_refs`.
// }

// use std::time::Instant;
// use arrayfire::{constant, print, Dim4, randu};

// fn main() {
//    println!("Create a 5-by-3 matrix of random floats on the GPU");
//     let dims = Dim4::new(&[5, 3, 1, 1]);
//     let a = randu::<f32>(dims);
//     print(&a);
// }
