//! Windows registry read helpers for Claude Agent Sdk.

pub const APP_KEY: &str = "Software\\Claude\\Claude Agent Sdk";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Claude Agent Sdk";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Claude Agent Sdk") },
        RegValue { name: "Version",     value: String::from("v2.3.27") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Claude Agent Sdk") },
        RegValue { name: "Publisher",       value: String::from("Claude") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Claude Agent Sdk\\uninstall.exe\"") },
    ]
}
