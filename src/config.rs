use crate::metric::{CpuMetric, MemoryMetric, MetricKind, MetricRef};
use crate::monitor::MonitorStore;
use crate::widget::bar::VerticalBarWidget;
use crate::widget::{GraphWidget, TextWidget, Widget};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::error::Error;
use std::path::{Path, PathBuf};
use std::{fs, io};

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub version: u32,
    pub update_interval_ms: u32,

    pub widgets: Vec<WidgetConfig>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum WidgetConfig {
    Text {
        title: String,

        #[serde(
            deserialize_with = "deserialize_metric",
            serialize_with = "serialize_metric"
        )]
        metric: MetricKind,

        #[serde(default, skip_serializing_if = "Option::is_none")]
        device_index: Option<u32>,
    },
    Graph {
        #[serde(
            deserialize_with = "deserialize_metric",
            serialize_with = "serialize_metric"
        )]
        metric: MetricKind,

        width: u16,

        #[serde(default = "max_value_default")]
        max_value: f32,

        #[serde(default, skip_serializing_if = "Option::is_none")]
        device_index: Option<u32>,
    },
    VerticalBar {
        #[serde(
            deserialize_with = "deserialize_metric",
            serialize_with = "serialize_metric"
        )]
        metric: MetricKind,

        width: u16,

        #[serde(default = "max_value_default")]
        max_value: f32,

        #[serde(default, skip_serializing_if = "Option::is_none")]
        device_index: Option<u32>,
    },
}

fn max_value_default() -> f32 {
    100.0
}

impl WidgetConfig {
    pub fn metric_ref(&self) -> Result<MetricRef, Box<dyn Error>> {
        let (metric, device_index) = match self {
            WidgetConfig::Text {
                metric,
                device_index,
                ..
            }
            | WidgetConfig::Graph {
                metric,
                device_index,
                ..
            }
            | WidgetConfig::VerticalBar {
                metric,
                device_index,
                ..
            } => (*metric, *device_index),
        };

        Ok(MetricRef::new(metric, device_index))
    }

    fn into_widget(self, metric: MetricRef) -> Box<dyn Widget> {
        match self {
            WidgetConfig::Text { title, .. } => Box::new(TextWidget::new(title, metric)),

            WidgetConfig::Graph {
                width, max_value, ..
            } => Box::new(GraphWidget::new(metric, width).with_max_value(max_value)),

            WidgetConfig::VerticalBar {
                width, max_value, ..
            } => Box::new(VerticalBarWidget::new(metric, width).with_max_value(max_value)),
        }
    }
}

fn deserialize_metric<'a, D>(deserializer: D) -> Result<MetricKind, D::Error>
where
    D: Deserializer<'a>,
{
    let value = String::deserialize(deserializer)?;
    value
        .parse()
        .map_err(|error| serde::de::Error::custom(error))
}

fn serialize_metric<S>(metric: &MetricKind, serializer: S) -> Result<S::Ok, S::Error>
where
    S: Serializer,
{
    serializer.serialize_str(&metric.to_string())
}

impl Config {
    pub fn load(file_path: &Path) -> Result<Self, Box<dyn Error>> {
        let source = fs::read_to_string(file_path)?;
        Ok(toml::from_str(&source)?)
    }

    pub fn into_widgets(
        self,
        monitor_store: &mut MonitorStore,
    ) -> Result<Vec<Box<dyn Widget>>, Box<dyn Error>> {
        let mut widgets = Vec::with_capacity(self.widgets.len());

        for widget_config in self.widgets {
            let metric = widget_config.metric_ref()?;
            monitor_store.ensure_metric(&metric)?;
            widgets.push(widget_config.into_widget(metric));
        }

        Ok(widgets)
    }
}

impl Default for Config {
    fn default() -> Config {
        Config {
            version: 1,
            update_interval_ms: 500,
            widgets: vec![
                WidgetConfig::Graph {
                    metric: MetricKind::Cpu(CpuMetric::Usage),
                    width: 40,
                    max_value: 100.0,
                    device_index: None,
                },
                WidgetConfig::Text {
                    title: "CPU".into(),
                    metric: MetricKind::Cpu(CpuMetric::Usage),
                    device_index: None,
                },
                WidgetConfig::Text {
                    title: "RAM".into(),
                    metric: MetricKind::Ram(MemoryMetric::Used),
                    device_index: None,
                },
            ],
        }
    }
}

pub fn get_or_create(app_dir: &PathBuf) -> io::Result<PathBuf> {
    let file_path = app_dir.join("config.toml");

    if !file_path.exists() || fs::metadata(&file_path)?.len() == 0 {
        fs::write(
            &file_path,
            toml::to_string_pretty(&Config::default()).unwrap(),
        )?;
    }

    Ok(file_path)
}
