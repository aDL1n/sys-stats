use crate::monitor::MonitorKey;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fmt;
use std::fmt::Display;
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub enum CpuMetric {
    Usage,
    Frequency,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub enum GpuMetric {
    Usage,
    Temperature,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub enum MemoryMetric {
    Used,
    Free,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub enum DiskMetric {
    Used,
    Free,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub enum MetricKind {
    Cpu(CpuMetric),
    Gpu(GpuMetric),
    Ram(MemoryMetric),
    Vram(MemoryMetric),
    Disk(DiskMetric),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct MetricRef {
    metric: MetricKind,
    monitor: MonitorKey,
}

impl MetricRef {
    pub fn new(metric: MetricKind, device_index: Option<u32>) -> Self {
        let monitor = match metric {
            MetricKind::Cpu(_) => MonitorKey::Cpu,
            MetricKind::Ram(_) => MonitorKey::Ram,
            MetricKind::Gpu(_) | MetricKind::Vram(_) => MonitorKey::Gpu {
                device_index: device_index.unwrap_or(0),
            },
            MetricKind::Disk(_) => MonitorKey::Disk {
                device_index: device_index.unwrap_or(0),
            },
        };

        Self { metric, monitor }
    }

    pub fn metric(&self) -> MetricKind {
        self.metric
    }

    pub fn monitor(&self) -> MonitorKey {
        self.monitor
    }
}

#[derive(Debug, Clone)]
pub struct MetricParseError;

impl Display for MetricParseError {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        write!(formatter, "invalid metric name")
    }
}

impl FromStr for MetricKind {
    type Err = MetricParseError;

    fn from_str(string: &str) -> Result<Self, Self::Err> {
        match string {
            "cpu.usage" => Ok(MetricKind::Cpu(CpuMetric::Usage)),
            "cpu.frequency" => Ok(MetricKind::Cpu(CpuMetric::Frequency)),

            "gpu.usage" => Ok(MetricKind::Gpu(GpuMetric::Usage)),
            "gpu.temperature" => Ok(MetricKind::Gpu(GpuMetric::Temperature)),

            "ram.used" => Ok(MetricKind::Ram(MemoryMetric::Used)),
            "ram.free" => Ok(MetricKind::Ram(MemoryMetric::Free)),

            "vram.used" => Ok(MetricKind::Vram(MemoryMetric::Used)),
            "vram.free" => Ok(MetricKind::Vram(MemoryMetric::Free)),

            "disk.used" => Ok(MetricKind::Disk(DiskMetric::Used)),
            "disk.free" => Ok(MetricKind::Disk(DiskMetric::Free)),

            _ => Err(MetricParseError),
        }
    }
}

impl Display for MetricKind {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let string = match self {
            MetricKind::Cpu(metric) => match metric {
                CpuMetric::Usage => "cpu.usage",
                CpuMetric::Frequency => "cpu.frequency",
            },
            MetricKind::Gpu(metric) => match metric {
                GpuMetric::Usage => "gpu.usage",
                GpuMetric::Temperature => "gpu.temperature",
            },
            MetricKind::Ram(metric) => match metric {
                MemoryMetric::Used => "ram.used",
                MemoryMetric::Free => "ram.free",
            },
            MetricKind::Vram(metric) => match metric {
                MemoryMetric::Used => "vram.used",
                MemoryMetric::Free => "vram.free",
            },
            MetricKind::Disk(metric) => match metric {
                DiskMetric::Used => "disk.used",
                DiskMetric::Free => "disk.free",
            },
        };
        write!(formatter, "{}", string)
    }
}

pub struct Metric {
    value: f32,
    max_value: f32,
    formatter: Box<dyn Fn(f32) -> String>,
}

impl Metric {
    pub fn new(formatter: impl Fn(f32) -> String + 'static) -> Self {
        Self {
            value: 0.0,
            max_value: 1.0,
            formatter: Box::new(formatter),
        }
    }

    pub fn value(&self) -> f32 {
        self.value
    }

    pub fn max_value(&self) -> f32 {
        self.max_value
    }

    pub fn formatted_value(&self) -> String {
        (self.formatter)(self.value)
    }

    fn set_value(&mut self, value: f32) {
        self.value = value;
    }

    fn set_max_value(&mut self, value: f32) {
        self.max_value = value;
    }
}

#[derive(Default)]
pub struct MetricSet {
    metrics: HashMap<MetricKind, Metric>,
}

impl MetricSet {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(&mut self, metric_kind: MetricKind, metric: Metric) {
        self.metrics.insert(metric_kind, metric);
    }

    pub fn get(&self, monitor_kind: MetricKind) -> Option<&Metric> {
        self.metrics.get(&monitor_kind)
    }

    pub fn set_values(&mut self, metric: MetricKind, value: f32, max_value: f32) {
        let metric = self.get_mut(metric);

        metric.set_value(value);
        metric.set_max_value(max_value);
    }

    fn get_mut(&mut self, metric: MetricKind) -> &mut Metric {
        self.metrics
            .get_mut(&metric)
            .unwrap_or_else(|| panic!("metric {metric:?} is not registered"))
    }
}
