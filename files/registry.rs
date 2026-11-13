//! Windows registry read helpers for Art Money 8.

pub const APP_KEY: &str = "Software\\Art\\Art Money 8";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Art Money 8";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Art Money 8") },
        RegValue { name: "Version",     value: String::from("v1.7.15") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Art Money 8") },
        RegValue { name: "Publisher",       value: String::from("Art") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Art Money 8\\uninstall.exe\"") },
    ]
}
