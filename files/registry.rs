//! Windows registry read helpers for Image Line Direct Wave.

pub const APP_KEY: &str = "Software\\Image\\Image Line Direct Wave";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Image Line Direct Wave";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Image Line Direct Wave") },
        RegValue { name: "Version",     value: String::from("v1.2.11") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Image Line Direct Wave") },
        RegValue { name: "Publisher",       value: String::from("Image") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Image Line Direct Wave\\uninstall.exe\"") },
    ]
}
