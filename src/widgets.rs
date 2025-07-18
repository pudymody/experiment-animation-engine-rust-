const FIELD_X: &str = "x";
const FIELD_Y: &str = "y";
const FIELD_WIDTH: &str = "width";
const FIELD_HEIGHT: &str = "height";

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

    pub fn animate_x(
        &mut self,
        to: u64,
        duration_ms: u64,
        opts: Option<crate::animation::AnimationOptions>,
    ) -> crate::animation::Animation {
        let anim =
            crate::animation::Animation::new(self.idx, FIELD_X, self.x, to, duration_ms, opts);
        self.x = to;
        return anim;
    }

    pub fn set_x(&mut self, to: u64) -> crate::animation::AnimationFrame {
        let anim = crate::animation::AnimationFrame::new(self.idx, FIELD_X, to);
        self.x = to;
        return anim;
    }

    pub fn animate_y(
        &mut self,
        to: u64,
        duration_ms: u64,
        opts: Option<crate::animation::AnimationOptions>,
    ) -> crate::animation::Animation {
        let anim =
            crate::animation::Animation::new(self.idx, FIELD_Y, self.y, to, duration_ms, opts);
        self.y = to;
        return anim;
    }

    pub fn set_y(&mut self, to: u64) -> crate::animation::AnimationFrame {
        let anim = crate::animation::AnimationFrame::new(self.idx, FIELD_Y, to);
        self.y = to;
        return anim;
    }

    pub fn animate_width(
        &mut self,
        to: u64,
        duration_ms: u64,
        opts: Option<crate::animation::AnimationOptions>,
    ) -> crate::animation::Animation {
        let anim = crate::animation::Animation::new(
            self.idx,
            FIELD_WIDTH,
            self.width,
            to,
            duration_ms,
            opts,
        );
        self.width = to;
        return anim;
    }

    pub fn set_width(&mut self, to: u64) -> crate::animation::AnimationFrame {
        let anim = crate::animation::AnimationFrame::new(self.idx, FIELD_WIDTH, to);
        self.width = to;
        return anim;
    }

    pub fn animate_height(
        &mut self,
        to: u64,
        duration_ms: u64,
        opts: Option<crate::animation::AnimationOptions>,
    ) -> crate::animation::Animation {
        let anim = crate::animation::Animation::new(
            self.idx,
            FIELD_HEIGHT,
            self.height,
            to,
            duration_ms,
            opts,
        );
        self.height = to;
        return anim;
    }

    pub fn set_height(&mut self, to: u64) -> crate::animation::AnimationFrame {
        let anim = crate::animation::AnimationFrame::new(self.idx, FIELD_HEIGHT, to);
        self.height = to;
        return anim;
    }
    pub fn handle_frame(&mut self, frame: crate::animation::AnimationFrame) {
        match frame.field() {
            FIELD_X => self.x = frame.value().into(),
            FIELD_Y => self.y = frame.value().into(),
            FIELD_WIDTH => self.width = frame.value().into(),
            FIELD_HEIGHT => self.height = frame.value().into(),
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
