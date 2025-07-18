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
pub type Step = fn(from: u64, easing: f64, range: i64) -> u64;

pub struct Animation {
    idx: crate::types::Idx,
    from: u64,

    fps: u64,

    easing: Easing,
    step: Step,

    field: &'static str,

    current: u64,
    total: u64,
    current_delay: u64,
    total_delay: u64,
    range: i64,
}

pub struct AnimationOptions {
    pub easing: Option<Easing>,
    pub step: Option<Step>,
    pub fps: Option<u64>,
    pub delay_ms: Option<u64>,
}

impl Default for AnimationOptions {
    fn default() -> AnimationOptions {
        return AnimationOptions {
            easing: Some(easing_linear),
            step: Some(step_interpolate),
            fps: Some(60),
            delay_ms: Some(0),
        };
    }
}

impl Animation {
    pub fn new(
        idx: crate::types::Idx,
        field: &'static str,
        from: u64,
        to: u64,
        duration_ms: u64,
        opts: Option<AnimationOptions>,
    ) -> Self {
        let options = opts.unwrap_or_default();
        let fps = options.fps.unwrap_or(60);
        let delay_ms = options.delay_ms.unwrap_or(0);
        let easing = options.easing.unwrap_or(easing_linear);
        let step = options.step.unwrap_or(step_interpolate);

        return Animation {
            idx: idx,
            from: from,
            field: field,
            current: 0,
            fps: fps,
            total: (duration_ms * fps) / 1000,
            current_delay: 0,
            total_delay: (delay_ms * fps) / 1000,
            range: to as i64 - from as i64,
            easing: easing,
            step: step,
        };
    }
}

impl Iterator for Animation {
    type Item = AnimationFrame;
    fn next(&mut self) -> Option<Self::Item> {
        if self.current_delay < self.total_delay {
            self.current_delay += 1;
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

fn step_interpolate(from: u64, easing: f64, range: i64) -> u64 {
    return ((from as f64) + easing * (range as f64)) as u64;
}

fn easing_linear(x: f64) -> f64 {
    return x;
}
