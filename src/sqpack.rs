// SPDX-FileCopyrightText: 2026 Joshua Goins <josh@redstrate.com>
// SPDX-License-Identifier: GPL-3.0-or-later

use crate::resource::physis_SqPackResource;
use crate::{ffi_from_c_string, physis_Buffer};
use physis::Platform;
use physis::sqpack::{FileType, SqPackData};
use std::io::Cursor;
use std::os::raw::c_char;
use std::{mem, slice};

#[unsafe(no_mangle)]
pub extern "C" fn physis_sqpack_read_block(
    platform: Platform,
    buffer: physis_Buffer,
) -> physis_Buffer {
    let data = unsafe { slice::from_raw_parts(buffer.data, buffer.size as usize) };

    let mut cursor = Cursor::new(data);

    if let Ok(mut buffer) = SqPackData::read_from_reader(platform, &mut cursor, 0) {
        let leak_buffer = physis_Buffer {
            size: buffer.len() as u32,
            data: buffer.as_mut_ptr(),
        };

        mem::forget(buffer);

        leak_buffer
    } else {
        physis_Buffer::default()
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn physis_sqpack_peek(
    resource: &physis_SqPackResource,
    index_path: *const c_char,
    data_file_id: u32,
    offset: u64,
) -> FileType {
    unsafe {
        let Some(r_index_path) = ffi_from_c_string(index_path) else {
            return FileType::Empty;
        };

        if let Ok(file_type) = (*resource.p_ptr).peek(&r_index_path, data_file_id, offset) {
            file_type
        } else {
            FileType::Empty
        }
    }
}
