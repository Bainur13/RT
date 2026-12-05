use crate::parse::main_check::*;
use crate::parse::utils_check::*;
use crate::parse::world_init::world_init;
use crate::shapes::world::World;
use std::fs::File;
use std::io::Read;

pub fn launch() -> Option<World> {
    let file_content = match open_file() {
        None => {
            return None;
        }
        Some(args) => args,
    };
    if !check_content(file_content.clone()) {
        println!("error");
        return None;
    }
    let w = world_init(file_content);
    Some(w)
}

fn open_file() -> Option<(String, String)> {
    let args: Vec<String> = std::env::args().collect();

    if args.len() != 3 {
        println!("Not enough file provided or Too much args");
        return None;
    }
    if !cmp_last_char(&args[1], ".rt") || !cmp_last_char(&args[2], ".rt") {
        println!("File needs to be of type .rt");
        return None;
    }
    let mut main = match File::open(&args[1]) {
        Ok(f) => f,
        Err(e) => {
            println!("Error while opening the file : {e}");
            return None;
        }
    };
    let mut materia = match File::open(&args[2]) {
        Ok(f) => f,
        Err(e) => {
            println!("Error while opening the file : {e}");
            return None;
        }
    };
    let mut buf_main = String::new();
    let mut buf_materia = String::new();
    // read_to_string fails on a directory or on a file that is not valid UTF-8 (binary file)
    if let Err(e) = main.read_to_string(&mut buf_main) {
        println!("Error while reading {} : {e}", args[1]);
        return None;
    }
    if let Err(e) = materia.read_to_string(&mut buf_materia) {
        println!("Error while reading {} : {e}", args[2]);
        return None;
    }
    Some((buf_main, buf_materia))
}

fn check_content(content: (String, String)) -> bool {
    let mut checker = Check::new();

    if content.0.is_empty() {
        println!("Empty main");
        return false;
    }
    if !checker.materia_decryptor(content.1) {
        checker.handle_error();
        return false;
    }
    let splitted_content: Vec<&str> = content.0.split("\n").filter(|x| !is_empty(x)).collect();
    if splitted_content.is_empty() {
        println!("Empty main");
        return false;
    }
    if !checker.checker_first_line(splitted_content[0]) {
        checker.handle_error();
        return false;
    }
    let mut i = 1;
    while i < splitted_content.len() {
        if !checker.letter_decryptor(splitted_content[i]) {
            checker.handle_error();
            return false;
        }
        i += 1;
    }
    if !checker.check_camera_present() {
        checker.handle_error();
        return false;
    }
    true
}
