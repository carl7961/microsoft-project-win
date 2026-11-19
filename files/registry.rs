//! Windows registry read helpers for Microsoft Project.

pub const APP_KEY: &str = "Software\\Microsoft\\Microsoft Project";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Microsoft Project";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Microsoft Project") },
        RegValue { name: "Version",     value: String::from("v2.9.0") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Microsoft Project") },
        RegValue { name: "Publisher",       value: String::from("Microsoft") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Microsoft Project\\uninstall.exe\"") },
    ]
}
