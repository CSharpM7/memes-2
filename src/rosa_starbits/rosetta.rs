use sharpsmashlinesuite::consts::VECTOR_ZERO;

use crate::imports::imports_status::*;
use crate::imports::imports_acmd::*;
use super::*;

pub const WEAPON_ROSETTA_POINTER_STATUS_KIND_CURSOR: i32 = 1;

unsafe extern "C" fn pointer_eff(fighter: &mut L2CFighterCommon, force_respawn: bool) {
    let target_x = WorkModule::get_float(fighter.module_accessor,FIGHTER_ROSETTA_INSTANCE_WORK_ID_FLOAT_CURSOR_X);
    let target_y = WorkModule::get_float(fighter.module_accessor,FIGHTER_ROSETTA_INSTANCE_WORK_ID_FLOAT_CURSOR_Y);
    let target_pos = Vector3f { x: target_x, y: target_y, z: 0.0 };

    let eff_id = WorkModule::get_int64(fighter.module_accessor, FIGHTER_ROSETTA_INSTANCE_WORK_ID_INT_CURSOR_EFF) as u32;
    let mut eff = Hash40::new("sys_aura_light");
    if force_respawn {
        EffectModule::kill(fighter.module_accessor, eff_id, false, false);
        EffectModule::kill_kind(fighter.module_accessor, eff, false, false);
        EffectModule::kill_all(fighter.module_accessor, 0, false, false);
    }
    if EffectModule::is_exist_effect(fighter.module_accessor, eff_id) {
        EffectModule::set_pos(fighter.module_accessor, eff_id, &target_pos);
        return;
    }

    let new_player_effect = EffectModule::req(
        fighter.module_accessor,
        eff,
        &target_pos,
        &VECTOR_ZERO,
        3.0,
        0,
        -1,
        false,
        0
    );
    WorkModule::set_int64(fighter.module_accessor, new_player_effect as u64, FIGHTER_ROSETTA_INSTANCE_WORK_ID_INT_CURSOR_EFF);
}
unsafe extern "C" fn try_activate_pointer(fighter: &mut L2CFighterCommon) {
    if StatusModule::status_kind(fighter.module_accessor) == *FIGHTER_STATUS_KIND_SPECIAL_LW {
        return;
    }
    pointer_eff(fighter,false);
    return;

    if !ArticleModule::is_exist(fighter.module_accessor, *FIGHTER_ROSETTA_GENERATE_ARTICLE_POINTER) {
        ArticleModule::generate_article(fighter.module_accessor, *FIGHTER_ROSETTA_GENERATE_ARTICLE_POINTER, false, -1);
    }
    //Needs another pointer for down special?
    let pointer_article = ArticleModule::get_article(fighter.module_accessor, *FIGHTER_ROSETTA_GENERATE_ARTICLE_POINTER);
    let pointer_id = smash::app::lua_bind::Article::get_battle_object_id(pointer_article) as u32;
    let pointer_boma = sv_battle_object::module_accessor(pointer_id);
    if StatusModule::status_kind(pointer_boma) == *WEAPON_ROSETTA_POINTER_STATUS_KIND_CAPTURE {
        StatusModule::change_status_force(pointer_boma, WEAPON_ROSETTA_POINTER_STATUS_KIND_CURSOR, false);
    }
    let target_x = WorkModule::get_float(fighter.module_accessor,FIGHTER_ROSETTA_INSTANCE_WORK_ID_FLOAT_CURSOR_X);
    let target_y = WorkModule::get_float(fighter.module_accessor,FIGHTER_ROSETTA_INSTANCE_WORK_ID_FLOAT_CURSOR_Y);
    let target_pos = Vector3f { x: target_x, y: target_y, z: 0.0 };
    PostureModule::set_pos(pointer_boma,&target_pos);
}

