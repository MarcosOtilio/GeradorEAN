// build.rs
fn main() {
    if cfg!(target_os = "windows") {
        let mut res = winres::WindowsResource::new();
        res.set_icon("icon.ico"); // Nome do seu arquivo .ico
        res.compile().unwrap();
    }
}