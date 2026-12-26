//! Windows registry read helpers for Wondershare Pdfelement Mac Pro.

pub const APP_KEY: &str = "Software\\Wondershare\\Wondershare Pdfelement Mac Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Wondershare Pdfelement Mac Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Wondershare Pdfelement Mac Pro") },
        RegValue { name: "Version",     value: String::from("v1.1.5") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Wondershare Pdfelement Mac Pro") },
        RegValue { name: "Publisher",       value: String::from("Wondershare") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Wondershare Pdfelement Mac Pro\\uninstall.exe\"") },
    ]
}
