/*
kernel_panic
Copyright (C) 2026  Nerveustech

This program is free software: you can redistribute it and/or modify
it under the terms of the GNU Affero General Public License as published
by the Free Software Foundation, either version 3 of the License, or
(at your option) any later version.

This program is distributed in the hope that it will be useful,
but WITHOUT ANY WARRANTY; without even the implied warranty of
MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
GNU Affero General Public License for more details.

You should have received a copy of the GNU Affero General Public License
along with this program.  If not, see <https://www.gnu.org/licenses/>.
*/

// FIXME: Implement a DisplayManager to store all Limine framebuffers (instead of just `.next() or .first()`)
// to handle multi-monitor setups on real hardware and mirror panic logs across active screens.

use core::ptr::NonNull;
use limine::request::FramebufferRequest;
use spin::Mutex;
use x86_64::instructions::interrupts;

use crate::{graphics::color::Color, serial_println};

#[used]
#[unsafe(link_section = ".requests")]
pub static FRAMEBUFFER: FramebufferRequest = FramebufferRequest::new();


static WRITER: Mutex<Option<FramebufferWriter>> = Mutex::new(None);

pub struct FramebufferWriter {
    addr: NonNull<u8>,
    width: usize,
    height: usize,
    pitch: usize,
}

// SAFETY: Exclusive access is guarded by `WRITER` Mutex, and VRAM is valid across CPUs.
unsafe impl Send for FramebufferWriter {}

impl FramebufferWriter {
    pub fn put_pixel(&mut self, x: usize, y: usize, color: Color) {
        if x >= self.width || y >= self.height {
            return;
        }

        let offset = y * self.pitch + x * core::mem::size_of::<u32>();
        unsafe {
            self.addr
                .as_ptr()
                .add(offset)
                .cast::<u32>()
                .write_volatile(color.0);
        }
    }
}


pub fn with_writer<F, R>(f: F) -> Option<R>
where
    F: FnOnce(&mut FramebufferWriter) -> R,
{
    interrupts::without_interrupts(|| WRITER.lock().as_mut().map(f))
}


pub fn draw_pixel(x: usize, y: usize, color: Color) {
    with_writer(|writer| writer.put_pixel(x, y, color));
}


pub fn draw_square(x: usize, y: usize, size: usize, color: Color) {
    with_writer(|writer| {
        for dy in 0..size {
            for dx in 0..size {
                writer.put_pixel(x + dx, y + dy, color);
            }
        }
    });
}


pub fn init() {
    let Some(fb_response) = FRAMEBUFFER.response() else {
        return;
    };

    let Some(fb) = fb_response.framebuffers().first() else {
        return;
    };

    // Guard against non-32bpp framebuffers since put_pixel writes a u32 (4 bytes)
    if fb.bpp != 32 {
        return;
    }

    let Some(addr) = NonNull::new(fb.address().cast::<u8>()) else {
        return;
    };

    let (Ok(width), Ok(height), Ok(pitch)) = (
        usize::try_from(fb.width),
        usize::try_from(fb.height),
        usize::try_from(fb.pitch),
    ) else {
        return;
    };

    // Ensure that the pitch is at least as wide as a single row of pixels
    if pitch < width.saturating_mul(core::mem::size_of::<u32>()) {
        return;
    }

    interrupts::without_interrupts(|| {
        *WRITER.lock() = Some(FramebufferWriter {
            addr,
            width,
            height,
            pitch,
        });
    });

    let fb_width: u64 = fb.width;
    let fb_height: u64 = fb.height;
    let fb_addr = fb.address();
    let fb_bpp: u16 = fb.bpp;
    let fb_pitch: u64 = fb.pitch;

    let format: &str = match (
        fb_bpp,
        fb.red_mask_shift,
        fb.green_mask_shift,
        fb.blue_mask_shift,
    ) {
        (32, 16, 8, 0) => "BGRA8888", // Blue at byte 0, Green at 1, Red at 2, X/Alpha at 3 (little-endian)
        (32, 0, 8, 16) => "RGBA8888", // Red at byte 0, Green at 1, Blue at 2, X/Alpha at 3 (little-endian)
        (24, 16, 8, 0) => "BGR888",
        (24, 0, 8, 16) => "RGB888",
        _ => "UNKNOWN",
    };
    
    serial_println!("[INFO ] [fb] GOP Framebuffer initialized: {fb_width}x{fb_height} @ {:p} (bpp={fb_bpp}, pitch={fb_pitch}, format={format})", fb_addr);
}
