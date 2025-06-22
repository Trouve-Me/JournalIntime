extern crate winres;

fn main() {
    #[cfg(windows)]
    {
        // Use the winres crate to set the icon for the Windows executable
        let mut res = winres::WindowsResource::new();

        res
            .set_icon("assets/icon.ico")
            .set("FileDescription", "Journal Intime – Application sécurisée")
            .set("ProductName", "Journal Intime")
            .set("CompanyName", "Trouve‑Me")
            .set("OriginalFilename", "Journal_Intime.exe")
            .set("LegalCopyright", "©Copyright 2025 Trouve‑Me")
            .set("InternalName", "Journal Intime")
            .set("ObjectName", "Journal Intime - V1.0")
            .set("UrlInfo", "https://github.com/Trouve-Me/JournalIntime.git")
            .set("UrlInfoAbout", "https://github.com/Trouve-Me/JournalIntime.git")
            .set_version_info(winres::VersionInfo::FILEVERSION,  0x0001_0000_0000_0000)
            .set_version_info(winres::VersionInfo::PRODUCTVERSION, 0x0001_0000_0000_0000)
            .set_language(0x040C);

        res.compile().unwrap();
    }
}