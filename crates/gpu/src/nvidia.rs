use nvml_wrapper::{
  enum_wrappers::device::TemperatureSensor,
  Nvml,
};
use std::error::Error;
use crate::GpuInfo;

pub(crate) struct NvidiaGpuInfo {
  nvml: Nvml,
  device_index: u32,
}

impl GpuInfo for NvidiaGpuInfo {
  fn total_vram(&self) -> u64 {
    self.nvml
        .device_by_index(self.device_index)
        .and_then(|device| device.memory_info())
        .map(|info| info.total)
        .unwrap_or(0)
  }

  fn used_vram(&self) -> u64 {
    self.nvml
        .device_by_index(self.device_index)
        .and_then(|device| device.memory_info())
        .map(|info| info.used)
        .unwrap_or(0)
  }

  fn load_pct(&self) -> u32 {
    self.nvml
        .device_by_index(self.device_index)
        .and_then(|device| device.utilization_rates())
        .map(|usage| usage.gpu)
        .unwrap_or(0)
  }

  fn temperature(&self) -> u32 {
    self.nvml
        .device_by_index(self.device_index)
        .and_then(|device| device.temperature(TemperatureSensor::Gpu))
        .map(|temperature| temperature * 1000)
        .unwrap_or(0)
  }
}

pub(crate) fn gpu(device_index: u32) -> Result<NvidiaGpuInfo, Box<dyn Error>> {
  let nvml = Nvml::init()?;

  //check device exists
  nvml.device_by_index(device_index)?;

  Ok(NvidiaGpuInfo {
    nvml,
    device_index,
  })
}