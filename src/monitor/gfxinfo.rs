use crate::metric::{GpuMetric, MemoryMetric, Metric, MetricKind, MetricSet};
use crate::monitor::Monitor;
use gfxinfo::Gpu;

pub struct GfxMonitor {
    gpu: Box<dyn Gpu>,
    metrics: MetricSet,
}

impl GfxMonitor {
    pub fn new() -> Self {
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

        let gpu = gfxinfo::active_gpu().unwrap();

        Self { gpu, metrics }
    }
}

impl Default for GfxMonitor {
    fn default() -> Self {
        Self::new()
    }
}

impl Monitor for GfxMonitor {
    fn update(&mut self) {
        let gpu_info = self.gpu.info();

        self.metrics.set_value(
            MetricKind::Gpu(GpuMetric::Usage),
            gpu_info.load_pct() as f32,
        );
        self.metrics.set_value(
            MetricKind::Gpu(GpuMetric::Temperature),
            gpu_info.temperature() as f32,
        );
        
        let used = bytes_to_gigabytes(gpu_info.used_vram());
        let total = bytes_to_gigabytes(gpu_info.total_vram());
        let free = (total - used).max(0.0);
        let usage = percentage(used, total);

        self.metrics
            .set_value(MetricKind::Vram(MemoryMetric::Used), used);
        self.metrics
            .set_value(MetricKind::Vram(MemoryMetric::Free), free);
        self.metrics
            .set_value(MetricKind::Vram(MemoryMetric::Usage), usage);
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
