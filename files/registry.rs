//! Windows registry read helpers for Mixcraft 10 Pro.

pub const APP_KEY: &str = "Software\\Mixcraft\\Mixcraft 10 Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Mixcraft 10 Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Mixcraft 10 Pro") },
        RegValue { name: "Version",     value: String::from("v3.8.8") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Mixcraft 10 Pro") },
        RegValue { name: "Publisher",       value: String::from("Mixcraft") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Mixcraft 10 Pro\\uninstall.exe\"") },
    ]
}
