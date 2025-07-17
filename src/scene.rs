#[derive(Debug)]
pub struct Scene {
    width: u64,
    height: u64,

    objects: Vec<Vec<crate::widgets::Widget>>,
}

impl Scene {
    pub fn new(width: u64, height: u64) -> Self {
        return Scene {
            width: width,
            height: height,

            objects: vec![vec![]],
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
        let widget = self
            .current_frame_mut()
            .get_mut(upd.idx)
            .expect("tried to get object with idx that doesnt exists");

        match widget {
            crate::widgets::Widget::Rectangle(rect) => rect.handle_frame(upd),
        };
    }

    fn current_frame_mut(&mut self) -> &mut Vec<crate::widgets::Widget> {
        return self
            .objects
            .last_mut()
            .expect("tried to get current frame but objects is empty");
    }

    pub fn current_frame(&self) -> &Vec<crate::widgets::Widget> {
        return self
            .objects
            .last()
            .expect("tried to get current frame but objects is empty");
    }

    pub fn new_frame(&mut self) {
        let current_frame = self.current_frame();
        let mut new_frame: Vec<crate::widgets::Widget> = Vec::with_capacity(current_frame.len());

        for o in current_frame {
            new_frame.push(o.clone());
        }
        self.objects.push(new_frame);
    }

    pub fn frames(&self) -> &Vec<Vec<crate::widgets::Widget>> {
        return &self.objects;
    }

    pub fn num_frames(&self) -> usize {
        return self.objects.len();
    }

    pub fn rectangle(&mut self) -> crate::widgets::Rectangle {
        let current_frame = self.current_frame_mut();

        let idx = current_frame.len();
        current_frame.push(crate::widgets::Widget::Rectangle(
            crate::widgets::Rectangle::new(idx),
        ));
        return crate::widgets::Rectangle::new(idx);
    }
}
