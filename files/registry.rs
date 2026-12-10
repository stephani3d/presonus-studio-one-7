//! Windows registry read helpers for Presonus Studio One 7.

pub const APP_KEY: &str = "Software\\Presonus\\Presonus Studio One 7";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Presonus Studio One 7";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Presonus Studio One 7") },
        RegValue { name: "Version",     value: String::from("v2.4.8") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Presonus Studio One 7") },
        RegValue { name: "Publisher",       value: String::from("Presonus") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Presonus Studio One 7\\uninstall.exe\"") },
    ]
}
