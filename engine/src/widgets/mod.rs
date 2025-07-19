mod circle;
mod rectangle;

pub use circle::*;
pub use rectangle::*;

#[derive(Clone, Debug)]
pub enum Widget {
    Rectangle(Rectangle),
    Circle(Circle),
}

impl Widget {
    pub fn handle_frame(&mut self, frame: crate::animation::AnimationFrame) {
        match self {
            Widget::Rectangle(rec) => rec.handle_frame(frame),
            Widget::Circle(circle) => circle.handle_frame(frame),
        }
    }
}
