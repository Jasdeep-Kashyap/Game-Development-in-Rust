use crate::map::{cell, cell_at, is_goal, is_wall, MAP_SIZE, SIZE};
use crate::window::{FB_H, FB_W};
use sdl3::keyboard::Keycode;
use std::collections::HashSet;
use std::sync::LazyLock;

const TEX_SIZE: usize = 64;
const TAN_HALF_FOV: f32 = 0.57735027;

struct Textures {
    wall: [[u8; 3]; TEX_SIZE * TEX_SIZE],
    floor: [[u8; 3]; TEX_SIZE * TEX_SIZE],
    ceil: [[u8; 3]; TEX_SIZE * TEX_SIZE],
}

static TEXTURES: LazyLock<Textures> = LazyLock::new(build_textures);

fn hash(x: usize, y: usize, seed: u32) -> u8 {
    let mut n = (x as u32).wrapping_mul(374761393)
        ^ (y as u32).wrapping_mul(668265263)
        ^ seed.wrapping_mul(1442695041);
    n = (n ^ (n >> 13)).wrapping_mul(1274126177);
    ((n ^ (n >> 16)) & 0xFF) as u8
}

fn build_textures() -> Textures {
    let mut wall = [[0u8; 3]; TEX_SIZE * TEX_SIZE];
    let mut floor = [[0u8; 3]; TEX_SIZE * TEX_SIZE];
    let mut ceil = [[0u8; 3]; TEX_SIZE * TEX_SIZE];

    for y in 0..TEX_SIZE {
        for x in 0..TEX_SIZE {
            let idx = y * TEX_SIZE + x;
            let g1 = (hash(x, y, 1) % 28) as i16 - 14;
            let g2 = (hash(x / 2, y / 2, 2) % 18) as i16 - 9;

            let row_mortar = y % 16 == 0;
            let offset = if (y / 16) % 2 == 0 { 0 } else { 16 };
            let col_mortar = (x + offset) % 32 == 0;
            wall[idx] = if row_mortar || col_mortar {
                [52, 54, 58]
            } else {
                [
                    (126 + g1 + g2).clamp(60, 200) as u8,
                    (128 + g1 + g2).clamp(60, 200) as u8,
                    (134 + g1 + g2).clamp(60, 210) as u8,
                ]
            };

            let f_mortar = x % 32 == 0 || y % 32 == 0;
            floor[idx] = if f_mortar {
                [42, 40, 38]
            } else {
                [
                    (98 + g1).clamp(45, 160) as u8,
                    (92 + g1).clamp(45, 160) as u8,
                    (86 + g1).clamp(45, 160) as u8,
                ]
            };

            let c_mortar = (x + (y / 16) * 8) % 24 == 0 || y % 16 == 0;
            ceil[idx] = if c_mortar {
                [34, 36, 42]
            } else {
                [
                    (72 + g2).clamp(35, 130) as u8,
                    (75 + g2).clamp(35, 130) as u8,
                    (84 + g2).clamp(35, 140) as u8,
                ]
            };
        }
    }

    Textures { wall, floor, ceil }
}

pub struct Player {
    pub x: f32,
    pub y: f32,
    pub angle: f32,
    pub won: bool,
    pub dev_mode: bool,
}

impl Player {
    pub fn new() -> Self {
        Self { x: 1.5 * SIZE, y: 1.5 * SIZE, angle: 0.0, won: false, dev_mode: false }
    }

    pub fn update(&mut self, held: &HashSet<Keycode>, pressed: &[Keycode]) {
        for &key in pressed {
            if key == Keycode::LeftBracket {
                self.dev_mode = !self.dev_mode;
            } else if key == Keycode::R && self.won {
                *self = Self::new();
                return;
            }
        }
        if self.won {
            return;
        }
        if held.contains(&Keycode::A) {
            self.angle += 1.5;
        }
        if held.contains(&Keycode::D) {
            self.angle -= 1.5;
        }
        let (dx, dy) = direction(self.angle);
        if held.contains(&Keycode::W) {
            self.move_by(dx * 2.0, dy * 2.0);
        }
        if held.contains(&Keycode::S) {
            self.move_by(-dx * 2.0, -dy * 2.0);
        }
    }

    fn move_by(&mut self, mx: f32, my: f32) {
        if !blocked(self.x + mx, self.y) {
            self.x += mx;
        }
        if !blocked(self.x, self.y + my) {
            self.y += my;
        }
        if is_goal(self.x, self.y) {
            self.won = true;
        }
    }

