use crate::window::{draw as draw_shape, QUADS};

pub const SIZE: f32 = 64.0;

const MAP: [[u8; 8]; 8] = [
    [1, 1, 1, 1, 1, 1, 1, 1],
    [1, 0, 1, 0, 0, 0, 0, 1],
    [1, 0, 1, 0, 0, 0, 0, 1],
    [1, 0, 1, 0, 0, 0, 0, 1],
    [1, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 0, 0, 1, 0, 1],
    [1, 0, 0, 0, 0, 0, 0, 1],
    [1, 1, 1, 1, 1, 1, 1, 1],
];

pub fn is_wall(x: f32, y: f32) -> bool {
    let row = MAP.get((y / SIZE) as usize);
    row.and_then(|r| r.get((x / SIZE) as usize)) == Some(&1)
}

pub fn draw_box(l: f32, t: f32, r: f32, b: f32, color: [f32; 3]) {
    draw_shape(QUADS, 1.0, color, &[(l, t), (l, b), (r, b), (r, t)]);
}

pub fn draw() {
    for (row, line) in MAP.iter().enumerate() {
        for (col, &cell) in line.iter().enumerate() {
            let (x, y) = (col as f32 * SIZE, row as f32 * SIZE);
            let shade = cell as f32;
            draw_box(x + 1.0, y + 1.0, x + SIZE - 1.0, y + SIZE - 1.0, [shade; 3]);
        }
    }
}
