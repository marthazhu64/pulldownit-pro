//! Windows registry read helpers for Pulldownit Pro.

pub const APP_KEY: &str = "Software\\Pulldownit\\Pulldownit Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Pulldownit Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Pulldownit Pro") },
        RegValue { name: "Version",     value: String::from("v2.2.3") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Pulldownit Pro") },
        RegValue { name: "Publisher",       value: String::from("Pulldownit") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Pulldownit Pro\\uninstall.exe\"") },
    ]
}
