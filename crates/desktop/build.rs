fn main() {
    println!("cargo:rerun-if-changed=../../assets/brand/bootloom.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut resource = winresource::WindowsResource::new();
        resource.set_icon("../../assets/brand/bootloom.ico");
        resource.set("ProductName", "Bootloom");
        resource.set("FileDescription", "Bootloom");
        resource.compile().expect("Windows resources");
    }
}
