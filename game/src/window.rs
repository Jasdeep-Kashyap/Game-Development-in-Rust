use sdl3::{event::Event, keyboard::Keycode};

pub const POINTS: u32 = 0;
pub const LINES: u32 = 1;
pub const QUADS: u32 = 7;

#[cfg_attr(target_os = "windows", link(name = "opengl32"))]
#[cfg_attr(target_os = "linux", link(name = "GL"))]
#[cfg_attr(target_os = "macos", link(name = "OpenGL", kind = "framework"))]
unsafe extern "system" {
    fn glBegin(mode: u32);
    fn glEnd();
    fn glVertex2f(x: f32, y: f32);
    fn glColor3f(r: f32, g: f32, b: f32);
    fn glPointSize(size: f32);
    fn glLineWidth(width: f32);
    fn glClear(mask: u32);
    fn glClearColor(r: f32, g: f32, b: f32, a: f32);
    fn glViewport(x: i32, y: i32, w: i32, h: i32);
    fn glOrtho(l: f64, r: f64, b: f64, t: f64, n: f64, f: f64);
}

pub struct Window {
    window: sdl3::video::Window,
    _context: sdl3::video::GLContext,
    events: sdl3::EventPump,
}

impl Window {
    pub fn open() -> Result<Self, Box<dyn std::error::Error>> {
        let sdl = sdl3::init()?;
        let video = sdl.video()?;
        video.gl_attr().set_context_profile(sdl3::video::GLProfile::Compatibility);
        let window = video.window("Jasdeep", 1024, 510).opengl().build()?;
        let _context = window.gl_create_context()?;
        video.gl_set_swap_interval(sdl3::video::SwapInterval::VSync)?;
        unsafe {
            glClearColor(0.3, 0.3, 0.3, 1.0);
            glOrtho(0.0, 1024.0, 510.0, 0.0, -1.0, 1.0);
        }
        Ok(Self { window, _context, events: sdl.event_pump()? })
    }

    pub fn keys(&mut self) -> Option<Vec<Keycode>> {
        let mut keys = Vec::new();
        for event in self.events.poll_iter() {
            match event {
                Event::Quit { .. } | Event::KeyDown { keycode: Some(Keycode::Escape), .. } => return None,
                Event::KeyDown { keycode: Some(key), .. } => keys.push(key),
                _ => {}
            }
        }
        Some(keys)
    }

    pub fn clear(&self) {
        let (w, h) = self.window.size_in_pixels();
        unsafe {
            glViewport(0, 0, w as i32, h as i32);
            glClear(0x4000);
        }
    }

    pub fn show(&self) {
        self.window.gl_swap_window();
    }
}

pub fn draw(mode: u32, size: f32, [r, g, b]: [f32; 3], points: &[(f32, f32)]) {
    unsafe {
        glPointSize(size);
        glLineWidth(size);
        glColor3f(r, g, b);
        glBegin(mode);
        for &(x, y) in points {
            glVertex2f(x, y);
        }
        glEnd();
    }
}
