pub const SIZE: f32 = 64.0;
pub const MAP_SIZE: usize = 12;

const MAP: [[u8; MAP_SIZE]; MAP_SIZE] = [
    [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
    [1, 0, 1, 0, 0, 0, 0, 0, 1, 0, 1, 1],
    [1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 1],
    [1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 1],
    [1, 0, 1, 1, 1, 0, 1, 0, 1, 0, 1, 1],
    [1, 0, 1, 0, 0, 0, 1, 0, 0, 0, 1, 1],
    [1, 0, 1, 0, 1, 1, 1, 1, 1, 0, 1, 1],
    [1, 0, 1, 0, 1, 0, 1, 0, 0, 0, 1, 1],
    [1, 0, 1, 0, 1, 0, 1, 0, 1, 1, 1, 1],
    [1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 1],
    [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1],
    [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
];

pub fn cell(row: usize, col: usize) -> u8 {
    MAP.get(row).and_then(|r| r.get(col)).copied().unwrap_or(1)
}

pub fn cell_at(x: f32, y: f32) -> u8 {
    if x < 0.0 || y < 0.0 {
        return 1;
    }
    MAP.get((y / SIZE) as usize)
        .and_then(|r| r.get((x / SIZE) as usize))
        .copied()
        .unwrap_or(1)
}

pub fn is_wall(x: f32, y: f32) -> bool {
    cell_at(x, y) == 1
}

pub fn is_goal(x: f32, y: f32) -> bool {
    cell_at(x, y) == 2
}