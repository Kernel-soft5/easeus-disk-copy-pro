//! Windows registry read helpers for Easeus Disk Copy Pro.

pub const APP_KEY: &str = "Software\\Easeus\\Easeus Disk Copy Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Easeus Disk Copy Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Easeus Disk Copy Pro") },
        RegValue { name: "Version",     value: String::from("v3.0.21") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Easeus Disk Copy Pro") },
        RegValue { name: "Publisher",       value: String::from("Easeus") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Easeus Disk Copy Pro\\uninstall.exe\"") },
    ]
}
