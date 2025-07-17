pub struct Player<'a> {
    current_frame: usize,
    objects: Vec<crate::widgets::Widget>,
    scene: &'a crate::scene::Scene,
}

impl<'a> Player<'a> {
    pub fn new(scene: &'a crate::scene::Scene) -> Self {
        return Player {
            scene: scene,
            current_frame: 0,
            objects: scene.objects.clone(),
        };
    }
    pub fn num_frames(&self) -> usize {
        return self.scene.animations.len();
    }

    pub fn next_frame(&mut self) -> Option<&Vec<crate::widgets::Widget>> {
        if self.current_frame == 0 {
            self.current_frame += 1;
            return Some(&self.objects);
        }

        if self.current_frame >= self.scene.animations.len() {
            return None;
        }

        match self.scene.animations.get(self.current_frame) {
            None => None,
            Some(animations) => {
                for a in animations {
                    self.objects
                        .get_mut(a.idx)
                        .expect("tried to get object with an id that doesnt exist")
                        .handle_frame(*a);
                }
                self.current_frame += 1;
                return Some(&self.objects);
            }
        }
    }
}
