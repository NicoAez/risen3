use windows_sys::Win32::{
    Foundation::CloseHandle,
    System::Diagnostics::ToolHelp::{
        MODULEENTRY32W, Module32FirstW, Module32NextW, PROCESSENTRY32W, Process32FirstW,
        Process32NextW,
    },
};

use crate::win32::{create_module_snapshot, create_process_snapshot};

pub struct Process {
    pub id: u32,
    pub name: String,
}

pub struct Module {
    pub name: String,
    pub address: usize,
    pub size: u32,
}

impl Process {
    pub fn new(name: &str) -> Result<Process, String> {
        let snapshot = create_process_snapshot()?;

        // expects entry to write to
        let mut entry: PROCESSENTRY32W = unsafe { std::mem::zeroed() };

        // dwSize is the size of the structure, has to be set beforehand
        entry.dwSize = size_of::<PROCESSENTRY32W>() as u32;

        // try to find the process
        let mut result = None;
        let mut is_ok = unsafe { Process32FirstW(snapshot, &mut entry) } != 0;
        while is_ok {
            let p_name = String::from_utf16_lossy(&entry.szExeFile);

            if name.eq(p_name.trim_end_matches('\0')) {
                println!("Process found: '{}' ({})", p_name, entry.th32ProcessID);
                result = Some(Process {
                    id: entry.th32ProcessID,
                    name: p_name,
                });
                break;
            }

            is_ok = unsafe { Process32NextW(snapshot, &mut entry) } != 0
        }

        // Close handle
        unsafe { CloseHandle(snapshot) };

        result.ok_or_else(|| format!("Process '{}' is not running", name))
    }
}

impl Module {
    pub fn new(pid: u32, name: &str) -> Result<Module, String> {
        let snapshot = create_module_snapshot(pid)?;
        let mut entry: MODULEENTRY32W = unsafe { std::mem::zeroed() };
        entry.dwSize = size_of::<MODULEENTRY32W>() as u32;

        // try to find module
        let mut result = None;
        let mut is_ok = unsafe { Module32FirstW(snapshot, &mut entry) } != 0;
        while is_ok {
            let m_name = String::from_utf16_lossy(&entry.szModule);

            if name.eq(m_name.trim_end_matches('\0')) {
                println!(
                    "Module found: '{}' at {:#X}",
                    m_name, entry.modBaseAddr as usize
                );
                result = Some(Module {
                    name: m_name,
                    address: entry.modBaseAddr as usize,
                    size: entry.modBaseSize,
                });
                break;
            }

            is_ok = unsafe { Module32NextW(snapshot, &mut entry) } != 0;
        }

        // Close handle
        unsafe { CloseHandle(snapshot) };

        result.ok_or_else(|| format!("Module '{}' not found", name))
    }

    pub fn end_address(&self) -> Result<usize, String> {
        self.address
            .checked_add(self.size as usize)
            .ok_or("Module address overflow".to_string())
    }
}
