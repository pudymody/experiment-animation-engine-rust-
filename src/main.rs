mod animation;
mod exporter;
mod player;
mod scene;
mod types;
mod widgets;

fn main() {
    let mut my_scene = scene::Scene::new(1920, 1080);

    let mut rect = my_scene.rectangle();
    my_scene.animate(&mut [rect.x(1900, 1000, None), rect.y(1060, 1000, None)]);

    let mut player = player::ForwardPlayer::new(&my_scene);

    let mut exporter = exporter::ExporterTinySkia::new(&mut player);
    match exporter.export() {
        Ok(_) => {}
        Err(err) => println!("{}", err),
    }
}
