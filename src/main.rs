mod animation;
mod player;
mod scene;
mod types;
mod widgets;

fn main() {
    let mut my_scene = scene::Scene::new(1920, 1080);

    let mut rect = my_scene.rectangle();
    my_scene.animate(&mut [rect.x(1920, 1000, None), rect.y(1080, 1000, None)]);

    let mut player = player::Player::new(&my_scene);
    while let Some(f) = player.next_frame() {
        println!("{:?}", f)
    }
}
