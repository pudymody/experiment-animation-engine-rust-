use std::io::Write;

pub struct ExporterTinySkia<'a> {
    player: &'a mut engine::player::ForwardPlayer<'a>,
    skia: tiny_skia::Pixmap,
    current_frame: u64,
}

impl<'a> ExporterTinySkia<'a> {
    pub fn new(player: &'a mut engine::player::ForwardPlayer<'a>) -> Self {
        let pixmap = tiny_skia::Pixmap::new(
            player.width().try_into().unwrap(),
            player.height().try_into().unwrap(),
        )
        .unwrap();

        return ExporterTinySkia {
            player: player,
            skia: pixmap,
            current_frame: 0,
        };
    }

    pub fn export(&mut self, file: &str) -> Result<(), String> {
        let size_arg = format!("{}x{}", self.player.width(), self.player.height());
        let mut ffmpeg = std::process::Command::new("ffmpeg")
            .args(["-hide_banner", "-loglevel", "error"])
            .args(["-f", "rawvideo"])
            .args(["-pix_fmt", "rgba"])
            .args(["-s", size_arg.as_str()])
            .args(["-framerate", "60"])
            .args(["-i", "pipe:0"])
            .args(["-codec:v", "libx264"])
            .args(["-crf", "22"])
            .args(["-profile:v", "high"])
            .args(["-pix_fmt", "yuv420p"])
            .args(["-movflags", "+faststart"])
            .arg(file)
            .stdin(std::process::Stdio::piped())
            .spawn()
            .map_err(|err| err.to_string())?;
        let mut ffmpeg_stdin = ffmpeg.stdin.as_ref().ok_or("could not get ffmpeg stdin")?;
        let mut writer = std::io::BufWriter::new(&mut ffmpeg_stdin);
        let total_frames = self.player.num_frames();

        while let Some(f) = self.player.next_frame() {
            self.skia.fill(tiny_skia::Color::WHITE);
            for w in f {
                match w {
                    engine::widgets::Widget::Rectangle(rect) => {
                        let mut paint = tiny_skia::Paint::default();
                        paint.set_color_rgba8(
                            rect.background[0],
                            rect.background[1],
                            rect.background[2],
                            rect.background[3],
                        );

                        let skia_rect = tiny_skia::Rect::from_xywh(
                            rect.x as f32,
                            rect.y as f32,
                            rect.width as f32,
                            rect.height as f32,
                        )
                        .ok_or("could not build rect")?;

                        self.skia.fill_rect(
                            skia_rect,
                            &paint,
                            tiny_skia::Transform::identity(),
                            None,
                        );
                    }
                    engine::widgets::Widget::Circle(circle) => {
                        let mut paint = tiny_skia::Paint::default();
                        paint.set_color_rgba8(
                            circle.background[0],
                            circle.background[1],
                            circle.background[2],
                            circle.background[3],
                        );

                        let skia_circle = tiny_skia::PathBuilder::from_circle(
                            circle.x as f32,
                            circle.y as f32,
                            circle.radius as f32,
                        )
                        .ok_or("could not build rect")?;

                        self.skia.fill_path(
                            &skia_circle,
                            &paint,
                            tiny_skia::FillRule::Winding,
                            tiny_skia::Transform::identity(),
                            None,
                        );
                    }
                }
            }
            writer
                .write_all(self.skia.data())
                .map_err(|err| err.to_string())?;
            self.current_frame += 1;
            println!("Wrote frame {} of {}", self.current_frame, total_frames);
        }

        drop(writer);
        let exit_code = ffmpeg.wait().map_err(|err| err.to_string())?;
        if exit_code.success() {
            return Ok(());
        } else {
            return Err(String::from("ffmpeg exited with status code not 0"));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = 2 + 2;
        assert_eq!(result, 4);
    }
}
