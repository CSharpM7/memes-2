#![feature(
    proc_macro_hygiene
)]
#![allow(
    non_snake_case,
    unused,
    static_mut_refs,
    warnings,
)]
#![deny(
    deprecated
)]

use smash::{
    lib::{
        L2CValue,
        LuaConst,
        lua_const::*
    },
    hash40,
    lua2cpp::*,
    phx::*
};
use smashline::*;

//mod air_smash;
//mod bananza;
//mod marth_fireball;
//mod arm_reflect;
//mod rob_spin;
//mod ike_air;
//mod nana_rocket;
//mod ledge_special;
//mod snake_landmine;
//mod temp;
//mod koopa_shield;
//mod metroid_crawl;
//mod hero_skill;
//mod burst;
//mod pikmin_charge;
//mod swordie_wave;
//mod throw_scale;
//mod krool_tilt;
//mod koopajr_mech;
//mod fighter_fly;
//mod buddy_fly;
//mod accessories;
//mod ness_grapple;
//mod blockclone;
mod rosa_starbits;

mod imports;
use crate::imports::imports_agent::*;

#[no_mangle]
pub fn smashline_install() {
    install();
}
#[no_mangle]
pub fn smashline_uninstall() {
    uninstall();
}

pub fn install_hook() {
    println!("[smashline_memes2] Hooking memes");
    crate::rosa_starbits::install_hook();
}
pub fn install() {
    println!("[smashline_memes2] Loading memes");
    //crate::snake_landmine::install();
    crate::rosa_starbits::install();
}
pub fn uninstall() {
    println!("Uninstalling...");
}

extern "C" fn mods_mounted(_ev: arcropolis_api::Event) {
    println!("[smashline_memes2::main] Mods Mounted...");
    
    //crate::rosa_starbits::mods_mounted();
    for _ in 0..2 {
        println!("");
    }
}

#[link(name = "imgui_smash")]
extern "C" {}
pub unsafe extern "C" fn setup_imgui_context(imgui_ctx: *mut u64){
    use imgui_api::bindings::*;
    igSetCurrentContext(imgui_ctx as _);
}

#[skyline::main(name = "smashline2_memes")]
pub fn main() {
    #[cfg(feature = "dev")]
    return;

    #[cfg(feature = "devhook")]
    println!("[smashline_memes2] Devhook Loading memes");

    install_hook();
	
    #[cfg(feature = "devhook")]
	return;

    install();

    
    unsafe {        
        imgui_api::imgui_setup_context(setup_imgui_context);
        
        extern "C" {
            fn arcrop_register_event_callback(
                ty: arcropolis_api::Event,
                callback: arcropolis_api::EventCallbackFn,
            );
        }
        arcrop_register_event_callback(arcropolis_api::Event::ModFilesystemMounted, mods_mounted);
    }
}
