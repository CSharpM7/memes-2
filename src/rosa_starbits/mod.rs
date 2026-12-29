mod gui;
mod rosetta;

pub static mut MOUSE_CLICK: bool = false;
pub static mut CURSOR_X: f32 = 0.0;
pub static mut CURSOR_Y: f32 = 0.0;
pub const FIGHTER_ROSETTA_INSTANCE_WORK_ID_FLAG_MOUSE_CLICK: i32 = 0x200000ED;
pub const FIGHTER_ROSETTA_INSTANCE_WORK_ID_FLOAT_CURSOR_X: i32 = 0x4D;
pub const FIGHTER_ROSETTA_INSTANCE_WORK_ID_FLOAT_CURSOR_Y: i32 = 0x4E;

pub fn install() {
    rosetta::install();
}

pub fn install_hook() {
    gui::install_hook();
}