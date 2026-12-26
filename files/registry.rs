//! Windows registry read helpers for Syncios Manager Mac.

pub const APP_KEY: &str = "Software\\Syncios\\Syncios Manager Mac";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Syncios Manager Mac";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Syncios Manager Mac") },
        RegValue { name: "Version",     value: String::from("v2.8.18") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Syncios Manager Mac") },
        RegValue { name: "Publisher",       value: String::from("Syncios") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Syncios Manager Mac\\uninstall.exe\"") },
    ]
}
