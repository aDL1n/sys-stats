use crate::metric::{DiskMetric, Metric, MetricKind, MetricSet};
use crate::monitor::Monitor;
use sysinfo::{DiskRefreshKind, Disks};

pub struct DiskMonitor {
    metrics: MetricSet,
    disks: Disks,
    device_index: u32,
}

impl DiskMonitor {
    pub fn new(device_index: u32) -> Self {
        let mut metrics = MetricSet::new();
        metrics.register(
            MetricKind::Disk(DiskMetric::Used),
            Metric::new(|value| format!("{value:.2} GB")),
        );

        metrics.register(
            MetricKind::Disk(DiskMetric::Free),
            Metric::new(|value| format!("{value:.2} GB")),
        );

        let disks = Disks::new_with_refreshed_list_specifics(
            DiskRefreshKind::everything().without_io_usage(),
        );

        Self {
            metrics,
            disks,
            device_index,
        }
    }
}

impl Monitor for DiskMonitor {
    fn update(&mut self) {
        let disk = self.disks.get(self.device_index as usize);

        if let Some(disk) = disk {
            let free = disk.available_space();
            let used = disk.total_space() - free;

            self.metrics
                .set_value(MetricKind::Disk(DiskMetric::Free), (free / 1_073_741_824) as f32);

            self.metrics
                .set_value(MetricKind::Disk(DiskMetric::Used), (used / 1_073_741_824) as f32);
        }
    }

    fn metrics(&self) -> &MetricSet {
        &self.metrics
    }
}
