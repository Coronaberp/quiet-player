fn main() {
    #[cfg(windows)]
    winresource::WindowsResource::new()
        .set_icon("assets/quiet-player.ico")
        .compile()
        .expect("failed to embed Windows app icon");
    println!("cargo:rerun-if-changed=assets/quiet-player.ico");
}
