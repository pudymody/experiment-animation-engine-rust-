#[derive(Debug, Clone, Copy)]
pub enum Value {
    Number(u64),
}

impl Into<u64> for Value {
    fn into(self) -> u64 {
        match self {
            Value::Number(val) => val,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct AnimationFrame {
    idx: crate::types::Idx,
    field: &'static str,
    value: Value,
}

impl AnimationFrame {
    pub fn id(&self) -> crate::types::Idx {
        return self.idx;
    }

    pub fn field(&self) -> &'static str {
        return self.field;
    }

    pub fn value(&self) -> Value {
        return self.value;
    }
}

pub type Easing = fn(f64) -> f64;
pub type Step = fn(from: u64, easing: f64, range: u64) -> u64;

pub struct Animation {
    idx: crate::types::Idx,
    from: u64,

    duration_ms: u64,
    fps: u64,

    easing: Easing,
    step: Step,

    field: &'static str,

    current: u64,
    total: u64,
    range: u64,
}

impl Animation {
    pub fn new(
        idx: crate::types::Idx,
        field: &'static str,
        from: u64,
        to: u64,
        duration_ms: u64,
    ) -> Self {
        let default = Animation::default();
        return Animation {
            idx: idx,
            from: from,
            field: field,
            current: 0,
            duration_ms: duration_ms,
            total: (duration_ms * default.fps) / 1000,
            range: to - from,

            ..default
        };
    }

    pub fn easing(&mut self, ease: Easing) -> &mut Self {
        self.easing = ease;
        return self;
    }

    pub fn step(&mut self, step: Step) -> &mut Self {
        self.step = step;
        return self;
    }

    pub fn fps(&mut self, fps: u64) -> &mut Self {
        self.fps = fps;
        self.total = (self.duration_ms * fps) / 1000;
        return self;
    }
}

impl Default for Animation {
    fn default() -> Self {
        return Animation {
            idx: 0,
            from: 0,

            duration_ms: 0,
            fps: 60,

            easing: easing_linear,
            step: step_interpolate,

            field: "",
            current: 0,
            total: 0,
            range: 0,
        };
    }
}

impl Iterator for Animation {
    type Item = AnimationFrame;
    fn next(&mut self) -> Option<Self::Item> {
        if self.current == 0 {
            self.current += 1;
            return Some(AnimationFrame {
                idx: self.idx,
                field: self.field,
                value: Value::Number(self.from),
            });
        }

        if self.current >= self.total {
            return None;
        }

        self.current += 1;
        let ease = (self.easing)(self.current as f64 / self.fps as f64);
        let value = (self.step)(self.from, ease, self.range);

        return Some(AnimationFrame {
            idx: self.idx,
            field: self.field,
            value: Value::Number(value),
        });
    }
}

fn step_interpolate(from: u64, easing: f64, range: u64) -> u64 {
    return ((from as f64) + easing * (range as f64)) as u64;
}

fn easing_linear(x: f64) -> f64 {
    return x;
}
