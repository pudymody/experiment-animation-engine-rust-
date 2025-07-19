fn main() {
    let mut my_scene = engine::scene::Scene::new(1920, 1080);

    let total = 5;
    let gap = 10;
    let rect_width: u64 = (my_scene.width() - (total + 1) * gap) / total;
    let mut rects: Vec<engine::widgets::Rectangle> = Vec::with_capacity(total as usize);
    let mut animations: Vec<engine::animation::Animation> = Vec::with_capacity(total as usize);

    for i in 0..total {
        let mut rect = engine::widgets::Rectangle::default();
        rect.width = rect_width;
        rect.height = 200;
        rect.y = 1080 - gap - rect.height;
        rect.x = gap + (rect_width + gap) * i;
        my_scene.add_rectangle(&mut rect);

        rects.push(rect);
    }
    my_scene.new_frame();

    for i in 0..total {
        let rect = rects.get_mut(i as usize).unwrap();
        animations.push(rect.animate_y(
            gap,
            1000,
            Some(engine::animation::AnimationOptions {
                easing: Some(ezing::cubic_inout),
                fps: None,
                delay_ms: Some(250 * i),
            }),
        ));
        animations.push(rect.animate_background(
            [255, 0, 0, 255],
            1000,
            Some(engine::animation::AnimationOptions {
                easing: Some(ezing::cubic_inout),
                fps: None,
                delay_ms: Some(250 * i),
            }),
        ));
    }
    my_scene.animate(animations.as_mut_slice());

    for i in 0..total {
        let rect = rects.get_mut(i as usize).unwrap();
        animations.push(rect.animate_y(
            1080 - gap - rect.height,
            1000,
            Some(engine::animation::AnimationOptions {
                easing: Some(ezing::cubic_inout),
                fps: None,
                delay_ms: Some(250 * i),
            }),
        ));
        animations.push(rect.animate_background(
            [0, 255, 0, 255],
            1000,
            Some(engine::animation::AnimationOptions {
                easing: Some(ezing::cubic_inout),
                fps: None,
                delay_ms: Some(250 * i),
            }),
        ));
    }
    my_scene.animate(animations.as_mut_slice());

    for i in 0..total {
        let rect = rects.get_mut(i as usize).unwrap();
        animations.push(rect.animate_y(
            gap,
            1000,
            Some(engine::animation::AnimationOptions {
                easing: Some(ezing::cubic_inout),
                fps: None,
                delay_ms: Some(250 * i),
            }),
        ));
        animations.push(rect.animate_background(
            [0, 0, 255, 255],
            1000,
            Some(engine::animation::AnimationOptions {
                easing: Some(ezing::cubic_inout),
                fps: None,
                delay_ms: Some(250 * i),
            }),
        ));
    }
    my_scene.animate(animations.as_mut_slice());

    for i in 0..total {
        let rect = rects.get_mut(i as usize).unwrap();
        animations.push(rect.animate_height(
            1080 - gap * 2,
            1000,
            Some(engine::animation::AnimationOptions {
                easing: Some(ezing::cubic_inout),
                fps: None,
                delay_ms: None,
            }),
        ));
        animations.push(rect.animate_background(
            [0, 0, 0, 255],
            1000,
            Some(engine::animation::AnimationOptions {
                easing: Some(ezing::cubic_inout),
                fps: None,
                delay_ms: Some(100 * i),
            }),
        ));
    }
    my_scene.animate(animations.as_mut_slice());

    let mut player = engine::player::ForwardPlayer::new(&my_scene);

    let mut exporter = exporter_tinyskia::ExporterTinySkia::new(&mut player);
    match exporter.export() {
        Ok(_) => {}
        Err(err) => println!("{}", err),
    }
}
