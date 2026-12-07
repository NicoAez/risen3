use std::os::raw::c_void;

use windows_sys::Win32::{
    Foundation::CloseHandle,
    System::{
        Memory::{
            MEM_COMMIT, PAGE_EXECUTE, PAGE_EXECUTE_READ, PAGE_EXECUTE_READWRITE,
            PAGE_EXECUTE_WRITECOPY, PAGE_GUARD,
        },
        Threading::{
            PROCESS_QUERY_INFORMATION, PROCESS_VM_OPERATION, PROCESS_VM_READ, PROCESS_VM_WRITE,
        },
    },
};

use crate::{
    config::CHUNK_SIZE,
    process::Module,
    win32::{open_process, read_memory, virtual_query, write_memory},
};

const U_SIZE: usize = std::mem::size_of::<usize>();

pub struct Handle {
    handle: *mut c_void,
}

impl Handle {
    pub fn new(pid: u32) -> Result<Handle, String> {
        let access =
            PROCESS_QUERY_INFORMATION | PROCESS_VM_READ | PROCESS_VM_OPERATION | PROCESS_VM_WRITE;
        let handle = open_process(access, pid)?;

        Ok(Handle { handle })
    }

    pub fn read_i32(&self, address: usize) -> Result<i32, String> {
        let mut bytes = [0_u8; 4];
        read_memory(self.handle, address, &mut bytes)?;

        let i32 = i32::from_le_bytes(
            bytes[0..4]
                .try_into()
                .map_err(|err| format!("Error trying to parse bytes: {}", err))?,
        );

        Ok(i32)
    }

    pub fn read_pointer(&self, address: usize) -> Result<usize, String> {
        let mut bytes = [0_u8; U_SIZE];
        read_memory(self.handle, address, &mut bytes)?;

        Ok(usize::from_le_bytes(bytes[0..U_SIZE].try_into().map_err(
            |err| format!("Error trying to parse bytes: {}", err),
        )?))
    }

    pub fn read_bytes(&self, address: usize, buffer: &mut [u8]) -> Result<(), String> {
        read_memory(self.handle, address, buffer)?;

        Ok(())
    }

    pub fn write_i32(&self, address: usize, new_value: i32) -> Result<(), String> {
        let bytes = new_value.to_le_bytes();
        write_memory(self.handle, address, &bytes)
    }

    pub fn write_bytes(&self, address: usize, new_bytes: &[u8]) -> Result<(), String> {
        write_memory(self.handle, address, new_bytes)?;

        Ok(())
    }

    pub fn resolve_chain(&self, base_address: usize, chain: &[usize]) -> Result<usize, String> {
        let mut address = base_address;

        for offset in chain.iter() {
            address = self.read_pointer(address)? + offset;
        }

        Ok(address)
    }

    /// **Important:** Do not use only 0-bytes or 0-bytes heavy patterns since this function is
    /// going to find false positives and non existing results
    pub fn module_scan(
        &self,
        module: &Module,
        pattern: &[Option<u8>],
    ) -> Result<Vec<usize>, String> {
        let mut matches: Vec<usize> = vec![];
        let pattern_len = pattern.len().saturating_sub(1); // -1 prevents finding the same pattern twice
        let mut buffer = vec![0_u8; CHUNK_SIZE + pattern_len];
        let eviction_index = buffer.len() - pattern_len;

        let mut region_address = module.address;
        let module_end = module.end_address()?;
        loop {
            // Only search within module
            if region_address >= module_end {
                break;
            }

            // VirtualQueryEx gives information about whole regions in the memory
            // This allows us to skip a lot of regions, making the search faster
            let info = virtual_query(self.handle, region_address)?;

            // Update region_address - every step after has to use info.BaseAddress
            let next = (info.BaseAddress as usize)
                .checked_add(info.RegionSize)
                .ok_or("Memory region address overflow".to_string())?;
            if next <= region_address {
                // Case: Bounds of usize, RegionSize == 0 is checked in the virtual query itself
                break;
            }
            region_address = next;

            // Try to skip as much as possible
            if info.State != MEM_COMMIT {
                continue;
            }
            if info.Protect & PAGE_GUARD != 0 {
                continue;
            }
            if !matches!(
                info.Protect & 0xFF,
                PAGE_EXECUTE | PAGE_EXECUTE_READ | PAGE_EXECUTE_READWRITE | PAGE_EXECUTE_WRITECOPY
            ) {
                continue;
            }

            // Current version does not allow reading across regions
            buffer.fill(0_u8);

            // Read within the region
            let base = info.BaseAddress as usize;
            let mut offset = 0_usize;

            while offset < info.RegionSize {
                let size = (info.RegionSize - offset).min(CHUNK_SIZE);

                // Save last pattern.len() bytes
                let write_start = buffer.len() - size;
                let eviction_offset = write_start - pattern_len;
                buffer.copy_within(eviction_index.., eviction_offset);

                // Read
                read_memory(self.handle, base + offset, &mut buffer[write_start..])?;

                // Find pattern
                let match_index = find_pattern(&buffer[eviction_offset..], pattern);
                if let Some(index) = match_index {
                    matches.push(info.BaseAddress as usize + offset + index - pattern_len);
                }

                // Update offset
                offset += size;
            }
        }

        Ok(matches)
    }
}

impl Drop for Handle {
    fn drop(&mut self) {
        unsafe { CloseHandle(self.handle) };
    }
}

/// Returns the **first** occurence of the pattern
fn find_pattern(data: &[u8], pattern: &[Option<u8>]) -> Option<usize> {
    if pattern.is_empty() || data.len() < pattern.len() {
        return None;
    }

    for offset in 0..=data.len() - pattern.len() {
        let matches = pattern
            .iter()
            .enumerate()
            .all(|(i, expected)| expected.is_none_or(|byte| data[offset + i] == byte));

        if matches {
            return Some(offset);
        }
    }

    None
}
