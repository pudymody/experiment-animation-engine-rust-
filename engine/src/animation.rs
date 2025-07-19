#[derive(Debug, Clone, Copy)]
pub enum Value {
    Number(u64),
    Color(crate::types::Color),
}

impl Into<u64> for Value {
    fn into(self) -> u64 {
        match self {
            Value::Number(val) => val,
            Value::Color(_) => panic!("tried to convert a color into a u64"),
        }
    }
}
impl Into<[u8; 4]> for Value {
    fn into(self) -> [u8; 4] {
        match self {
            Value::Color(val) => val,
            Value::Number(_) => panic!("tried to convert a number into a [u8;4]"),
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
pub type Step = fn(from: u64, easing: f64, to: u64) -> u64;

pub struct Animation {
    idx: crate::types::Idx,
    from: Value,
    to: Value,

    fps: u64,

    easing: Easing,

    field: &'static str,

    current: u64,
    total: u64,
    current_delay: u64,
    total_delay: u64,
}

pub struct AnimationOptions {
    pub easing: Option<Easing>,
    pub fps: Option<u64>,
    pub delay_ms: Option<u64>,
}

impl Default for AnimationOptions {
    fn default() -> AnimationOptions {
        return AnimationOptions {
            easing: Some(easing_linear),
            fps: Some(60),
            delay_ms: Some(0),
        };
    }
}

impl Animation {
    pub fn new_number(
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

        return Animation {
            idx: idx,
            from: Value::Number(from),
            to: Value::Number(to),
            field: field,
            current: 0,
            fps: fps,
            total: (duration_ms * fps) / 1000,
            current_delay: 0,
            total_delay: (delay_ms * fps) / 1000,
            easing: easing,
        };
    }

    pub fn new_color(
        idx: crate::types::Idx,
        field: &'static str,
        from: crate::types::Color,
        to: crate::types::Color,
        duration_ms: u64,
        opts: Option<AnimationOptions>,
    ) -> Self {
        let options = opts.unwrap_or_default();
        let fps = options.fps.unwrap_or(60);
        let delay_ms = options.delay_ms.unwrap_or(0);
        let easing = options.easing.unwrap_or(easing_linear);

        return Animation {
            idx: idx,
            from: Value::Color(from),
            to: Value::Color(to),
            field: field,
            current: 0,
            fps: fps,
            total: (duration_ms * fps) / 1000,
            current_delay: 0,
            total_delay: (delay_ms * fps) / 1000,
            easing: easing,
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
                value: self.from,
            });
        }

        if self.current >= self.total {
            return None;
        }

        self.current += 1;
        let ease = (self.easing)(self.current as f64 / self.fps as f64);

        // as we only have two constructors, we can assure that both have the same kind
        match self.from {
            Value::Number(_) => {
                let value = step_interpolate_number(self.from.into(), ease, self.to.into());
                return Some(AnimationFrame {
                    idx: self.idx,
                    field: self.field,
                    value: Value::Number(value),
                });
            }
            Value::Color(_) => {
                let value = step_interpolate_color(self.from.into(), ease, self.to.into());
                return Some(AnimationFrame {
                    idx: self.idx,
                    field: self.field,
                    value: Value::Color(value),
                });
            }
        }
    }
}

fn step_interpolate_number(from: u64, easing: f64, to: u64) -> u64 {
    let range = to as i64 - from as i64;
    return ((from as f64) + easing * (range as f64)) as u64;
}

fn rgb2linear(channel: u8) -> f64 {
    let s: f64 = channel as f64 / 255.0;
    if s <= 0.04045 {
        return s / 12.92;
    } else {
        return ((s + 0.055) / 1.055).powf(2.4);
    }
}

fn linear2rgb(linear: f64) -> u8 {
    if linear <= 0.0031308 {
        return ((linear * 12.92) * 255.0) as u8;
    } else {
        return ((1.055 * linear.powf(1.0 / 2.4) - 0.055) * 255.0) as u8;
    }
}

fn step_interpolate_color(from: [u8; 4], easing: f64, to: [u8; 4]) -> [u8; 4] {
    let mut result: [u8; 4] = [0, 0, 0, 0];
    for i in 0..4 {
        let c1 = rgb2linear(from[i]);
        let c2 = rgb2linear(to[i]);
        let out = linear2rgb((c2 - c1) * easing + c1);
        result[i] = out;
    }

    return result;
}

fn easing_linear(x: f64) -> f64 {
    return x;
}
