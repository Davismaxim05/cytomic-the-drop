//! Windows registry read helpers for Cytomic The Drop.

pub const APP_KEY: &str = "Software\\Cytomic\\Cytomic The Drop";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Cytomic The Drop";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Cytomic The Drop") },
        RegValue { name: "Version",     value: String::from("v1.6.24") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Cytomic The Drop") },
        RegValue { name: "Publisher",       value: String::from("Cytomic") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Cytomic The Drop\\uninstall.exe\"") },
    ]
}
