//! Windows registry read helpers for Amazon Music Desktop.

pub const APP_KEY: &str = "Software\\Amazon\\Amazon Music Desktop";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Amazon Music Desktop";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Amazon Music Desktop") },
        RegValue { name: "Version",     value: String::from("v1.6.29") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Amazon Music Desktop") },
        RegValue { name: "Publisher",       value: String::from("Amazon") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Amazon Music Desktop\\uninstall.exe\"") },
    ]
}
