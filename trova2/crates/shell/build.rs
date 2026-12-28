//! Gives the program its icon, its manifest and what Explorer says about it.
fn main() {
    println!("cargo:rerun-if-changed=res");
    let mut r = winresource::WindowsResource::new();
    r.set_icon("res/swoon.ico")
        .set_manifest_file("res/smooth.manifest")
        .set("ProductName", "Swoon")
        .set("FileDescription", "Swoon")
        .set("CompanyName", "Swoon, based on Smooth")
        .set("OriginalFilename", "swoon.exe")
        .set("InternalName", "swoon")
        .set("LegalCopyright", "Smooth contributors; changed by the makers of Swoon, 2026. GPL-3.0");
    if let Err(e) = r.compile() {
        // The program works without it, for those who build without the resource compiler.
        println!("cargo:warning=no icon: {e}");
    }
}
