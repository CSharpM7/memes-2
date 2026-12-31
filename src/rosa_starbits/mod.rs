use smash::lib::lua_const::*;

pub mod gui;
mod rosetta;

pub static mut MOUSE_CLICK: bool = false;
pub static mut CURSOR_X: f32 = 0.0;
pub static mut CURSOR_Y: f32 = 0.0;
pub const FIGHTER_ROSETTA_INSTANCE_WORK_ID_FLAG_MOUSE_CONTROLS: i32 = 0x200000E5;
pub const FIGHTER_ROSETTA_INSTANCE_WORK_ID_FLAG_MOUSE_CLICK: i32 = 0x200000E6;
pub const FIGHTER_ROSETTA_INSTANCE_WORK_ID_FLAG_MOUSE_TRAIL_ENABLE: i32 = 0x200000E7;
pub const FIGHTER_ROSETTA_INSTANCE_WORK_ID_FLOAT_CURSOR_X: i32 = 0x4D;
pub const FIGHTER_ROSETTA_INSTANCE_WORK_ID_FLOAT_CURSOR_Y: i32 = 0x4E;
pub const FIGHTER_ROSETTA_INSTANCE_WORK_ID_FLOAT_CURSOR_SCREEN_X_PERCENT: i32 = 0x4F;
pub const FIGHTER_ROSETTA_INSTANCE_WORK_ID_FLOAT_SCREEN_CENTER_X: i32 = 0x50;
pub const FIGHTER_ROSETTA_INSTANCE_WORK_ID_FLOAT_SCREEN_CENTER_Y: i32 = 0x51;
pub const FIGHTER_ROSETTA_INSTANCE_WORK_ID_INT_CURSOR_EFF: i32 = 0x100000BF;
pub const FIGHTER_ROSETTA_INSTANCE_WORK_ID_INT_STARBIT_COOLDOWN: i32 = 0x100000C0;

pub static mut GENERATE_ARTICLE_CURSOR: i32 = 0x0;
pub static mut WEAPON_KIND_CURSOR: i32 = 0x0;
pub static mut GENERATE_ARTICLE_CURSOR_BIT: i32 = 0x0;
pub static mut WEAPON_KIND_CURSOR_BIT: i32 = 0x0;

pub fn install() {
    rosetta::install();
}

pub fn install_hook() {
    rosetta::install_hook();
    unsafe {
        let cursor = smashline::clone_weapon(
            "rosetta", "cursor", *WEAPON_KIND_PEACH_KINOPIO,true
        );
        GENERATE_ARTICLE_CURSOR = cursor.generate_id;
        WEAPON_KIND_CURSOR = cursor.weapon_id;

        let cursor_bit = smashline::clone_weapon(
            "rosetta", "cursorbit", *WEAPON_KIND_BAYONETTA_WICKEDWEAVELEG,false
        );
        GENERATE_ARTICLE_CURSOR_BIT = cursor_bit.generate_id;
        WEAPON_KIND_CURSOR_BIT = cursor_bit.weapon_id;
        smashline::update_weapon_count(*FIGHTER_KIND_ROSETTA, WEAPON_KIND_CURSOR_BIT, 10);
    }
    gui::install_hook();
}
pub fn mods_mounted() {
    gui::mods_mounted();
}