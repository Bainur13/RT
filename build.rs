fn main() {
    println!("cargo:rustc-link-search=native=minilibx-linux"); // Chemin vers libmlx.a
    println!("cargo:rustc-link-lib=static=mlx"); // Lien avec libmlx.a
    println!("cargo:rustc-link-lib=X11"); // Dépendance X11
    println!("cargo:rustc-link-lib=Xext"); // Dépendance Xext
    println!("cargo:rustc-link-lib=Xrandr"); // Dépendance Xrandr
    // Rust produit un exécutable PIE par défaut. Si la MiniLibX a été compilée sans
    // -fPIC/-fPIE (cas des machines de 42), le linker refuse ses adresses absolues :
    // "relocation R_X86_64_32 ... can not be used when making a PIE object".
    // On lie donc un exécutable non-PIE, compatible avec les deux cas.
    println!("cargo:rustc-link-arg=-no-pie");
}
