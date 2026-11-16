//! Windows registry read helpers for Lucidpress Pro.

pub const APP_KEY: &str = "Software\\Lucidpress\\Lucidpress Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Lucidpress Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Lucidpress Pro") },
        RegValue { name: "Version",     value: String::from("v1.1.27") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Lucidpress Pro") },
        RegValue { name: "Publisher",       value: String::from("Lucidpress") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Lucidpress Pro\\uninstall.exe\"") },
    ]
}
