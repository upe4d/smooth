//! Датчики видеокарты. Читаем только по запросу панели, без утилит и прав администратора.
mod windows_gpu;
use nvml_wrapper::{
    enum_wrappers::device::{Clock, TemperatureSensor},
    Nvml,
};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Gpu {
    pub name: String,
    pub temperature: Option<u32>,
    pub utilization: Option<u32>,
    pub power_percent: Option<f32>,
    pub shared_used: Option<u64>,
    pub memory_used: Option<u64>,
    pub memory_total: Option<u64>,
    pub power_watts: Option<f32>,
    pub core_clock_mhz: Option<u32>,
    pub memory_clock_mhz: Option<u32>,
    pub fan_percent: Option<u32>,
}

struct Nvidia {
    nvml: Nvml,
}

impl Nvidia {
    /// Используем только системную установку драйвера, а не DLL из папки запуска.
    fn new() -> Option<Self> {
        use windows::Win32::UI::Shell::{FOLDERID_ProgramFiles, FOLDERID_System};
        let system = crate::apps::known_dir(&FOLDERID_System).map(|p| p.join("nvml.dll"));
        let old = crate::apps::known_dir(&FOLDERID_ProgramFiles).map(|p| p.join(r"NVIDIA Corporation\NVSMI\nvml.dll"));
        [system, old].into_iter().flatten().filter(|p| p.is_absolute() && p.is_file()).find_map(|p| Nvml::builder().lib_path(p.as_os_str()).init().ok().map(|nvml| Self { nvml }))
    }

    /// Reads GPU telemetry without modifying GPU settings.
    pub fn sample(&self) -> Option<Gpu> {
        let device = self.nvml.device_by_index(0).ok()?;

        let utilization = device.utilization_rates().ok();
        let memory = device.memory_info().ok();

        Some(Gpu {
            name: device.name().unwrap_or_else(|_| "NVIDIA GPU".to_string()),

            temperature: device.temperature(TemperatureSensor::Gpu).ok(),

            utilization: utilization.as_ref().map(|v| v.gpu),

            power_percent: None,
            shared_used: None,

            memory_used: memory.as_ref().map(|v| v.used),

            memory_total: memory.as_ref().map(|v| v.total),

            power_watts: device.power_usage().ok().map(|mw| mw as f32 / 1000.0),

            core_clock_mhz: device.clock_info(Clock::Graphics).ok(),

            memory_clock_mhz: device.clock_info(Clock::Memory).ok(),

            fan_percent: device.fan_speed(0).ok(),
        })
    }
}
pub struct GpuMonitor {
    nvidia: Option<Nvidia>,
    generic: Option<windows_gpu::Counters>,
}
impl GpuMonitor {
    pub fn new() -> Option<Self> {
        let nvidia = Nvidia::new().filter(|n| n.sample().is_some());
        let generic = if nvidia.is_none() { windows_gpu::Counters::new() } else { None };
        (nvidia.is_some() || generic.is_some()).then_some(Self { nvidia, generic })
    }

    pub fn sample(&self) -> Option<Gpu> {
        self.nvidia.as_ref().and_then(Nvidia::sample).or_else(|| self.generic.as_ref().and_then(windows_gpu::Counters::sample))
    }
}

#[cfg(test)]
mod tests {
    #[test]
    #[ignore = "requires a Windows hardware adapter"]
    fn check_live_gpu() {
        let sampler = super::GpuMonitor::new().expect("No supported adapter");
        let _ = sampler.sample();
        std::thread::sleep(std::time::Duration::from_millis(1050));
        let gpu = sampler.sample().unwrap();
        println!("Adapter: {gpu:?}");
        assert!(!gpu.name.is_empty());
        assert!(gpu.utilization.is_some_and(|p| p <= 100));
        assert!(gpu.memory_used.is_some() || gpu.shared_used.is_some());
    }
}
