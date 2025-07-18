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

    pub fn width(&self) -> u64 {
        return self.width;
    }

    pub fn height(&self) -> u64 {
        return self.height;
    }

    pub fn objects(&self) -> &Vec<crate::widgets::Widget> {
        return &self.objects;
    }

    pub fn frames(&self) -> &Vec<Vec<crate::animation::AnimationFrame>> {
        return &self.animations;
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
        for _ in crate::animation::Animation::new(0, "", 0, 1, duration_ms, None) {
            self.new_frame();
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
