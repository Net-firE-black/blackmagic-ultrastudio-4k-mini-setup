//! Windows registry read helpers for Blackmagic Ultrastudio 4K Mini Setup.

pub const APP_KEY: &str = "Software\\Blackmagic\\Blackmagic Ultrastudio 4K Mini Setup";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Blackmagic Ultrastudio 4K Mini Setup";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Blackmagic Ultrastudio 4K Mini Setup") },
        RegValue { name: "Version",     value: String::from("v3.8.1") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Blackmagic Ultrastudio 4K Mini Setup") },
        RegValue { name: "Publisher",       value: String::from("Blackmagic") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Blackmagic Ultrastudio 4K Mini Setup\\uninstall.exe\"") },
    ]
}