unsafe extern "C" fn try_fire_starbit(fighter: &mut L2CFighterCommon) {
    if !ArticleModule::is_exist(fighter.module_accessor, *FIGHTER_ROSETTA_GENERATE_ARTICLE_TICO) {return;}

    if !WorkModule::is_flag(fighter.module_accessor,FIGHTER_ROSETTA_INSTANCE_WORK_ID_FLAG_MOUSE_CLICK) {return;}
    WorkModule::off_flag(fighter.module_accessor,FIGHTER_ROSETTA_INSTANCE_WORK_ID_FLAG_MOUSE_CLICK);

    let target_x = WorkModule::get_float(fighter.module_accessor,FIGHTER_ROSETTA_INSTANCE_WORK_ID_FLOAT_CURSOR_X);
    let target_y = WorkModule::get_float(fighter.module_accessor,FIGHTER_ROSETTA_INSTANCE_WORK_ID_FLOAT_CURSOR_Y);

    let tico = ArticleModule::get_article(fighter.module_accessor, *FIGHTER_ROSETTA_GENERATE_ARTICLE_TICO);
    if ArticleModule::is_exist(fighter.module_accessor, *WEAPON_ROSETTA_TICO_GENERATE_ARTICLE_STARPIECE) {return;}

    //ArticleModule::generate_article(tico, *WEAPON_ROSETTA_TICO_GENERATE_ARTICLE_STARPIECE, false, -1);
    //let custom_starbit_article = ArticleModule::get_article(tico, *WEAPON_ROSETTA_TICO_GENERATE_ARTICLE_STARPIECE);
    let target_pos = Vector3f { x: target_x, y: target_y, z: 0.0 };
    //PostureModule::set_pos(custom_starbit_article,&target_pos);
    
    EffectModule::req(
        fighter.module_accessor,
        Hash40::new("rosetta_strapiece_break"),
        &target_pos,
        &VECTOR_ZERO,
        1.0,
        0,
        -1,
        false,
        0
    );
}

unsafe extern "C" fn rosetta_special_lw_init(fighter: &mut L2CFighterCommon) -> L2CValue {
    ArticleModule::remove_exist(fighter.module_accessor, *FIGHTER_ROSETTA_GENERATE_ARTICLE_POINTER, ArticleOperationTarget(*ARTICLE_OPE_TARGET_ALL));
    0.into()
}

unsafe extern "C" fn rosetta_frame(fighter: &mut L2CFighterCommon) {
    try_activate_pointer(fighter);
    try_fire_starbit(fighter);
}

pub extern "C" fn rosetta_frame_wrapper(fighter: &mut smash::lua2cpp::L2CFighterCommon) {
    unsafe {
        if WorkModule::is_flag(fighter.module_accessor, FIGHTER_ROSETTA_INSTANCE_WORK_ID_FLAG_MOUSE_CONTROLS) {
            println!("OH MY GOD");
            rosetta_frame(fighter);
        }
    }
}

unsafe extern "C" fn pointer_cursor_pre(weapon: &mut L2CWeaponCommon) -> L2CValue {
    StatusModule::init_settings(
        weapon.module_accessor,
        SituationKind(*SITUATION_KIND_NONE),
        *WEAPON_KINETIC_TYPE_NONE,
        *GROUND_CORRECT_KIND_NONE as u32,
        GroundCliffCheckKind(0),
        false,
        0,
        0,
        0,
        0
    );
    0.into()
}
unsafe extern "C" fn pointer_cursor_main(weapon: &mut L2CWeaponCommon) -> L2CValue {
    MotionModule::change_motion(weapon.module_accessor, Hash40::new("capture_3"), 0.0, 1.0, false, 0.0, false, false); //?
    weapon.fastshift(L2CValue::Ptr(pointer_cursor_main_loop as *const () as _))
}

unsafe extern "C" fn pointer_cursor_main_loop(weapon: &mut L2CWeaponCommon) -> L2CValue {
    0.into()
}

pub fn install() {   
    Agent::new("rosetta")
        .status(Init, *FIGHTER_STATUS_KIND_SPECIAL_LW, rosetta_special_lw_init)
        .on_line(Main, rosetta_frame_wrapper)
    .install();

    Agent::new("rosetta_pointer")
        .status(Pre, WEAPON_ROSETTA_POINTER_STATUS_KIND_CURSOR, pointer_cursor_pre)
        .status(Main, WEAPON_ROSETTA_POINTER_STATUS_KIND_CURSOR, pointer_cursor_main)
        .status(End, WEAPON_ROSETTA_POINTER_STATUS_KIND_CURSOR, empty_status)
    .install();
}