use std::os::raw::c_void;

use windows_sys::Win32::{
    Foundation::{GetLastError, INVALID_HANDLE_VALUE},
    System::{
        Diagnostics::{
            Debug::{ReadProcessMemory, WriteProcessMemory},
            ToolHelp::{
                CreateToolhelp32Snapshot, TH32CS_SNAPMODULE, TH32CS_SNAPMODULE32,
                TH32CS_SNAPPROCESS,
            },
        },
        Memory::{MEMORY_BASIC_INFORMATION, VirtualQueryEx},
        Threading::OpenProcess,
    },
};

pub fn create_process_snapshot() -> Result<*mut c_void, String> {
    // create snapshot
    let snapshot = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) };

    // check error
    if snapshot == INVALID_HANDLE_VALUE {
        let error = unsafe { GetLastError() };

        return Err(format!("List of processes could not be openend: {}", error));
    }

    Ok(snapshot)
}

pub fn create_module_snapshot(pid: u32) -> Result<*mut c_void, String> {
    // create module snapshot
    let snapshot =
        unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPMODULE | TH32CS_SNAPMODULE32, pid) };

    // check error
    if snapshot == INVALID_HANDLE_VALUE {
        let error = unsafe { GetLastError() };

        return Err(format!("Module info could not be gathered: {}", error));
    }

    Ok(snapshot)
}

pub fn open_process(access: u32, pid: u32) -> Result<*mut c_void, String> {
    // open handle
    let handle = unsafe { OpenProcess(access, 0, pid) };

    // check error
    if handle.is_null() {
        let error = unsafe { GetLastError() };

        return Err(format!("OpenProcess failed: {}", error));
    }

    Ok(handle)
}

pub fn read_memory(handle: *mut c_void, address: usize, bytes: &mut [u8]) -> Result<(), String> {
    let mut bytes_read = 0_usize;
    let success = unsafe {
        ReadProcessMemory(
            handle,
            address as *const c_void,
            bytes.as_mut_ptr() as *mut c_void,
            bytes.len(),
            &mut bytes_read,
        )
    };

    if success == 0 || bytes_read != bytes.len() {
        let error = unsafe { GetLastError() };

        return Err(format!("Reading memory [{}] failed: {}", address, error));
    }

    Ok(())
}

pub fn write_memory(handle: *mut c_void, address: usize, bytes: &[u8]) -> Result<(), String> {
    let mut bytes_written = 0_usize;
    let success = unsafe {
        WriteProcessMemory(
            handle,
            address as *mut c_void,
            bytes.as_ptr() as *const c_void,
            bytes.len(),
            &mut bytes_written,
        )
    };

    if success == 0 || bytes_written != bytes.len() {
        let error = unsafe { GetLastError() };

        return Err(format!("Writing memory [{}] failed: {}", address, error));
    }

    Ok(())
}

pub fn virtual_query(
    handle: *mut c_void,
    start: usize,
) -> Result<MEMORY_BASIC_INFORMATION, String> {
    // New MEMORY_BASIC_INFORMATION object on every call is more robust
    // e.g. no old values if a values is not overwritten
    let mut info = MEMORY_BASIC_INFORMATION {
        BaseAddress: std::ptr::null_mut(),
        AllocationBase: std::ptr::null_mut(),
        AllocationProtect: 0,
        PartitionId: 0,
        RegionSize: 0,
        State: 0,
        Protect: 0,
        Type: 0,
    };

    let success = unsafe {
        VirtualQueryEx(
            handle,
            start as *const c_void,
            &mut info,
            std::mem::size_of::<MEMORY_BASIC_INFORMATION>(),
        )
    };

    if success == 0 || info.RegionSize == 0 {
        let error = unsafe { GetLastError() };

        return Err(format!("VirtualQueryEx failed: {}", error));
    }

    Ok(info)
}
