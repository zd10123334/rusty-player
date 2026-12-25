fn main() {
    #[cfg(windows)]
    {
        // Optional Windows metadata embedding for rusty-player.exe
        let mut res = winresource::WindowsResource::new();
        res.set("ProductName", "Rusty Player");
        res.set("FileDescription", "Rusty Player - Modern Desktop Media Player & Audio Booster");
        let _ = res.compile();
    }
}
