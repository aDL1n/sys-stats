use crate::metric::MetricRef;
use crate::render::{Text, WidgetRenderContext};
use crate::util::{self, Position};
use crate::widget::Widget;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TextDisplayKind {
    #[default]
    Formatted,
    Percent,
}

pub struct TextWidget {
    title: String,
    metric: MetricRef,
    width: u16,
    display_kind: TextDisplayKind,
}

impl TextWidget {
    pub fn new(title: impl Into<String>, metric: MetricRef, display_kind: TextDisplayKind) -> Self {
        Self {
            title: title.into(),
            metric,
            width: 30,
            display_kind,
        }
    }
}

impl Widget for TextWidget {
    fn draw(&mut self, context: &WidgetRenderContext, position: Position, height: u16) {
        let Some(metric) = context.monitor_store.get_metric(&self.metric) else {
            return;
        };

        let value = match self.display_kind {
            TextDisplayKind::Formatted => metric.formatted_value(),
            TextDisplayKind::Percent => {
                let value = metric.value();
                let max_value = metric.max_value();

                if value.is_finite() && max_value.is_finite() && max_value > 0.0 {
                    format!("{:.0}%", value / max_value * 100.0)
                } else {
                    "—".to_string()
                }
            }
        };

        let text = Text::from(format!("{}\n{}", self.title, value));

        self.width = context.text_renderer.get_width(&text);
        let rectangle = util::rectangle(self.width, height, &position);

        context.text_renderer.draw(
            context.render_target,
            &text,
            &rectangle,
            context.white_brush,
        );
    }

    fn width(&self) -> u16 {
        self.width
    }
}
