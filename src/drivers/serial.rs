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


use core::fmt::{self, Write};
use spin::mutex::SpinMutex;
use uart_16550::{Config, Uart16550Tty, backend::PioBackend};
use x86_64::instructions::interrupts;

#[allow(unused_imports)]
use crate::{serial_print, serial_println};


static SERIAL1: SpinMutex<Option<Uart16550Tty<PioBackend>>> = SpinMutex::new(None);


pub fn init() {
    const COM1: u16 = 0x3F8;

    interrupts::without_interrupts(|| {
        // SAFETY: 0x3F8 is the standard COM1 port and SERIAL1 enforces exclusive access.
        if let Ok(tty) = unsafe { Uart16550Tty::new_port(COM1, Config::default()) } {
            *SERIAL1.lock() = Some(tty);
        }
    });

    serial_print!("\x1b[2J\x1b[H");
    serial_println!("[INFO ] [serial] COM1 initialized at 0x3F8 (115200 baud)");
}

#[doc(hidden)]
pub fn _print(args: fmt::Arguments) {
    interrupts::without_interrupts(|| {
        if let Some(serial) = SERIAL1.lock().as_mut() {
            let _ = serial.write_fmt(args);
        }
    });
}

#[macro_export]
macro_rules! serial_print {
    ($($arg:tt)*) => {
        $crate::serial::_print(core::format_args!($($arg)*));
    };
}

#[macro_export]
macro_rules! serial_println {
    () => ($crate::serial_print!("\n"));
    ($($arg:tt)*) => {{
        $crate::serial_print!($($arg)*);
        $crate::serial_print!("\n");
    }};
}
