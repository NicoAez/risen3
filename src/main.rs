use std::{
    io::{self, Write},
    process::ExitCode,
    sync::mpsc,
    thread,
};

use crate::{
    config::EXE_NAME,
    process::{Module, Process},
    trainer::Trainer,
};

mod config;
mod handle;
mod key;
mod process;
mod trainer;
mod win32;

enum Signal {
    Continue,
    Exit,
}

fn main() -> ExitCode {
    if let Err(err) = run() {
        eprintln!("An error occurred! The program has been terminated.");
        eprintln!("{}", err);
        eprintln!("\nEnter to end...");
        eprintln!("Enter zum Beenden drücken...");
        let _ = io::stdout().flush();
        let _ = io::stdin().read_line(&mut String::new());

        return ExitCode::FAILURE;
    }

    ExitCode::SUCCESS
}

fn run() -> Result<(), String> {
    // Find process and base address
    let process = Process::new(EXE_NAME)?;
    let module = Module::new(process.id, EXE_NAME)?;

    // Print info
    println!("\nImportant: Run this program AFTER loading a save game");
    println!("Wichtig: Starte das Programm NACHDEM ein Spielstand geladen wurde\n");

    // Init trainer
    let trainer = Trainer::new(process, module)?;

    // Spawn key listener
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        key::spawn_key_listener(sender);
    });

    // Print info
    println!("\nPress F7 to view a list of the available commands");
    println!("Drücke F7, um eine Liste verfügbarer Befehle zu bekommen\n");

    // Listen to keys
    loop {
        while let Ok(event) = receiver.try_recv() {
            match trainer.handle_key(event)? {
                Signal::Continue => {}
                Signal::Exit => return Ok(()),
            }
        }
    }
}
