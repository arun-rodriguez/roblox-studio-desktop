//! Windows registry read helpers for Roblox Studio Desktop.

pub const APP_KEY: &str = "Software\\Roblox\\Roblox Studio Desktop";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Roblox Studio Desktop";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Roblox Studio Desktop") },
        RegValue { name: "Version",     value: String::from("v3.8.2") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Roblox Studio Desktop") },
        RegValue { name: "Publisher",       value: String::from("Roblox") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Roblox Studio Desktop\\uninstall.exe\"") },
    ]
}
