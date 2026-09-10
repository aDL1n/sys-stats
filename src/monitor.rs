pub mod cpu;
pub mod gpu;
pub mod ram;
mod disk;

use crate::metric::{Metric, MetricRef, MetricSet};
use crate::monitor::cpu::CpuMonitor;
use crate::monitor::disk::DiskMonitor;
use crate::monitor::gpu::GpuMonitor;
use crate::monitor::ram::RamMonitor;
use std::collections::HashMap;
use std::error::Error;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum MonitorKey {
    Cpu,
    Ram,
    Gpu { device_index: u32 },
    Disk { device_index: u32 },
}

pub trait Monitor {
    fn update(&mut self);
    fn metrics(&self) -> &MetricSet;
}

pub struct MonitorStore {
    monitors: HashMap<MonitorKey, Box<dyn Monitor>>,
}

impl Default for MonitorStore {
    fn default() -> Self {
        Self::new()
    }
}

impl MonitorStore {
    pub fn new() -> Self {
        Self {
            monitors: HashMap::new(),
        }
    }

    pub fn update_all(&mut self) {
        for monitor in self.monitors.values_mut() {
            monitor.update();
        }
    }

    pub fn ensure_metric(&mut self, metric: &MetricRef) -> Result<(), Box<dyn Error>> {
        self.ensure_monitor(metric.monitor())
    }

    fn ensure_monitor(&mut self, key: MonitorKey) -> Result<(), Box<dyn Error>> {
        if self.monitors.contains_key(&key) {
            return Ok(());
        }

        let monitor: Box<dyn Monitor> = match key {
            MonitorKey::Cpu => Box::new(CpuMonitor::new()),
            MonitorKey::Ram => Box::new(RamMonitor::new()),
            MonitorKey::Gpu { device_index } => Box::new(GpuMonitor::new(device_index)),
            MonitorKey::Disk { device_index } => Box::new(DiskMonitor::new(device_index)),
        };

        self.monitors.insert(key, monitor);

        Ok(())
    }

    pub fn get_metric(&self, reference: &MetricRef) -> Option<&Metric> {
        self.monitors
            .get(&reference.monitor())?
            .metrics()
            .get(reference.metric())
    }
}
