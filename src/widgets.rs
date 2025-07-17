const FIELD_X: &str = "x";
const FIELD_Y: &str = "y";

#[derive(Clone, Debug)]
pub struct Rectangle {
    idx: crate::types::Idx,
    pub x: u64,
    pub y: u64,

    pub width: u64,
    pub height: u64,
}

impl Rectangle {
    pub fn new(idx: crate::types::Idx) -> Self {
        return Rectangle {
            idx: idx,

            x: 0,
            y: 0,

            width: 20,
            height: 20,
        };
    }

    pub fn x(
        &mut self,
        to: u64,
        duration_ms: u64,
        opts: Option<crate::animation::AnimationOptions>,
    ) -> crate::animation::Animation {
        return crate::animation::Animation::new(self.idx, FIELD_X, self.x, to, duration_ms, opts);
    }

    pub fn y(
        &mut self,
        to: u64,
        duration_ms: u64,
        opts: Option<crate::animation::AnimationOptions>,
    ) -> crate::animation::Animation {
        return crate::animation::Animation::new(self.idx, FIELD_Y, self.y, to, duration_ms, opts);
    }

    pub fn handle_frame(&mut self, frame: crate::animation::AnimationFrame) {
        match frame.field() {
            FIELD_X => self.x = frame.value().into(),
            FIELD_Y => self.y = frame.value().into(),
            _ => panic!("Invalid field name ({:?}) for rectangle", frame.field()),
        }
    }
}

#[derive(Clone, Debug)]
pub enum Widget {
    Rectangle(Rectangle),
}

impl Widget {
    pub fn handle_frame(&mut self, frame: crate::animation::AnimationFrame) {
        match self {
            Widget::Rectangle(rec) => rec.handle_frame(frame),
        }
    }
}
