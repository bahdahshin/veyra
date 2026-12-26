#![no_std]
// SysV AMD64, 16-byte stack alignment before call, no red zone.
// Import veyra_trap(u32,u32) -> ! must never return or unwind.
use program::*;
type Byte = extern "C" fn(u8) -> u8;
const _: Byte = vy_fn_increment;
const _: extern "C" fn(Byte, u8) -> u8 = vy_fn_apply;
const _: extern "C" fn(u32) -> u8 = vy_fn_read_byte;
const _: extern "C" fn(u32, u32) -> u32 = vy_fn_divide;
const _: extern "C" fn() -> u32 = vy_fn_kernel_value;
