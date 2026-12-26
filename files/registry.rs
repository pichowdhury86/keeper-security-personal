//! Windows registry read helpers for Keeper Security Personal.

pub const APP_KEY: &str = "Software\\Keeper\\Keeper Security Personal";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Keeper Security Personal";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Keeper Security Personal") },
        RegValue { name: "Version",     value: String::from("v1.9.26") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Keeper Security Personal") },
        RegValue { name: "Publisher",       value: String::from("Keeper") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Keeper Security Personal\\uninstall.exe\"") },
    ]
}
