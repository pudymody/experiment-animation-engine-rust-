#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Easing {
    BackIn,
    BackInOut,
    BackOut,
    BounceIn,
    BounceInOut,
    BounceOut,
    CircIn,
    CircInOut,
    CircOut,
    CubicIn,
    CubicInOut,
    CubicOut,
    ElasticIn,
    ElasticInOut,
    ElasticOut,
    ExpoIn,
    ExpoInOut,
    ExpoOut,
    Linear,
    QuadIn,
    QuadInOut,
    QuadOut,
    QuartIn,
    QuartInOut,
    QuartOut,
    QuintIn,
    QuintInOut,
    QuintOut,
    SineIn,
    SineInOut,
    SineOut,
}

impl Easing {
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "back_in" => Some(Easing::BackIn),
            "back_inout" => Some(Easing::BackInOut),
            "back_out" => Some(Easing::BackOut),
            "bounce_in" => Some(Easing::BounceIn),
            "bounce_inout" => Some(Easing::BounceInOut),
            "bounce_out" => Some(Easing::BounceOut),
            "circ_in" => Some(Easing::CircIn),
            "circ_inout" => Some(Easing::CircInOut),
            "circ_out" => Some(Easing::CircOut),
            "cubic_in" => Some(Easing::CubicIn),
            "cubic_inout" => Some(Easing::CubicInOut),
            "cubic_out" => Some(Easing::CubicOut),
            "elastic_in" => Some(Easing::ElasticIn),
            "elastic_inout" => Some(Easing::ElasticInOut),
            "elastic_out" => Some(Easing::ElasticOut),
            "expo_in" => Some(Easing::ExpoIn),
            "expo_inout" => Some(Easing::ExpoInOut),
            "expo_out" => Some(Easing::ExpoOut),
            "linear" => Some(Easing::Linear),
            "quad_in" => Some(Easing::QuadIn),
            "quad_inout" => Some(Easing::QuadInOut),
            "quad_out" => Some(Easing::QuadOut),
            "quart_in" => Some(Easing::QuartIn),
            "quart_inout" => Some(Easing::QuartInOut),
            "quart_out" => Some(Easing::QuartOut),
            "quint_in" => Some(Easing::QuintIn),
            "quint_inout" => Some(Easing::QuintInOut),
            "quint_out" => Some(Easing::QuintOut),
            "sine_in" => Some(Easing::SineIn),
            "sine_inout" => Some(Easing::SineInOut),
            "sine_out" => Some(Easing::SineOut),
            _ => Some(Easing::Linear),
        }
    }
}
impl Into<engine::animation::Easing> for Easing {
    fn into(self) -> engine::animation::Easing {
        match self {
            Easing::BackIn => ezing::back_in,
            Easing::BackInOut => ezing::back_inout,
            Easing::BackOut => ezing::back_out,
            Easing::BounceIn => ezing::bounce_in,
            Easing::BounceInOut => ezing::bounce_inout,
            Easing::BounceOut => ezing::bounce_out,
            Easing::CircIn => ezing::circ_in,
            Easing::CircInOut => ezing::circ_inout,
            Easing::CircOut => ezing::circ_out,
            Easing::CubicIn => ezing::cubic_in,
            Easing::CubicInOut => ezing::cubic_inout,
            Easing::CubicOut => ezing::cubic_out,
            Easing::ElasticIn => ezing::elastic_in,
            Easing::ElasticInOut => ezing::elastic_inout,
            Easing::ElasticOut => ezing::elastic_out,
            Easing::ExpoIn => ezing::expo_in,
            Easing::ExpoInOut => ezing::expo_inout,
            Easing::ExpoOut => ezing::expo_out,
            Easing::Linear => ezing::linear,
            Easing::QuadIn => ezing::quad_in,
            Easing::QuadInOut => ezing::quad_inout,
            Easing::QuadOut => ezing::quad_out,
            Easing::QuartIn => ezing::quart_in,
            Easing::QuartInOut => ezing::quart_inout,
            Easing::QuartOut => ezing::quart_out,
            Easing::QuintIn => ezing::quint_in,
            Easing::QuintInOut => ezing::quint_inout,
            Easing::QuintOut => ezing::quint_out,
            Easing::SineIn => ezing::sine_in,
            Easing::SineInOut => ezing::sine_inout,
            Easing::SineOut => ezing::sine_out,
        }
    }
}
#[derive(Copy, Clone, Debug)]
pub struct Animation(pub engine::animation::Animation);
impl mlua::FromLua for Animation {
    fn from_lua(value: mlua::Value, _: &mlua::Lua) -> Result<Self, mlua::Error> {
        match value {
            mlua::Value::UserData(ud) => Ok(*ud.borrow::<Self>()?),
            _ => unreachable!(),
        }
    }
}
impl mlua::IntoLua for Animation {
    fn into_lua(self, lua: &mlua::Lua) -> Result<mlua::Value, mlua::Error> {
        let table = lua.create_any_userdata(self)?;
        return Ok(mlua::Value::UserData(table));
    }
}

const DEFAULT_EASING: &str = "linear";
#[derive(Copy, Clone, Debug)]
pub struct AnimationOptionsNumber {
    pub to: u64,
    pub duration_ms: u64,
    pub delay_ms: u64,
    pub easing: engine::animation::Easing,
}
impl mlua::FromLua for AnimationOptionsNumber {
    fn from_lua(value: mlua::Value, _: &mlua::Lua) -> Result<Self, mlua::Error> {
        match value {
            mlua::Value::Table(t) => {
                let to = t.get::<u64>("to")?;
                let duration_ms = t.get::<u64>("duration_ms")?;
                let easing_str = t
                    .get::<String>("easing")
                    .unwrap_or(DEFAULT_EASING.to_string());

                return Ok(AnimationOptionsNumber {
                    to: to,
                    duration_ms: duration_ms,
                    delay_ms: t.get::<u64>("delay_ms").unwrap_or_default(),
                    easing: Easing::from_str(easing_str.as_str())
                        .unwrap_or(Easing::Linear)
                        .into(),
                });
            }
            _ => unreachable!(),
        }
    }
}

#[derive(Copy, Clone, Debug)]
pub struct AnimationOptionsColor {
    pub to: engine::types::Color,
    pub duration_ms: u64,
    pub delay_ms: u64,
    pub easing: engine::animation::Easing,
}
impl mlua::FromLua for AnimationOptionsColor {
    fn from_lua(value: mlua::Value, _: &mlua::Lua) -> Result<Self, mlua::Error> {
        match value {
            mlua::Value::Table(t) => {
                let to = t.get::<engine::types::Color>("to")?;
                let duration_ms = t.get::<u64>("duration_ms")?;
                let easing_str = t
                    .get::<String>("easing")
                    .unwrap_or(DEFAULT_EASING.to_string());

                return Ok(AnimationOptionsColor {
                    to: to,
                    duration_ms: duration_ms,
                    delay_ms: t.get::<u64>("delay_ms").unwrap_or_default(),
                    easing: Easing::from_str(easing_str.as_str())
                        .unwrap_or(Easing::Linear)
                        .into(),
                });
            }
            _ => unreachable!(),
        }
    }
}
