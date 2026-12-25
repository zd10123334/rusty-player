use std::fs;
use std::path::Path;

fn main() {
    println!("cargo:rerun-if-changed=assets/rusty-player.ico");
    println!("cargo:rerun-if-changed=assets/icon_64.png");
    println!("cargo:rerun-if-env-changed=RUSTY_EMBED_PLAYER_EXE");

    let out_dir = std::env::var("OUT_DIR").unwrap();
    let payload_path = Path::new(&out_dir).join("embedded_rusty_player.bin");

    // When building RustyPlayer-Setup.exe for release distribution, we embed the freshly built
    // rusty-player.exe directly inside the Setup executable so users only need ONE .exe file!
    if let Ok(src_exe) = std::env::var("RUSTY_EMBED_PLAYER_EXE") {
        let p = Path::new(&src_exe);
        if p.exists() {
            println!("cargo:rerun-if-changed={}", src_exe);
            fs::copy(p, &payload_path).expect("Failed to stage embedded rusty-player.exe payload");
        } else {
            let _ = fs::write(&payload_path, b"");
        }
    } else if !payload_path.exists() {
        let _ = fs::write(&payload_path, b"");
    }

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
