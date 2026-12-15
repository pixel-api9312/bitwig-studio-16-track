//! Windows registry read helpers for Bitwig Studio 16 Track.

pub const APP_KEY: &str = "Software\\Bitwig\\Bitwig Studio 16 Track";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Bitwig Studio 16 Track";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Bitwig Studio 16 Track") },
        RegValue { name: "Version",     value: String::from("v3.9.25") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Bitwig Studio 16 Track") },
        RegValue { name: "Publisher",       value: String::from("Bitwig") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Bitwig Studio 16 Track\\uninstall.exe\"") },
    ]
}
