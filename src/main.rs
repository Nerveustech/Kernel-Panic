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

#![no_std]
#![no_main]

use limine::{BaseRevision, RequestsEndMarker, RequestsStartMarker};
use x86_64::instructions::hlt;

use crate::{drivers::{framebuffer, serial}, graphics::color::Color};
mod drivers;
mod graphics;
mod panic;


#[used]
#[unsafe(link_section = ".requests_start_marker")]
static _START_MARKER: RequestsStartMarker = RequestsStartMarker::new();


#[used]
#[unsafe(link_section = ".requests")]
static BASE_REVISION: BaseRevision = BaseRevision::new();


#[used]
#[unsafe(link_section = ".requests_end_marker")]
static _END_MARKER: RequestsEndMarker = RequestsEndMarker::new();


#[unsafe(no_mangle)]
#[allow(unreachable_code)]
pub extern "C" fn kmain() -> ! {
    assert!(BASE_REVISION.is_supported());

    serial::init();

    framebuffer::init();

    framebuffer::draw_square(0, 0, 20, Color::RED);
    framebuffer::draw_square(20, 0, 20, Color::GREEN);
    framebuffer::draw_square(40, 0, 20, Color::BLUE);


    loop {
        hlt();
    }

    panic!("kernel reached the end");
}