    pub fn draw(&self, fb: &mut [u8]) {
        if self.won {
            fb.fill(0);
            draw_text(fb, "YOU WIN!!!", 79, 107, 6, [255, 255, 255]);
            return;
        }

        let tex = &*TEXTURES;
        let (dx, dy) = direction(self.angle);
        let left_x = dx + dy * TAN_HALF_FOV;
        let left_y = dy - dx * TAN_HALF_FOV;
        let right_x = dx - dy * TAN_HALF_FOV;
        let right_y = dy + dx * TAN_HALF_FOV;

        let half_h = FB_H / 2;
        for y in (half_h + 1)..FB_H {
            let p = (y - half_h) as f32;
            let row_dist = (0.5 * SIZE * FB_H as f32) / p;
            let step_x = row_dist * (right_x - left_x) / FB_W as f32;
            let step_y = row_dist * (right_y - left_y) / FB_W as f32;
            let mut fx = self.x + row_dist * left_x;
            let mut fy = self.y + row_dist * left_y;
            let shade = (1.0 / (1.0 + row_dist * 0.0022)).clamp(0.18, 1.0);
            let ceil_y = FB_H - 1 - y;

            for x in 0..FB_W {
                let tx = (fx.rem_euclid(SIZE) / SIZE * TEX_SIZE as f32) as usize % TEX_SIZE;
                let ty = (fy.rem_euclid(SIZE) / SIZE * TEX_SIZE as f32) as usize % TEX_SIZE;
                let tidx = ty * TEX_SIZE + tx;

                let fc = if cell_at(fx, fy) == 2 {
                    [240, 200, 60]
                } else {
                    tex.floor[tidx]
                };
                let cc = tex.ceil[tidx];

                let f_off = (y * FB_W + x) * 3;
                fb[f_off] = (fc[0] as f32 * shade) as u8;
                fb[f_off + 1] = (fc[1] as f32 * shade) as u8;
                fb[f_off + 2] = (fc[2] as f32 * shade) as u8;

                let c_off = (ceil_y * FB_W + x) * 3;
                fb[c_off] = (cc[0] as f32 * shade) as u8;
                fb[c_off + 1] = (cc[1] as f32 * shade) as u8;
                fb[c_off + 2] = (cc[2] as f32 * shade) as u8;

                fx += step_x;
                fy += step_y;
            }
        }

        let horizon_off = half_h * FB_W * 3;
        fb[horizon_off..horizon_off + FB_W * 3].fill(20);

        for col in 0..FB_W {
            let t = col as f32 / FB_W as f32;
            let rx = left_x + (right_x - left_x) * t;
            let ry = left_y + (right_y - left_y) * t;

            let v = cast(self.x, self.y, rx, ry, is_wall);
            let h = cast(self.y, self.x, ry, rx, |a, b| is_wall(b, a));
            let (dist, hit_pos, side_shade) = if v < h {
                (v, self.y + ry * v, 0.78)
            } else {
                (h, self.x + rx * h, 1.0)
            };

            let tx = (hit_pos.rem_euclid(SIZE) / SIZE * TEX_SIZE as f32) as usize % TEX_SIZE;
            let wall_h = (SIZE * FB_H as f32 / dist.max(1.0)) as isize;
            let start = (half_h as isize - wall_h / 2).max(0) as usize;
            let end = (half_h as isize + wall_h / 2).min(FB_H as isize) as usize;
            let shade = (1.0 / (1.0 + dist * 0.0022)).clamp(0.18, 1.0) * side_shade;

            for y in start..end {
                let v_frac = (y as isize - (half_h as isize - wall_h / 2)) as f32 / wall_h.max(1) as f32;
                let ty = ((v_frac * TEX_SIZE as f32) as usize).min(TEX_SIZE - 1);
                let c = tex.wall[ty * TEX_SIZE + tx];
                let off = (y * FB_W + col) * 3;
                fb[off] = (c[0] as f32 * shade) as u8;
                fb[off + 1] = (c[1] as f32 * shade) as u8;
                fb[off + 2] = (c[2] as f32 * shade) as u8;
            }
        }

        if self.dev_mode {
            self.draw_minimap(fb);
        }
    }

