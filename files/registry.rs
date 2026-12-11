//! Windows registry read helpers for Smaart.

pub const APP_KEY: &str = "Software\\Smaart\\Smaart";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Smaart";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Smaart") },
        RegValue { name: "Version",     value: String::from("v3.8.26") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Smaart") },
        RegValue { name: "Publisher",       value: String::from("Smaart") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Smaart\\uninstall.exe\"") },
    ]
}
