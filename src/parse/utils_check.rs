pub fn cmp_last_char(s: &str, to_comp: &str) -> bool {
    if s.len() < to_comp.len() {
        return false;
    }
    let s_end = &s[s.len() - to_comp.len()..s.len()];
    s_end == to_comp
}

pub fn is_empty(s: &str) -> bool {
    let authorized = [' ', '\n', '\r', '\t'];

    for c in s.chars() {
        if !authorized.contains(&c) {
            return false;
        }
    }
    true
}

pub fn check_coord(s: &str) -> bool {
    let s_split: Vec<&str> = s.split(',').collect();

    if s_split.len() != 3 {
        return false;
    }
    for elem in s_split {
        match elem.parse::<f32>() {
            Ok(_n) => continue,
            Err(_) => return false,
        }
    }
    true
}

pub fn check_int_range(s: &str, min: i32, max: i32) -> bool {
    match s.parse::<i32>() {
        Ok(n) => n >= min && n <= max,
        Err(_) => false,
    }
}

pub fn check_float_range(s: &str, min: f32, max: f32) -> bool {
    match s.parse::<f32>() {
        Ok(n) => n >= min && n <= max,
        Err(_) => false,
    }
}

pub fn check_id(s: &str, id: u8) -> bool {
    match s.parse::<u8>() {
        Ok(n) => n < id,
        Err(_) => false,
    }
}

pub fn check_color(s: &str) -> bool {
    let s_split: Vec<&str> = s.split(",").collect();

    if s_split.len() != 3 {
        return false;
    }
    for item in s_split {
        match item.parse::<i32>() {
            Ok(n) => {
                if (0..=255).contains(&n) {
                    continue;
                }
                return false;
            }
            Err(_) => return false,
        }
    }
    true
}
