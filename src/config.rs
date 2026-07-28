use crate::metric::{CpuMetric, MemoryMetric, MetricKind};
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
    },
    Graph {
        #[serde(
            deserialize_with = "deserialize_metric",
            serialize_with = "serialize_metric"
        )]
        metric: MetricKind,

        width: u16,
        max_value: f32,
    },
    VerticalBar {
        #[serde(
            deserialize_with = "deserialize_metric",
            serialize_with = "serialize_metric"
        )]
        metric: MetricKind,

        width: u16,
        max_value: f32,
    },
}

impl WidgetConfig {
    pub fn into_widget(self) -> Box<dyn Widget> {
        match self {
            WidgetConfig::Text { title, metric } => Box::new(TextWidget::new(title, metric)),
            WidgetConfig::Graph {
                metric,
                width,
                max_value,
            } => Box::new(GraphWidget::new(metric, width).with_max_value(max_value)),
            WidgetConfig::VerticalBar {
                metric,
                width,
                max_value,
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

    pub fn into_widgets(self) -> Vec<Box<dyn Widget>> {
        self.widgets
            .into_iter()
            .map(WidgetConfig::into_widget)
            .collect()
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
                },
                WidgetConfig::Text {
                    title: "CPU".into(),
                    metric: MetricKind::Cpu(CpuMetric::Usage),
                },
                WidgetConfig::Text {
                    title: "RAM".into(),
                    metric: MetricKind::Ram(MemoryMetric::Used),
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
