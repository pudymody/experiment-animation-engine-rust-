pub struct Scene(pub engine::scene::Scene);
impl mlua::UserData for Scene {
    fn add_fields<F: mlua::UserDataFields<Self>>(fields: &mut F) {
        fields.add_field_method_get("width", |_, this| Ok(this.0.width()));
        fields.add_field_method_get("height", |_, this| Ok(this.0.height()));
    }

    fn add_methods<M: mlua::UserDataMethods<Self>>(methods: &mut M) {
        methods.add_method("new_rectangle", |_, _, _: ()| {
            return Ok(crate::rectangle::Rectangle(
                engine::widgets::Rectangle::default(),
            ));
        });

        methods.add_method_mut(
            "add_rectangle",
            |_, scene: &mut Scene, mut value: mlua::UserDataRefMut<crate::rectangle::Rectangle>| {
                scene.0.add_rectangle(&mut value.0);
                return Ok(());
            },
        );

        methods.add_method("new_circle", |_, _, _: ()| {
            return Ok(crate::circle::Circle(engine::widgets::Circle::default()));
        });

        methods.add_method_mut(
            "add_circle",
            |_, scene: &mut Scene, mut value: mlua::UserDataRefMut<crate::circle::Circle>| {
                scene.0.add_circle(&mut value.0);
                return Ok(());
            },
        );

        methods.add_method_mut("wait", |_, scene: &mut Scene, duration: u64| {
            scene.0.wait(duration);
            return Ok(());
        });

        methods.add_method_mut("new_frame", |_, scene: &mut Scene, _: ()| {
            scene.0.new_frame();
            return Ok(());
        });

        methods.add_method_mut(
            "animate",
            |_, scene: &mut Scene, animation: mlua::Variadic<crate::animation::Animation>| {
                let mut unwrapped = Vec::with_capacity(animation.len());
                unwrapped.extend(animation.iter().map(|f| f.0));

                scene.0.animate(unwrapped.as_mut_slice());
                return Ok(());
            },
        );
    }
}
