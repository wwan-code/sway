//! Gives the program its icon, its manifest and what Explorer says about it.
fn main() {
    println!("cargo:rerun-if-changed=res");
    let mut r = winresource::WindowsResource::new();
    r.set_icon("res/sway.ico")
        .set_manifest_file("res/sway.manifest")
        .set("ProductName", "Sway")
        .set("FileDescription", "Sway")
        .set("CompanyName", "Sway contributors")
        .set("OriginalFilename", "sway.exe")
        .set("InternalName", "sway")
        .set("LegalCopyright", "Sway contributors, GPL-3.0");
    if let Err(e) = r.compile() {
        // The program works without it, for those who build without the resource compiler.
        println!("cargo:warning=no icon: {e}");
    }
}
