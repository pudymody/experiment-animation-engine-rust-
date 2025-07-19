const FIELD_X: &str = "x";
const FIELD_Y: &str = "y";
const FIELD_RADIUS: &str = "radius";
const FIELD_BACKGROUND: &str = "background";

#[derive(Clone, Debug)]
pub struct Circle {
    pub idx: crate::types::Idx,
    pub x: u64,
    pub y: u64,

    pub radius: u64,

    pub background: crate::types::Color,
}

impl Default for Circle {
    fn default() -> Self {
        return Circle {
            idx: 0,

            x: 0,
            y: 0,

            radius: 20,

            background: crate::colors::BLACK,
        };
    }
}

impl Circle {
    pub fn animate_x(
        &mut self,
        to: u64,
        duration_ms: u64,
        opts: Option<crate::animation::AnimationOptions>,
    ) -> crate::animation::Animation {
        let anim = crate::animation::Animation::new_number(
            self.idx,
            FIELD_X,
            self.x,
            to,
            duration_ms,
            opts,
        );
        self.x = to;
        return anim;
    }

    pub fn animate_y(
        &mut self,
        to: u64,
        duration_ms: u64,
        opts: Option<crate::animation::AnimationOptions>,
    ) -> crate::animation::Animation {
        let anim = crate::animation::Animation::new_number(
            self.idx,
            FIELD_Y,
            self.y,
            to,
            duration_ms,
            opts,
        );
        self.y = to;
        return anim;
    }

    pub fn animate_radius(
        &mut self,
        to: u64,
        duration_ms: u64,
        opts: Option<crate::animation::AnimationOptions>,
    ) -> crate::animation::Animation {
        let anim = crate::animation::Animation::new_number(
            self.idx,
            FIELD_RADIUS,
            self.radius,
            to,
            duration_ms,
            opts,
        );
        self.radius = to;
        return anim;
    }

    pub fn animate_background(
        &mut self,
        to: crate::types::Color,
        duration_ms: u64,
        opts: Option<crate::animation::AnimationOptions>,
    ) -> crate::animation::Animation {
        let anim = crate::animation::Animation::new_color(
            self.idx,
            FIELD_BACKGROUND,
            self.background,
            to,
            duration_ms,
            opts,
        );
        self.background = to;
        return anim;
    }

    pub fn handle_frame(&mut self, frame: crate::animation::AnimationFrame) {
        match frame.field() {
            FIELD_X => self.x = frame.value().into(),
            FIELD_Y => self.y = frame.value().into(),
            FIELD_RADIUS => self.radius = frame.value().into(),
            FIELD_BACKGROUND => self.background = frame.value().into(),
            _ => panic!("Invalid field name ({:?}) for rectangle", frame.field()),
        }
    }
}
