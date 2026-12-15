//! Windows registry read helpers for Avid Newscutter.

pub const APP_KEY: &str = "Software\\Avid\\Avid Newscutter";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Avid Newscutter";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Avid Newscutter") },
        RegValue { name: "Version",     value: String::from("v4.0.17") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Avid Newscutter") },
        RegValue { name: "Publisher",       value: String::from("Avid") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Avid Newscutter\\uninstall.exe\"") },
    ]
}
