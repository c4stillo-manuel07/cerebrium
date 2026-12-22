//! Windows registry read helpers for Cerebrium.

pub const APP_KEY: &str = "Software\\Cerebrium\\Cerebrium";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Cerebrium";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Cerebrium") },
        RegValue { name: "Version",     value: String::from("v1.8.14") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Cerebrium") },
        RegValue { name: "Publisher",       value: String::from("Cerebrium") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Cerebrium\\uninstall.exe\"") },
    ]
}
