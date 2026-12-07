// SPDX-FileCopyrightText: 2024 Joshua Goins <josh@redstrate.com>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::mem;
use std::os::raw::c_char;
use std::ptr::null_mut;

use physis::Platform;
use physis::ReadableFile;
use physis::sqpack::{FileEntryData, Hash, SqPackIndex};

use crate::{ffi_from_c_string, ffi_to_vec};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct physis_IndexEntries {
    p_ptr: *mut SqPackIndex,

    num_hashes: u32,
    hashes: *mut Hash,
    data: *mut FileEntryData,
}

impl Default for physis_IndexEntries {
    fn default() -> Self {
        Self {
            p_ptr: null_mut(),
            num_hashes: 0,
            hashes: null_mut(),
            data: null_mut(),
        }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn physis_index_parse(
    platform: Platform,
    path: *const c_char,
) -> physis_IndexEntries {
    let Some(r_path) = ffi_from_c_string(path) else {
        return physis_IndexEntries::default();
    };

    if let Ok(idx_file) = SqPackIndex::from_existing(platform, &std::fs::read(&r_path).unwrap()) {
        let mut c_hashes = Vec::new();
        for entry in &idx_file.entries {
            c_hashes.push(entry.hash);
        }

        let mut c_data = Vec::new();
        for entry in &idx_file.entries {
            c_data.push(entry.data.clone());
        }

        let boxed = Box::new(idx_file);

        let mat = physis_IndexEntries {
            p_ptr: Box::into_raw(boxed),
            num_hashes: c_hashes.len() as u32,
            hashes: c_hashes.as_mut_ptr(),
            data: c_data.as_mut_ptr(),
        };

        mem::forget(c_hashes);
        mem::forget(c_data);

        mat
    } else {
        physis_IndexEntries::default()
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn physis_generate_partial_hash(name: *const c_char) -> u32 {
    let Some(r_name) = ffi_from_c_string(name) else {
        return 0;
    };

    SqPackIndex::calculate_partial_hash(&r_name)
}

#[unsafe(no_mangle)]
pub extern "C" fn physis_index_hash_from_offset(entries: physis_IndexEntries, offset: u64) -> Hash {
    unsafe {
        if let Some(hash) = (*entries.p_ptr).find_entry_from_offset(offset) {
            hash
        } else {
            Hash::FullPath(0)
        }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn physis_index_free(index: *mut physis_IndexEntries) {
    unsafe {
        let data = ffi_to_vec((*index).hashes, (*index).num_hashes);
        drop(data);

        let data = ffi_to_vec((*index).data, (*index).num_hashes);
        drop(data);

        drop(Box::from_raw((*index).p_ptr));
    }
}
