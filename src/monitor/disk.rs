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
            let total_space = disk.total_space();
            let free = disk.available_space();
            let used = total_space - free;

            self.metrics.set_values(
                MetricKind::Disk(DiskMetric::Free),
                bytes_to_gigabytes(free),
                bytes_to_gigabytes(total_space),
            );

            self.metrics.set_values(
                MetricKind::Disk(DiskMetric::Used),
                bytes_to_gigabytes(used),
                bytes_to_gigabytes(total_space),
            );
        }
    }

    fn metrics(&self) -> &MetricSet {
        &self.metrics
    }
}

fn bytes_to_gigabytes(value: u64) -> f32 {
    const GIGABYTE: u64 = 1_073_741_824;
    (value / GIGABYTE) as f32
}
