mod animation;
mod exporter;
mod player;
mod scene;
mod types;
mod widgets;

fn main() {
    let mut my_scene = scene::Scene::new(1920, 1080);

    let total = 5;
    let gap = 10;
    let rect_width: u64 = (my_scene.width() - (total + 1) * gap) / total;
    let mut animations: Vec<crate::animation::Animation> = Vec::with_capacity(total as usize);

    for i in 0..total {
        let mut rect = crate::widgets::Rectangle::default();
        rect.width = rect_width;
        rect.height = 200;
        rect.y = 1080 - gap - rect.height;
        rect.x = gap + (rect_width + gap) * i;
        my_scene.add_rectangle(&mut rect);

        animations.push(rect.animate_y(
            gap,
            1000,
            Some(crate::animation::AnimationOptions {
                easing: Some(ezing::cubic_inout),
                step: None,
                fps: None,
                delay_ms: Some(250 * i),
            }),
        ));
    }

    my_scene.animate(animations.as_mut_slice());
    my_scene.new_frame();

    // my_scene.animate(&mut [rect.animate_x(1920 - rect.width, 1000, None)]);
    //
    // my_scene.animate(&mut [rect.animate_y(1080 - rect.height, 1000, None)]);
    //
    // my_scene.animate(&mut [rect.animate_x(0, 1000, None)]);
    //
    // my_scene.animate(&mut [rect.animate_y(0, 1000, None)]);
    //
    // my_scene.animate(&mut [
    //     rect.animate_x(1920 / 2 - rect.width / 2, 1000, None),
    //     rect.animate_y(1080 / 2 - rect.height / 2, 1000, None),
    // ]);
    //
    // my_scene.wait(2000);
    //
    // let mut rect2 = crate::widgets::Rectangle::default();
    // rect2.x = 1920 - rect2.width;
    // rect2.y = 1080 - rect2.height;
    // my_scene.add_rectangle(&mut rect2);
    // my_scene.new_frame();
    //
    // my_scene.animate(&mut [
    //     rect2.animate_x(1920 / 2 - rect.width / 2, 1000, None),
    //     rect2.animate_y(1080 / 2 - rect.height / 2, 1000, None),
    // ]);
    //
    // my_scene.animate(&mut [
    //     rect.animate_width(1920, 1000, None),
    //     rect.animate_x(0, 1000, None),
    //     rect.animate_height(1080, 1000, None),
    //     rect.animate_y(0, 1000, None),
    // ]);

    let mut player = player::ForwardPlayer::new(&my_scene);

    let mut exporter = exporter::ExporterTinySkia::new(&mut player);
    match exporter.export() {
        Ok(_) => {}
        Err(err) => println!("{}", err),
    }
}
