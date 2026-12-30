mod map;
mod player;
mod window;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut win = window::Window::open()?;
    let mut player = player::Player::new();
    let mut fb = vec![0u8; window::FB_W * window::FB_H * 3];
    while let Some((held, pressed)) = win.keys() {
        player.update(held, &pressed);
        win.clear();
        player.draw(&mut fb);
        win.present(&fb);
    }
    Ok(())
}
