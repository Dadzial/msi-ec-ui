use std::fs;
#[derive(Debug, Default, Clone)]
pub struct HardwareTemperatures {
    pub cpu_temp: f32,
    pub gpu_temp: f32,
}

fn read_sysfs_f32(path: &str) -> Result<f32, String> {
    let raw = fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
    raw.trim()
        .parse::<f32>()
        .map_err(|e| format!("{path}: {e}"))
}


impl HardwareTemperatures {
    pub fn read_temperature() -> Result<Self, String> {
        Ok(Self {
            cpu_temp: read_sysfs_f32("/sys/devices/platform/msi-ec/cpu/realtime_temperature")?,
            gpu_temp: read_sysfs_f32("/sys/devices/platform/msi-ec/gpu/realtime_temperature")?,
        })
    }
}