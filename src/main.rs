use minifb::{Key, Window, WindowOptions};

fn from_u8_rgb(r: u8, g: u8, b: u8) -> u32 {
    let (r, g, b) = (r as u32, g as u32, b as u32);
    (r << 16) | (g << 8) | b
}

fn main() {
    let window_width = 600;
    let window_height = 400;
    let buffer_width = 600;
    let buffer_height = 400;
    let red = from_u8_rgb(255, 0, 0);

    let mut x = 1;
    let mut y = 3;

    let mut buffer: Vec<u32> = vec![0; buffer_height * buffer_width];

    // let buffer: Vec<u32> = vec![red; buffer_height * buffer_width];

    let mut window = Window::new(
        "forge",
        window_width,
        window_height,
        WindowOptions::default(),
    )
    .unwrap();

    // Limit to max ~60 fps update rate
    window.set_target_fps(60);

    while window.is_open() && !window.is_key_down(Key::Escape) {
        for i in buffer.iter_mut() {
            *i = from_u8_rgb(20, 50, 250);
        }
        window
            .update_with_buffer(&buffer, window_width, window_height)
            .unwrap();
    }
}
