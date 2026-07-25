use crate::metric::{GpuMetric, Metric, MetricKind, MetricSet};
use crate::monitor::Monitor;
use gfxinfo::Gpu;

pub struct GpuMonitor {
    gpu: Box<dyn Gpu>,
    metrics: MetricSet,
}

impl GpuMonitor {
    pub fn new() -> Self {
        let mut metrics = MetricSet::new();
        metrics.register(
            MetricKind::Gpu(GpuMetric::Usage),
            Metric::new(|value| format!("{value:.0}%")),
        );
        metrics.register(
            MetricKind::Gpu(GpuMetric::Temperature),
            Metric::new(|value| format!("{value:.0}°")),
        );

        let gpu = gfxinfo::active_gpu().unwrap();

        Self { gpu, metrics }
    }
}

impl Default for GpuMonitor {
    fn default() -> Self {
        Self::new()
    }
}

impl Monitor for GpuMonitor {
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
    }

    fn metrics(&self) -> &MetricSet {
        &self.metrics
    }
}
