fn main() {
    println!("cargo:rustc-link-search=native=minilibx-linux"); // Chemin vers libmlx.a
    println!("cargo:rustc-link-lib=static=mlx"); // Lien avec libmlx.a
    println!("cargo:rustc-link-lib=X11"); // Dépendance X11
    println!("cargo:rustc-link-lib=Xext"); // Dépendance Xext
    println!("cargo:rustc-link-lib=Xrandr"); // Dépendance Xrandr
}
