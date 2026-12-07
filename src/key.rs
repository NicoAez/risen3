use std::{sync::mpsc, thread, time::Duration};

use windows_sys::Win32::UI::Input::KeyboardAndMouse::{self};

#[derive(Clone)]
pub enum KeyPress {
    F1, // Set current health to 100
    F2, // Add 10_000 gold
    F3, // Add 10_000 glory
    F4,
    // F5 - Quick Save
    F6,
    F7,
    F8, // Unsterblich
    // F9 - Quick Load
    F10, // Terminate trainer
}

struct Key {
    vkey: u16,
    pressed: bool,
    event: KeyPress,
}

impl Key {
    pub fn new(vkey: u16, event: KeyPress) -> Key {
        Key {
            vkey,
            pressed: false,
            event,
        }
    }

    pub fn execute(&mut self, sender: &mpsc::Sender<KeyPress>) {
        // first bit shows, whether the button is pressed
        let is_pressed =
            unsafe { KeyboardAndMouse::GetAsyncKeyState(self.vkey as i32) } & i16::MIN != 0;

        // Only fire if button was not pressed before
        if is_pressed && !self.pressed {
            let result = sender.send(self.event.clone());

            if let Err(err) = result {
                eprintln!("Key Error: {}", err)
            }
        }

        // new state
        self.pressed = is_pressed;
    }
}

pub fn spawn_key_listener(sender: mpsc::Sender<KeyPress>) {
    let mut keys: [Key; 8] = [
        Key::new(KeyboardAndMouse::VK_F1, KeyPress::F1),
        Key::new(KeyboardAndMouse::VK_F2, KeyPress::F2),
        Key::new(KeyboardAndMouse::VK_F3, KeyPress::F3),
        Key::new(KeyboardAndMouse::VK_F4, KeyPress::F4),
        Key::new(KeyboardAndMouse::VK_F6, KeyPress::F6),
        Key::new(KeyboardAndMouse::VK_F7, KeyPress::F7),
        Key::new(KeyboardAndMouse::VK_F8, KeyPress::F8),
        Key::new(KeyboardAndMouse::VK_F10, KeyPress::F10),
    ];

    loop {
        keys.iter_mut().for_each(|it| it.execute(&sender));

        thread::sleep(Duration::from_millis(20));
    }
}
