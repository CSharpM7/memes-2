pub mod gui;
mod rosetta;

pub static mut MOUSE_CLICK: bool = false;
pub static mut CURSOR_X: f32 = 0.0;
pub static mut CURSOR_Y: f32 = 0.0;
pub const FIGHTER_ROSETTA_INSTANCE_WORK_ID_FLAG_MOUSE_CONTROLS: i32 = 0x200000E5;
pub const FIGHTER_ROSETTA_INSTANCE_WORK_ID_FLAG_MOUSE_CLICK: i32 = 0x200000E6;
pub const FIGHTER_ROSETTA_INSTANCE_WORK_ID_FLOAT_CURSOR_X: i32 = 0x4D;
pub const FIGHTER_ROSETTA_INSTANCE_WORK_ID_FLOAT_CURSOR_Y: i32 = 0x4E;
pub const FIGHTER_ROSETTA_INSTANCE_WORK_ID_INT_CURSOR_EFF: i32 = 0x100000BF;
pub const FIGHTER_ROSETTA_INSTANCE_WORK_ID_INT_STARBIT_COOLDOWN: i32 = 0x100000C0;

pub fn install() {
    rosetta::install();
}

pub fn install_hook() {
    gui::install_hook();
}
pub fn mods_mounted() {
    gui::mods_mounted();
}