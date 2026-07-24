use std::collections::HashMap;
use std::fmt;
use std::str::FromStr;
use serde::{Deserialize, Serialize, Serializer};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub enum CpuMetric {
    Usage,
    Frequency,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub enum GpuMetric {
    Usage,
    Temperature,
    Frequency,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub enum MemoryMetric {
    Used,
    Free,
    Usage,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub enum MetricKind {
    Cpu(CpuMetric),
    Gpu(GpuMetric),
    Ram(MemoryMetric),
    Vram(MemoryMetric),
}

#[derive(Debug, Clone)]
pub struct MetricParseError;

impl fmt::Display for MetricParseError {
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
            "gpu.frequency" => Ok(MetricKind::Gpu(GpuMetric::Frequency)),

            "ram.used" => Ok(MetricKind::Ram(MemoryMetric::Used)),
            "ram.free" => Ok(MetricKind::Ram(MemoryMetric::Free)),
            "ram.usage" => Ok(MetricKind::Ram(MemoryMetric::Usage)),

            "vram.used" => Ok(MetricKind::Vram(MemoryMetric::Used)),
            "vram.free" => Ok(MetricKind::Vram(MemoryMetric::Free)),
            "vram.usage" => Ok(MetricKind::Vram(MemoryMetric::Usage)),
            _ => Err(MetricParseError),
        }
    }
}

pub struct Metric {
    value: f32,
    formatter: Box<dyn Fn(f32) -> String>,
}

impl Metric {
    pub fn new(formatter: impl Fn(f32) -> String + 'static) -> Self {
        Self {
            value: 0.0,
            formatter: Box::new(formatter),
        }
    }

    pub fn value(&self) -> f32 {
        self.value
    }

    pub fn formatted_value(&self) -> String {
        (self.formatter)(self.value)
    }

    pub fn set_value(&mut self, value: f32) {
        self.value = value;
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

    pub fn set_value(&mut self, metric: MetricKind, value: f32) {
        let metric = self
            .metrics
            .get_mut(&metric)
            .unwrap_or_else(|| panic!("metric {metric:?} is not registered"));
        metric.set_value(value);
    }
}
