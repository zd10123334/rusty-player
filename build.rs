use std::path::Path;

fn main() {
    println!("cargo:rerun-if-changed=assets/rusty-player.ico");
    println!("cargo:rerun-if-changed=assets/icon_64.png");

    #[cfg(windows)]
    {
        let mut res = winresource::WindowsResource::new();
        res.set("ProductName", "Rusty Player");
        res.set("FileDescription", "Rusty Player — Fast Rust Media Player");
        let ico_path = Path::new("assets/rusty-player.ico");
        if ico_path.exists() {
            res.set_icon(ico_path.to_str().unwrap());
        }
        res.compile().expect("Failed to compile Windows icon resource");
    }
}
