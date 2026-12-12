#[cfg(target_os = "windows")]
pub fn is_on_battery() -> bool {
    use windows::Win32::System::Power::{
        GetSystemPowerStatus,
        SYSTEM_POWER_STATUS,
    };

    unsafe {
        let mut status = SYSTEM_POWER_STATUS::default();

        if GetSystemPowerStatus(&mut status).is_ok() {
            return status.ACLineStatus == 0;
        }
    }

    false
}

#[cfg(not(target_os = "windows"))]
pub fn is_on_battery() -> bool {
    false
}