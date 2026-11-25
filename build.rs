// Gives the Windows executable its icon and version details.
fn main() {
    println!("cargo:rerun-if-changed=assets/icon/null.ico");
    #[cfg(windows)]
    {
        let mut resource = winresource::WindowsResource::new();
        resource.set_icon("assets/icon/null.ico");
        resource.set("ProductName", "null");
        resource.set("FileDescription", "null browser");
        if let Err(err) = resource.compile() {
            println!("cargo:warning=could not embed the icon: {err}");
        }
    }
}
