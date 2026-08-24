use crate::metric::{MetricKind, MetricRef};
use crate::render::WidgetRenderContext;
use crate::util::Position;
use crate::widget::Widget;
use windows::Win32::Graphics::Direct2D::Common::D2D_RECT_F;

static HEIGHT_PADDING: u16 = 8;
static VALUE_PADDING: u16 = 1;

pub struct VerticalBarWidget {
    metric: MetricRef,
    max_value: f32,
    width: u16,
}

impl VerticalBarWidget {
    pub fn new(metric: MetricRef, width: u16) -> Self {
        Self {
            metric,
            max_value: 100.0,
            width,
        }
    }

    pub fn with_max_value(mut self, max_value: f32) -> Self {
        self.max_value = max_value;

        self
    }
}

impl Widget for VerticalBarWidget {
    fn draw(&mut self, context: &WidgetRenderContext, position: Position, height: u16) {
        let rect = D2D_RECT_F {
            left: position.x as f32,
            top: (position.y + height - HEIGHT_PADDING) as f32,
            right: (self.width + position.x) as f32,
            bottom: (position.y + HEIGHT_PADDING) as f32,
        };

        unsafe {
            context.render_target.DrawRectangle(
                &rect,
                context.white_brush,
                1.0,
                None
            );
        }

        let value = context.monitor_store
            .get_metric(&self.metric)
            .unwrap()
            .value();

        let value_height = calculate_height(value, self.max_value, height - HEIGHT_PADDING - (VALUE_PADDING * 2));

        let rect = D2D_RECT_F {
            left: (position.x + VALUE_PADDING) as f32,
            top: (position.y + height - HEIGHT_PADDING - VALUE_PADDING) as f32 - value_height,
            right: (position.x + self.width - VALUE_PADDING) as f32,
            bottom: (position.y + height - HEIGHT_PADDING - VALUE_PADDING) as f32,
        };

        unsafe {
            context.render_target.FillRectangle(
                &rect,
                context.white_brush
            );
        }
    }

    fn width(&self) -> u16 {
        self.width
    }
}

fn calculate_height(value: f32, max_value: f32, height: u16) -> f32 {
    (value * height as f32) / max_value
}