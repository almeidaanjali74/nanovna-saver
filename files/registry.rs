//! Windows registry read helpers for Nanovna Saver.

pub const APP_KEY: &str = "Software\\Nanovna\\Nanovna Saver";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Nanovna Saver";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Nanovna Saver") },
        RegValue { name: "Version",     value: String::from("v4.8.0") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Nanovna Saver") },
        RegValue { name: "Publisher",       value: String::from("Nanovna") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Nanovna Saver\\uninstall.exe\"") },
    ]
}
