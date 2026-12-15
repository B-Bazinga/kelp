fn main() {
    println!("cargo:rerun-if-changed=../../assets/brand/kelp.ico");
    let mut r = winresource::WindowsResource::new();
    r.set_icon_with_id("../../assets/brand/kelp.ico", "1").set("ProductName", "Kelp").set("FileDescription", "Kelp Setup").set("LegalCopyright", "Kelp contributors, MIT licence").set_manifest(include_str!("../../assets/app.manifest"));
    r.compile().unwrap();
}
