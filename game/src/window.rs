use sdl3::{event::Event, keyboard::Keycode};
use std::collections::HashSet;

pub const FB_W: usize = 512;
pub const FB_H: usize = 256;

const GL_TEXTURE_2D: u32 = 0x0DE1;
const GL_TEXTURE_MAG_FILTER: u32 = 0x2800;
const GL_TEXTURE_MIN_FILTER: u32 = 0x2801;
const GL_NEAREST: i32 = 0x2600;
const GL_RGB: u32 = 0x1907;
const GL_UNSIGNED_BYTE: u32 = 0x1401;
const GL_QUADS: u32 = 7;

#[cfg_attr(target_os = "windows", link(name = "opengl32"))]
#[cfg_attr(target_os = "linux", link(name = "GL"))]
#[cfg_attr(target_os = "macos", link(name = "OpenGL", kind = "framework"))]
unsafe extern "system" {
    fn glBegin(mode: u32);
    fn glEnd();
    fn glVertex2f(x: f32, y: f32);
    fn glTexCoord2f(s: f32, t: f32);
    fn glColor3f(r: f32, g: f32, b: f32);
    fn glClear(mask: u32);
    fn glClearColor(r: f32, g: f32, b: f32, a: f32);
    fn glViewport(x: i32, y: i32, w: i32, h: i32);
    fn glOrtho(l: f64, r: f64, b: f64, t: f64, n: f64, f: f64);
    fn glEnable(cap: u32);
    fn glGenTextures(n: i32, textures: *mut u32);
    fn glBindTexture(target: u32, texture: u32);
    fn glTexParameteri(target: u32, pname: u32, param: i32);
    fn glTexImage2D(
        target: u32,
        level: i32,
        internalformat: i32,
        width: i32,
        height: i32,
        border: i32,
        format: u32,
        type_: u32,
        pixels: *const u8,
    );
    fn glTexSubImage2D(
        target: u32,
        level: i32,
        xoffset: i32,
        yoffset: i32,
        width: i32,
        height: i32,
        format: u32,
        type_: u32,
        pixels: *const u8,
    );
}

pub struct Window {
    window: sdl3::video::Window,
    _context: sdl3::video::GLContext,
    events: sdl3::EventPump,
    texture: u32,
    held: HashSet<Keycode>,
}

impl Window {
    pub fn open() -> Result<Self, Box<dyn std::error::Error>> {
        let sdl = sdl3::init()?;
        let video = sdl.video()?;
        video.gl_attr().set_context_profile(sdl3::video::GLProfile::Compatibility);
        let window = video.window("Maze Runner", 1024, 510).opengl().fullscreen().build()?;
        let _context = window.gl_create_context()?;
        video.gl_set_swap_interval(sdl3::video::SwapInterval::VSync)?;
        let mut texture = 0;
        unsafe {
            glClearColor(0.0, 0.0, 0.0, 1.0);
            glOrtho(0.0, 1024.0, 510.0, 0.0, -1.0, 1.0);
            glEnable(GL_TEXTURE_2D);
            glGenTextures(1, &mut texture);
            glBindTexture(GL_TEXTURE_2D, texture);
            glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, GL_NEAREST);
            glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_NEAREST);
            let empty = vec![0u8; FB_W * FB_H * 3];
            glTexImage2D(
                GL_TEXTURE_2D,
                0,
                GL_RGB as i32,
                FB_W as i32,
                FB_H as i32,
                0,
                GL_RGB,
                GL_UNSIGNED_BYTE,
                empty.as_ptr(),
            );
        }
        Ok(Self { window, _context, events: sdl.event_pump()?, texture, held: HashSet::new() })
    }

    pub fn keys(&mut self) -> Option<(&HashSet<Keycode>, Vec<Keycode>)> {
        let mut pressed = Vec::new();
        for event in self.events.poll_iter() {
            match event {
                Event::Quit { .. } | Event::KeyDown { keycode: Some(Keycode::Escape), .. } => return None,
                Event::KeyDown { keycode: Some(key), repeat: false, .. } => {
                    self.held.insert(key);
                    pressed.push(key);
                }
                Event::KeyUp { keycode: Some(key), .. } => {
                    self.held.remove(&key);
                }
                _ => {}
            }
        }
        Some((&self.held, pressed))
    }

    pub fn clear(&self) {
        let (w, h) = self.window.size_in_pixels();
        unsafe {
            glViewport(0, 0, w as i32, h as i32);
            glClear(0x4000);
        }
    }

    pub fn present(&self, fb: &[u8]) {
        unsafe {
            glBindTexture(GL_TEXTURE_2D, self.texture);
            glTexSubImage2D(
                GL_TEXTURE_2D,
                0,
                0,
                0,
                FB_W as i32,
                FB_H as i32,
                GL_RGB,
                GL_UNSIGNED_BYTE,
                fb.as_ptr(),
            );
            glColor3f(1.0, 1.0, 1.0);
            glBegin(GL_QUADS);
            glTexCoord2f(0.0, 0.0);
            glVertex2f(0.0, 0.0);
            glTexCoord2f(0.0, 1.0);
            glVertex2f(0.0, 510.0);
            glTexCoord2f(1.0, 1.0);
            glVertex2f(1024.0, 510.0);
            glTexCoord2f(1.0, 0.0);
            glVertex2f(1024.0, 0.0);
            glEnd();
        }
        self.window.gl_swap_window();
    }
}
