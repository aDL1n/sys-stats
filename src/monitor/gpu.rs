use crate::metric::{GpuMetric, MemoryMetric, Metric, MetricKind, MetricSet};
use crate::monitor::Monitor;
use gpu::{ Gpu };

pub struct GpuMonitor {
    gpu: Gpu,
    metrics: MetricSet,
}

impl GpuMonitor {
    pub fn new(device_index: u32) -> Self {
        let mut metrics = MetricSet::default();

        metrics.register(
            MetricKind::Gpu(GpuMetric::Usage),
            Metric::new(|value| format!("{value:.0}%")),
        );
        metrics.register(
            MetricKind::Gpu(GpuMetric::Temperature),
            Metric::new(|value| format!("{value:.0}°")),
        );

        for metric in [MemoryMetric::Used, MemoryMetric::Free] {
            metrics.register(
                MetricKind::Vram(metric),
                Metric::new(|value| format!("{value:.1} GB")),
            );
        }
        metrics.register(
            MetricKind::Vram(MemoryMetric::Usage),
            Metric::new(|value| format!("{value:.0}%")),
        );

        let gpu = gpu::gpu(device_index).unwrap();

        Self { gpu, metrics }
    }
}

impl Default for GpuMonitor {
    fn default() -> Self {
        Self::new(0)
    }
}

impl Monitor for GpuMonitor {
    fn update(&mut self) {
        if let Ok(..) = self.gpu.refresh() {
            self.metrics.set_value(
                MetricKind::Gpu(GpuMetric::Usage),
                self.gpu.load_pct() as f32,
            );
            self.metrics.set_value(
                MetricKind::Gpu(GpuMetric::Temperature),
                self.gpu.temperature() as f32,
            );

            let used = bytes_to_gigabytes(self.gpu.used_vram());
            let total = bytes_to_gigabytes(self.gpu.total_vram());
            let free = (total - used).max(0.0);
            let usage = percentage(used, total);

            self.metrics
                .set_value(MetricKind::Vram(MemoryMetric::Used), used);
            self.metrics
                .set_value(MetricKind::Vram(MemoryMetric::Free), free);
            self.metrics
                .set_value(MetricKind::Vram(MemoryMetric::Usage), usage);
        }
    }

    fn metrics(&self) -> &MetricSet {
        &self.metrics
    }
}

fn bytes_to_gigabytes(value: u64) -> f32 {
    const GIGABYTE: f32 = 1_073_741_824.0;
    value as f32 / GIGABYTE
}

fn percentage(value: f32, total: f32) -> f32 {
    if total == 0.0 {
        0.0
    } else {
        value / total * 100.0
    }
}
