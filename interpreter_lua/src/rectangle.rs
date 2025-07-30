#[derive(Copy, Clone, Debug)]
pub struct Rectangle(pub engine::widgets::Rectangle);
impl mlua::FromLua for Rectangle {
    fn from_lua(value: mlua::Value, _: &mlua::Lua) -> Result<Self, mlua::Error> {
        match value {
            mlua::Value::UserData(ud) => Ok(*ud.borrow_mut::<Self>()?),
            _ => unreachable!(),
        }
    }
}

impl mlua::UserData for Rectangle {
    fn add_fields<F: mlua::UserDataFields<Self>>(fields: &mut F) {
        fields.add_field_method_get("width", |_, this| Ok(this.0.width));
        fields.add_field_method_set("width", |_, this, val| {
            this.0.width = val;
            Ok(())
        });

        fields.add_field_method_get("height", |_, this| Ok(this.0.height));
        fields.add_field_method_set("height", |_, this, val| {
            this.0.height = val;
            Ok(())
        });

        fields.add_field_method_get("x", |_, this| Ok(this.0.x));
        fields.add_field_method_set("x", |_, this, val| {
            this.0.x = val;
            Ok(())
        });

        fields.add_field_method_get("y", |_, this| Ok(this.0.x));
        fields.add_field_method_set("y", |_, this, val| {
            this.0.y = val;
            Ok(())
        });

        fields.add_field_method_get("background", |_, this| Ok(this.0.background));
        fields.add_field_method_set("background", |_, this, val| {
            this.0.background = val;
            Ok(())
        });
    }

    fn add_methods<M: mlua::UserDataMethods<Self>>(methods: &mut M) {
        methods.add_method_mut(
            "animate_x",
            |_, this, opts: crate::animation::AnimationOptionsNumber| {
                let mut final_opts = engine::animation::AnimationOptions::default();
                final_opts.set_easing(opts.easing);
                final_opts.set_delay_ms(opts.delay_ms);
                let animation = this.0.animate_x(opts.to, opts.duration_ms, final_opts);
                return Ok(crate::animation::Animation(animation));
            },
        );
        methods.add_method_mut(
            "animate_y",
            |_, this, opts: crate::animation::AnimationOptionsNumber| {
                let mut final_opts = engine::animation::AnimationOptions::default();
                final_opts.set_easing(opts.easing);
                final_opts.set_delay_ms(opts.delay_ms);

                let animation = this.0.animate_y(opts.to, opts.duration_ms, final_opts);
                return Ok(crate::animation::Animation(animation));
            },
        );
        methods.add_method_mut(
            "animate_width",
            |_, this, opts: crate::animation::AnimationOptionsNumber| {
                let mut final_opts = engine::animation::AnimationOptions::default();
                final_opts.set_easing(opts.easing);
                final_opts.set_delay_ms(opts.delay_ms);

                let animation = this.0.animate_width(opts.to, opts.duration_ms, final_opts);
                return Ok(crate::animation::Animation(animation));
            },
        );
        methods.add_method_mut(
            "animate_height",
            |_, this, opts: crate::animation::AnimationOptionsNumber| {
                let mut final_opts = engine::animation::AnimationOptions::default();
                final_opts.set_easing(opts.easing);
                final_opts.set_delay_ms(opts.delay_ms);

                let animation = this.0.animate_height(opts.to, opts.duration_ms, final_opts);
                return Ok(crate::animation::Animation(animation));
            },
        );
        methods.add_method_mut(
            "animate_background",
            |_, this, opts: crate::animation::AnimationOptionsColor| {
                let mut final_opts = engine::animation::AnimationOptions::default();
                final_opts.set_easing(opts.easing);
                final_opts.set_delay_ms(opts.delay_ms);

                let animation = this
                    .0
                    .animate_background(opts.to, opts.duration_ms, final_opts);
                return Ok(crate::animation::Animation(animation));
            },
        );
    }
}
