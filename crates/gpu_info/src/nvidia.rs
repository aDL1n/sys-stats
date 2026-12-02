use crate::TemperatureSensor;
use nvml_wrapper::error::NvmlError;
use nvml_wrapper::{Device, Nvml};
use std::sync::OnceLock;

static NVML_INSTANCE: OnceLock<Result<Nvml, NvmlError>> = OnceLock::new();

fn get_nvml() -> Option<&'static Nvml> {
    NVML_INSTANCE.get_or_init(|| Nvml::init()).as_ref().ok()
}

pub(crate) struct NvidiaTemperatureSensor<'a> {
    device: Device<'a>,
}

impl<'a> NvidiaTemperatureSensor<'a> {
    pub(crate) fn new(device_index: u32) -> Option<Box<dyn TemperatureSensor + 'a>> {
        let device = get_nvml()?.device_by_index(device_index);

        match device {
            Ok(device) => Some(Box::new(Self { device })),
            Err(_) => None,
        }
    }
}

impl<'a> TemperatureSensor for NvidiaTemperatureSensor<'a> {
    fn get(&self) -> u32 {
        self.device
            .temperature(nvml_wrapper::enum_wrappers::device::TemperatureSensor::Gpu)
            .unwrap_or(0)
    }

    fn get_threshold(&self) -> u32 {
        self.device
            .temperature_threshold(
                nvml_wrapper::enum_wrappers::device::TemperatureThreshold::GpuMax,
            )
            .unwrap_or(100)
    }
}
