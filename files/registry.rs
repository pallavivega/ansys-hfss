//! Windows registry read helpers for Ansys Hfss.

pub const APP_KEY: &str = "Software\\Ansys\\Ansys Hfss";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Ansys Hfss";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Ansys Hfss") },
        RegValue { name: "Version",     value: String::from("v1.3.2") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Ansys Hfss") },
        RegValue { name: "Publisher",       value: String::from("Ansys") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Ansys Hfss\\uninstall.exe\"") },
    ]
}
