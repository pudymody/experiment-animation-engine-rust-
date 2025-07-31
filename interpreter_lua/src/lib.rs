mod animation;
mod circle;
mod rectangle;
mod scene;

pub fn from_str(code: &str) -> Result<engine::scene::Scene, mlua::Error> {
    let lua = mlua::Lua::new();

    let colors_module = lua.create_table()?;
    colors_module.set("black", engine::colors::BLACK)?;
    colors_module.set("silver", engine::colors::SILVER)?;
    colors_module.set("gray", engine::colors::GRAY)?;
    colors_module.set("white", engine::colors::WHITE)?;
    colors_module.set("maroon", engine::colors::MAROON)?;
    colors_module.set("red", engine::colors::RED)?;
    colors_module.set("purple", engine::colors::PURPLE)?;
    colors_module.set("fuchsia", engine::colors::FUCHSIA)?;
    colors_module.set("green", engine::colors::GREEN)?;
    colors_module.set("lime", engine::colors::LIME)?;
    colors_module.set("olive", engine::colors::OLIVE)?;
    colors_module.set("yellow", engine::colors::YELLOW)?;
    colors_module.set("navy", engine::colors::NAVY)?;
    colors_module.set("blue", engine::colors::BLUE)?;
    colors_module.set("teal", engine::colors::TEAL)?;
    colors_module.set("aqua", engine::colors::AQUA)?;
    lua.register_module("colors", colors_module)?;

    lua.load(code).exec()?;

    let (width, height) = run_setup(&lua)?;

    return run_draw(&lua, width, height);
}

fn run_setup(lua: &mlua::Lua) -> Result<(u64, u64), mlua::Error> {
    let setup_fn = lua.globals().get::<mlua::Function>("setup")?;

    let setup_table = lua.create_table()?;
    setup_fn.call::<()>(&setup_table)?;

    let scene_width = setup_table.get::<u64>("width")?;
    if scene_width <= 0 {
        return Err(mlua::Error::RuntimeError(
            "You have to define a width > 0 in setup function".to_string(),
        ));
    }

    let scene_height = setup_table.get::<u64>("height")?;
    if scene_height <= 0 {
        return Err(mlua::Error::RuntimeError(
            "You have to define a height > 0 in setup function".to_string(),
        ));
    }

    return Ok((scene_width, scene_height));
}

fn run_draw(lua: &mlua::Lua, width: u64, height: u64) -> Result<engine::scene::Scene, mlua::Error> {
    let scene = lua.create_userdata(scene::Scene(engine::scene::Scene::new(width, height)))?;

    let draw_fn = lua.globals().get::<mlua::Function>("draw")?;
    draw_fn.call::<()>(&scene)?;

    return Ok(scene.take::<scene::Scene>()?.0);
}
