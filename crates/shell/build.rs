//! Gives the program its icon, its manifest and what Explorer says about it.
fn main() {
    println!("cargo:rerun-if-changed=res");
    let mut r = winresource::WindowsResource::new();
    r.set_icon("res/lintel.ico")
        .set_manifest_file("res/lintel.manifest")
        .set("ProductName", "Lintel")
        .set("FileDescription", "Lintel")
        .set("CompanyName", "Lintel contributors")
        .set("OriginalFilename", "lintel.exe")
        .set("InternalName", "lintel")
        .set("LegalCopyright", "Lintel contributors, GPL-3.0");
    if let Err(e) = r.compile() {
        // The program works without it, for those who build without the resource compiler.
        println!("cargo:warning=no icon: {e}");
    }
}
