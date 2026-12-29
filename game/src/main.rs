mod map;
mod player;
mod window;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut win = window::Window::open()?;
    let mut player = player::Player { x: 150.0, y: 400.0, angle: 90.0 };
    while let Some(keys) = win.keys() {
        for key in keys {
            player.press(key);
        }
        win.clear();
        map::draw();
        player.draw();
        win.show();
    }
    Ok(())
}