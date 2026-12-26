//! Windows registry read helpers for Stencyl Studio Pro.

pub const APP_KEY: &str = "Software\\Stencyl\\Stencyl Studio Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Stencyl Studio Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Stencyl Studio Pro") },
        RegValue { name: "Version",     value: String::from("v4.4.1") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Stencyl Studio Pro") },
        RegValue { name: "Publisher",       value: String::from("Stencyl") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Stencyl Studio Pro\\uninstall.exe\"") },
    ]
}