    fn draw_minimap(&self, fb: &mut [u8]) {
        let ox = 4usize;
        let oy = 4usize;
        let scale = 10usize;
        let size = MAP_SIZE * scale;

        for y in (oy - 1)..=(oy + size) {
            for x in (ox - 1)..=(ox + size) {
                if x < FB_W && y < FB_H {
                    let off = (y * FB_W + x) * 3;
                    fb[off] = 90;
                    fb[off + 1] = 95;
                    fb[off + 2] = 110;
                }
            }
        }

        for row in 0..MAP_SIZE {
            for col in 0..MAP_SIZE {
                let c = match cell(row, col) {
                    1 => [180, 180, 190],
                    2 => [245, 205, 50],
                    _ => [20, 22, 28],
                };
                for sy in 0..scale {
                    for sx in 0..scale {
                        let px = ox + col * scale + sx;
                        let py = oy + row * scale + sy;
                        let off = (py * FB_W + px) * 3;
                        fb[off] = c[0];
                        fb[off + 1] = c[1];
                        fb[off + 2] = c[2];
                    }
                }
            }
        }

        let px = ox as f32 + (self.x / SIZE) * scale as f32;
        let py = oy as f32 + (self.y / SIZE) * scale as f32;
        let (dx, dy) = direction(self.angle);
        for step in 1..=5 {
            let lx = (px + dx * step as f32) as usize;
            let ly = (py + dy * step as f32) as usize;
            if lx < FB_W && ly < FB_H {
                let off = (ly * FB_W + lx) * 3;
                fb[off] = 80;
                fb[off + 1] = 240;
                fb[off + 2] = 120;
            }
        }
        for dy_p in -1isize..=1 {
            for dx_p in -1isize..=1 {
                let dot_x = (px as isize + dx_p).max(0) as usize;
                let dot_y = (py as isize + dy_p).max(0) as usize;
                if dot_x < FB_W && dot_y < FB_H {
                    let off = (dot_y * FB_W + dot_x) * 3;
                    fb[off] = 255;
                    fb[off + 1] = 70;
                    fb[off + 2] = 70;
                }
            }
        }
    }
}

fn blocked(x: f32, y: f32) -> bool {
    let r = 8.0;
    is_wall(x - r, y - r) || is_wall(x + r, y - r) || is_wall(x - r, y + r) || is_wall(x + r, y + r)
}

fn direction(degrees: f32) -> (f32, f32) {
    let a = degrees.to_radians();
    (a.cos(), -a.sin())
}

fn cast(a: f32, b: f32, da: f32, db: f32, wall: impl Fn(f32, f32) -> bool) -> f32 {
    if da.abs() > 0.0001 {
        let offset = if da > 0.0 { SIZE } else { -0.001 };
        let mut line = (a / SIZE).floor() * SIZE + offset;
        for _ in 0..(MAP_SIZE * 2) {
            let distance = (line - a) / da;
            if distance > 0.0 && wall(line, b + db * distance) {
                return distance;
            }
            line += SIZE.copysign(da);
        }
    }
    10000.0
}

fn draw_text(fb: &mut [u8], text: &str, start_x: usize, start_y: usize, scale: usize, color: [u8; 3]) {
    for (ci, ch) in text.bytes().enumerate() {
        let glyph = glyph_5x7(ch);
        for row in 0..7 {
            for col in 0..5 {
                if (glyph[row] >> (4 - col)) & 1 == 1 {
                    for sy in 0..scale {
                        for sx in 0..scale {
                            let px = start_x + ci * 6 * scale + col * scale + sx;
                            let py = start_y + row * scale + sy;
                            if px < FB_W && py < FB_H {
                                let off = (py * FB_W + px) * 3;
                                fb[off] = color[0];
                                fb[off + 1] = color[1];
                                fb[off + 2] = color[2];
                            }
                        }
                    }
                }
            }
        }
    }
}

fn glyph_5x7(ch: u8) -> [u8; 7] {
    match ch {
        b'I' => [0b11111, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b11111],
        b'N' => [0b10001, 0b11001, 0b10101, 0b10101, 0b10011, 0b10001, 0b10001],
        b'O' => [0b01110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110],
        b'U' => [0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110],
        b'W' => [0b10001, 0b10001, 0b10001, 0b10101, 0b10101, 0b11011, 0b10001],
        b'Y' => [0b10001, 0b10001, 0b01010, 0b00100, 0b00100, 0b00100, 0b00100],
        b'!' => [0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00000, 0b00100],
        _ => [0; 7],
    }
}
