//! Windows registry read helpers for Stm32Cubeide.

pub const APP_KEY: &str = "Software\\Stm32Cubeide\\Stm32Cubeide";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Stm32Cubeide";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Stm32Cubeide") },
        RegValue { name: "Version",     value: String::from("v3.4.14") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Stm32Cubeide") },
        RegValue { name: "Publisher",       value: String::from("Stm32Cubeide") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Stm32Cubeide\\uninstall.exe\"") },
    ]
}
