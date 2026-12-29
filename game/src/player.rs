use crate::map::{draw_box, is_wall, SIZE};
use crate::window::{draw, LINES, POINTS};
use sdl3::keyboard::Keycode;

pub struct Player {
    pub x: f32,
    pub y: f32,
    pub angle: f32,
}

impl Player {
    pub fn press(&mut self, key: Keycode) {
        let (dx, dy) = direction(self.angle);
        match key {
            Keycode::A => self.angle += 5.0,
            Keycode::D => self.angle -= 5.0,
            Keycode::W => (self.x, self.y) = (self.x + dx * 5.0, self.y + dy * 5.0),
            Keycode::S => (self.x, self.y) = (self.x - dx * 5.0, self.y - dy * 5.0),
            _ => {}
        }
    }

    pub fn draw(&self) {
        let (x, y) = (self.x, self.y);
        let (dx, dy) = direction(self.angle);
        draw(POINTS, 8.0, [1.0, 1.0, 0.0], &[(x, y)]);
        draw(LINES, 4.0, [1.0, 1.0, 0.0], &[(x, y), (x + dx * 20.0, y + dy * 20.0)]);
        draw_box(526.0, 0.0, 1006.0, 160.0, [0.0, 1.0, 1.0]);
        draw_box(526.0, 160.0, 1006.0, 320.0, [0.0, 0.0, 1.0]);

        for i in 0..60 {
            let angle = self.angle + 30.0 - i as f32;
            let (dx, dy) = direction(angle);
            let v = cast(x, y, dx, dy, is_wall);
            let h = cast(y, x, dy, dx, |a, b| is_wall(b, a));
            let near = v.min(h);
            let green = if v < h { 0.6 } else { 0.8 };
            let color = [0.0, green, 0.0];
            draw(LINES, 2.0, color, &[(x, y), (x + dx * near, y + dy * near)]);

            let flat = near * (self.angle - angle).to_radians().cos();
            let height = (SIZE * 320.0 / flat).min(320.0);
            let top = 160.0 - height / 2.0;
            let column = 530.0 + i as f32 * 8.0;
            draw(LINES, 8.0, color, &[(column, top), (column, top + height)]);
        }
    }
}

fn direction(degrees: f32) -> (f32, f32) {
    let a = degrees.to_radians();
    (a.cos(), -a.sin())
}

fn cast(a: f32, b: f32, da: f32, db: f32, wall: impl Fn(f32, f32) -> bool) -> f32 {
    if da.abs() > 0.001 {
        let offset = if da > 0.0 { SIZE } else { -0.001 };
        let mut line = (a / SIZE).floor() * SIZE + offset;
        for _ in 0..8 {
            let distance = (line - a) / da;
            if wall(line, b + db * distance) {
                return distance;
            }
            line += SIZE.copysign(da);
        }
    }
    1000.0
}
