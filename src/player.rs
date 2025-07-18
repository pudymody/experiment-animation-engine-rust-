pub struct ForwardPlayer<'a> {
    current_frame: usize,
    objects: Vec<crate::widgets::Widget>,
    scene: &'a crate::scene::Scene,
}

impl<'a> ForwardPlayer<'a> {
    pub fn new(scene: &'a crate::scene::Scene) -> Self {
        return ForwardPlayer {
            scene: scene,
            current_frame: 0,
            objects: scene.objects().clone(),
        };
    }

    pub fn width(&self) -> u64 {
        return self.scene.width();
    }

    pub fn height(&self) -> u64 {
        return self.scene.height();
    }

    pub fn num_frames(&self) -> usize {
        return self.scene.frames().len();
    }

    pub fn next_frame(&mut self) -> Option<&Vec<crate::widgets::Widget>> {
        if self.current_frame == 0 {
            self.current_frame += 1;
            return Some(&self.objects);
        }

        if self.current_frame >= self.num_frames() {
            return None;
        }

        match self.scene.frames().get(self.current_frame) {
            None => None,
            Some(animations) => {
                for a in animations {
                    self.objects
                        .get_mut(a.id())
                        .expect("tried to get object with an id that doesnt exist")
                        .handle_frame(*a);
                }
                self.current_frame += 1;
                return Some(&self.objects);
            }
        }
    }
}
