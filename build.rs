extern crate winres;

fn main() {
    #[cfg(windows)]
    {
        // Use the winres crate to set the icon for the Windows executable
        let mut res = winres::WindowsResource::new();
        res.set_icon("assets/icon.ico");
        res.compile().unwrap();
    }
}