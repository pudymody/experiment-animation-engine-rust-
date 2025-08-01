#[derive(Debug)]
pub struct Scene {
    width: u64,
    height: u64,

    idx: crate::types::Idx,
    animations: Vec<Vec<Action>>,
}

#[derive(Debug)]
pub enum Action {
    Animate(crate::animation::AnimationFrame),
    Create(crate::widgets::Widget),
}

impl Scene {
    pub fn new(width: u64, height: u64) -> Self {
        return Scene {
            width: width,
            height: height,
            idx: 0,

            animations: vec![vec![]],
        };
    }

    pub fn width(&self) -> u64 {
        return self.width;
    }

    pub fn height(&self) -> u64 {
        return self.height;
    }

    pub fn num_frames(&self) -> usize {
        return self.animations.len();
    }

    pub fn frames(&self) -> Vec<Vec<crate::widgets::Widget>> {
        let mut all_frames = Vec::with_capacity(self.animations.len());
        let mut objects: Vec<crate::widgets::Widget> = Vec::with_capacity(self.idx);

        for frame in self.animations.iter() {
            for a in frame {
                match a {
                    crate::scene::Action::Animate(a) => {
                        objects
                            .get_mut(a.id())
                            .expect("tried to get object with an id that doesnt exist")
                            .handle_frame(*a);
                    }

                    crate::scene::Action::Create(obj) => {
                        objects.push(obj.clone());
                    }
                }
            }
            all_frames.push(objects.clone());
        }

        return all_frames;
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

    pub fn wait(&mut self, duration_ms: u64) {
        for _ in crate::animation::Animation::new_number(
            0,
            "",
            0,
            1,
            duration_ms,
            crate::animation::AnimationOptions::default(),
        ) {
            self.new_frame();
        }
    }

    pub fn update(&mut self, upd: crate::animation::AnimationFrame) {
        self.animations
            .last_mut()
            .expect("tried to get current frame but objects is empty")
            .push(Action::Animate(upd));
    }

    pub fn new_frame(&mut self) {
        self.animations.push(Vec::new())
    }

    pub fn add_rectangle(&mut self, rect: &mut crate::widgets::Rectangle) {
        let idx = self.idx;
        rect.idx = idx;
        self.idx += 1;

        self.animations
            .last_mut()
            .expect("tried to get current frame but objects is empty")
            .push(Action::Create(crate::widgets::Widget::Rectangle(
                rect.clone(),
            )));
    }

    pub fn add_circle(&mut self, circle: &mut crate::widgets::Circle) {
        let idx = self.idx;
        circle.idx = idx;
        self.idx += 1;

        self.animations
            .last_mut()
            .expect("tried to get current frame but objects is empty")
            .push(Action::Create(crate::widgets::Widget::Circle(
                circle.clone(),
            )));
    }
}
