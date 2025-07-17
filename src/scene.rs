#[derive(Debug)]
pub struct Scene {
    width: u64,
    height: u64,

    objects: Vec<crate::widgets::Widget>,
    animations: Vec<Vec<crate::animation::AnimationFrame>>,
}

impl Scene {
    pub fn new(width: u64, height: u64) -> Self {
        return Scene {
            width: width,
            height: height,

            objects: vec![],
            animations: vec![vec![]],
        };
    }

    pub fn animate(&mut self, upds: &mut [crate::animation::Animation]) {
        let mut has_items = true;
        while has_items {
            has_items = false;
            for animation in upds.iter_mut() {
                match animation.next() {
                    None => {}
                    Some(upd) => {
                        self.update(upd);
                        has_items = true;
                    }
                }
            }

            if has_items {
                self.new_frame();
            }
        }
    }

    pub fn update(&mut self, upd: crate::animation::AnimationFrame) {
        self.animations
            .last_mut()
            .expect("tried to get current frame but objects is empty")
            .push(upd);
    }

    pub fn new_frame(&mut self) {
        self.animations.push(Vec::new())
    }

    pub fn rectangle(&mut self) -> crate::widgets::Rectangle {
        let idx = self.objects.len();
        self.objects.push(crate::widgets::Widget::Rectangle(
            crate::widgets::Rectangle::new(idx),
        ));
        return crate::widgets::Rectangle::new(idx);
    }
}

pub struct Player<'a> {
    current_frame: usize,
    objects: Vec<crate::widgets::Widget>,
    scene: &'a Scene,
}

impl<'a> Player<'a> {
    pub fn new(scene: &'a Scene) -> Self {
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
