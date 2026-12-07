use crate::{
    Signal,
    config::{
        BASE_OFFSET, GLORY_CHAIN, GOLD_CHAIN, HEALTH_CHAIN, HEALTH_FUNCTION_OFFSET,
        HEALTH_FUNCTION_ORIGINAL, HEALTH_SIGNATURE,
    },
    handle::Handle,
    key::KeyPress,
    process::{Module, Process},
};

struct Addresses {
    health: usize,
    gold: usize,
    glory: usize,
    health_function: Option<usize>,
}

pub struct Trainer {
    handle: Handle,
    addresses: Addresses,
}

impl Trainer {
    pub fn new(process: Process, module: Module) -> Result<Trainer, String> {
        let handle = Handle::new(process.id)?;
        let addresses = Addresses::new(&handle, module.address + BASE_OFFSET, &module)?;

        // User Safety Checks
        let health = handle.read_i32(addresses.health)?;
        let gold = handle.read_i32(addresses.gold)?;
        let glory = handle.read_i32(addresses.glory)?;
        println!(
            "\nCompare the following values with the values in game. If a value does not match close this program to prevent damage to your save file!"
        );
        println!(
            "\nVergleiche folgende Werte mit den Werten im Spiel. Sollte ein Wert nicht passen, schließe dieses Programm, um Schaden am Speicherstand zu vermeiden!"
        );
        println!("\nHealth/Leben: {}", health);
        println!("Gold: {}", gold);
        println!("Glory/Ruhm: {}", glory);

        Ok(Trainer { handle, addresses })
    }

    pub fn handle_key(&self, press: KeyPress) -> Result<Signal, String> {
        match press {
            KeyPress::F1 => {
                self.handle.write_i32(self.addresses.health, 100)?;
                Ok(Signal::Continue)
            }
            KeyPress::F2 => {
                self.add_i32(self.addresses.gold, 10_000)?;
                Ok(Signal::Continue)
            }
            KeyPress::F3 => {
                self.add_i32(self.addresses.glory, 10_000)?;
                Ok(Signal::Continue)
            }
            KeyPress::F4 => Ok(Signal::Continue),
            KeyPress::F6 => Ok(Signal::Continue),
            KeyPress::F7 => {
                self.print_help();
                Ok(Signal::Continue)
            }
            KeyPress::F8 => {
                self.toggle_immortality()?;
                Ok(Signal::Continue)
            }
            KeyPress::F10 => Ok(Signal::Exit),
        }
    }

    fn add_i32(&self, address: usize, amount: i32) -> Result<(), String> {
        let previous = self.handle.read_i32(address)?;
        self.handle
            .write_i32(address, previous.saturating_add(amount))?;

        Ok(())
    }

    fn toggle_immortality(&self) -> Result<(), String> {
        // Immortality needs to be available
        let Some(address) = self.addresses.health_function else {
            eprintln!("Immortality unavailable");
            eprintln!("Unsterblichkeit nicht verfügbar");
            return Ok(());
        };

        // Get previous state
        let mut buffer = [0_u8; 1];
        self.handle.read_bytes(address, &mut buffer)?;
        let was_active = buffer[0] == 0x90;

        if was_active {
            self.handle
                .write_bytes(address, &HEALTH_FUNCTION_ORIGINAL)?;
        } else {
            self.handle.write_bytes(address, &[0x90, 0x90, 0x90])?;
        }

        Ok(())
    }

    fn print_help(&self) {
        println!("");
        println!("F1  | Set health to 100 / Setze das Leben auf 100");
        println!("F2  | +10.000 Gold");
        println!("F3  | +10.000 Glory/Ruhm");
        println!("F7  | Prints help message / Gibt diese Hilfenachricht aus");
        println!("F8  | Immortality / Unsterblichkeit");
        println!("F10 | Terminate this program / Dieses Programm schließen");
    }
}

impl Addresses {
    fn new(handle: &Handle, base_address: usize, module: &Module) -> Result<Addresses, String> {
        Ok(Addresses {
            health: handle.resolve_chain(base_address, &HEALTH_CHAIN)?,
            gold: handle.resolve_chain(base_address, &GOLD_CHAIN)?,
            glory: handle.resolve_chain(base_address, &GLORY_CHAIN)?,
            health_function: resolve_health_function_scan(handle, module)?,
        })
    }
}

fn resolve_health_function_scan(handle: &Handle, module: &Module) -> Result<Option<usize>, String> {
    let scan = handle.module_scan(module, &HEALTH_SIGNATURE)?;

    // more than 1 result = signature inconclusive
    if scan.len() > 1 {
        eprintln!("HRF-Scan inconclusive. Immortality is unvailable.");
        eprintln!("HRF-Scan nicht eindeutig. Unsterblichkeit nicht verfügbar");
        return Ok(None);
    }

    if let Some(adr) = scan.first() {
        let address = adr
            .checked_add(HEALTH_FUNCTION_OFFSET)
            .ok_or("HRF-Scan address overflow".to_string())?;

        let mut buffer = [0_u8; 3];
        handle.read_bytes(address, &mut buffer)?;

        if HEALTH_FUNCTION_ORIGINAL != buffer {
            eprintln!("HRF-Scan unexpected bytes. Immortality unavailable");
            eprintln!(
                "HRF-Scan ist auf unerwartete Bytes getroffen. Unsterblichkeit nicht verfügbar"
            );
            return Ok(None);
        }

        return Ok(Some(address));
    }

    eprintln!("HRF-Scan: signature not found. Immortality unavailable");
    eprintln!("HRF-Scan: Signatur nicht gefunden. Unsterblichkeit nicht verfügbar");
    Ok(None)
}
