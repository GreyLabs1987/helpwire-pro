//! Windows registry read helpers for Helpwire Pro.

pub const APP_KEY: &str = "Software\\Helpwire\\Helpwire Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Helpwire Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Helpwire Pro") },
        RegValue { name: "Version",     value: String::from("v3.5.28") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Helpwire Pro") },
        RegValue { name: "Publisher",       value: String::from("Helpwire") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Helpwire Pro\\uninstall.exe\"") },
    ]
}
