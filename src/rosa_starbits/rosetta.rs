use sharpsmashlinesuite::consts::VECTOR_ZERO;

use crate::imports::imports_status::*;
use crate::imports::imports_acmd::*;
use super::*;

pub const WEAPON_ROSETTA_CURSOR_STATUS_KIND_MAIN: i32 = 0;
pub const WEAPON_ROSETTA_CURSOR_INT_EFF: i32 = 0x10000009;
pub const STARBIT_COOLDOWN: i32 = 10;

pub const WEAPON_ROSETTA_CURSORBIT_STATUS_KIND_TEMP: i32 = 1;
pub const WEAPON_ROSETTA_CURSORBIT_STATUS_KIND_FLY: i32 = 0;
pub const WEAPON_ROSETTA_CURSORBIT_STATUS_KIND_BURST: i32 = 2;
pub const WEAPON_ROSETTA_CURSORBIT_INSTANCE_FLOAT_TARGET_X: i32 = 0x2;
pub const WEAPON_ROSETTA_CURSORBIT_INSTANCE_FLOAT_TARGET_Y: i32 = 0x3;

unsafe extern "C" fn pointer_temp_eff(fighter: &mut L2CFighterCommon, force_respawn: bool) {
    let target_x = WorkModule::get_float(fighter.module_accessor,FIGHTER_ROSETTA_INSTANCE_WORK_ID_FLOAT_CURSOR_X);
    let target_y = WorkModule::get_float(fighter.module_accessor,FIGHTER_ROSETTA_INSTANCE_WORK_ID_FLOAT_CURSOR_Y);
    let target_pos = Vector3f { x: target_x, y: target_y, z: 0.0 };

    let eff_id = WorkModule::get_int64(fighter.module_accessor, FIGHTER_ROSETTA_INSTANCE_WORK_ID_INT_CURSOR_EFF) as u32;
    let mut eff = Hash40::new("sys_aura_light");
    if force_respawn {
        EffectModule::kill(fighter.module_accessor, eff_id, false, false);
        EffectModule::kill_kind(fighter.module_accessor, eff, false, false);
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
        if ArticleModule::is_exist(fighter.module_accessor, GENERATE_ARTICLE_CURSOR) {
            ArticleModule::remove_exist(fighter.module_accessor, GENERATE_ARTICLE_CURSOR, ArticleOperationTarget(*ARTICLE_OPE_TARGET_ALL));
        }
        return;
    }
    //pointer_eff(fighter,false);
    //return;

    if !ArticleModule::is_exist(fighter.module_accessor, GENERATE_ARTICLE_CURSOR) {
        ArticleModule::generate_article(fighter.module_accessor, GENERATE_ARTICLE_CURSOR, false, -1);
    }
}

unsafe extern "C" fn try_fire_starbit(fighter: &mut L2CFighterCommon) {
    if !ArticleModule::is_exist(fighter.module_accessor, *FIGHTER_ROSETTA_GENERATE_ARTICLE_TICO) {return;}

    if WorkModule::get_int(fighter.module_accessor, FIGHTER_ROSETTA_INSTANCE_WORK_ID_INT_STARBIT_COOLDOWN) > 0 {return;}

    if !WorkModule::is_flag(fighter.module_accessor,FIGHTER_ROSETTA_INSTANCE_WORK_ID_FLAG_MOUSE_CLICK) {return;}
    if !ArticleModule::is_generatable(fighter.module_accessor, GENERATE_ARTICLE_CURSOR_BIT) 
    //|| ArticleModule::is_exist(fighter.module_accessor, GENERATE_ARTICLE_CURSOR_BIT) 
    {
        return;
    }
    WorkModule::off_flag(fighter.module_accessor,FIGHTER_ROSETTA_INSTANCE_WORK_ID_FLAG_MOUSE_CLICK);
    WorkModule::set_int(fighter.module_accessor, STARBIT_COOLDOWN, FIGHTER_ROSETTA_INSTANCE_WORK_ID_INT_STARBIT_COOLDOWN);

    let target_x = WorkModule::get_float(fighter.module_accessor,FIGHTER_ROSETTA_INSTANCE_WORK_ID_FLOAT_CURSOR_X);
    let target_y = WorkModule::get_float(fighter.module_accessor,FIGHTER_ROSETTA_INSTANCE_WORK_ID_FLOAT_CURSOR_Y);
    let target_pos = Vector3f { x: target_x, y: target_y, z: 0.0 };

    /*
    let tico = ArticleModule::get_article(fighter.module_accessor, *FIGHTER_ROSETTA_GENERATE_ARTICLE_TICO);
    let tico_id = smash::app::lua_bind::Article::get_battle_object_id(tico) as u32;
    let tico_boma = sv_battle_object::module_accessor(tico_id);
    if ArticleModule::is_exist(tico_boma, *WEAPON_ROSETTA_TICO_GENERATE_ARTICLE_STARPIECE) {return;}


    ArticleModule::generate_article(tico_boma, *WEAPON_ROSETTA_TICO_GENERATE_ARTICLE_STARPIECE, false, -1);
    let custom_starbit_article = ArticleModule::get_article(tico_boma, *WEAPON_ROSETTA_TICO_GENERATE_ARTICLE_STARPIECE);
    let starbit_id = smash::app::lua_bind::Article::get_battle_object_id(custom_starbit_article) as u32;
    let starbit_boma = sv_battle_object::module_accessor(starbit_id);
    PostureModule::set_pos(starbit_boma, &target_pos);
    //PostureModule::set_pos(custom_starbit_article,&target_pos);
     */
    ArticleModule::generate_article(fighter.module_accessor, GENERATE_ARTICLE_CURSOR_BIT, false, -1);
}

unsafe extern "C" fn rosetta_special_lw_init(fighter: &mut L2CFighterCommon) -> L2CValue {
    ArticleModule::remove_exist(fighter.module_accessor, *FIGHTER_ROSETTA_GENERATE_ARTICLE_POINTER, ArticleOperationTarget(*ARTICLE_OPE_TARGET_ALL));
    0.into()
}

unsafe extern "C" fn rosetta_frame(fighter: &mut L2CFighterCommon) {
    try_activate_pointer(fighter);
    try_fire_starbit(fighter);
    if WorkModule::get_int(fighter.module_accessor, FIGHTER_ROSETTA_INSTANCE_WORK_ID_INT_STARBIT_COOLDOWN) > 0 {
        WorkModule::dec_int(fighter.module_accessor, FIGHTER_ROSETTA_INSTANCE_WORK_ID_INT_STARBIT_COOLDOWN);
    }
}

pub extern "C" fn rosetta_frame_wrapper(fighter: &mut smash::lua2cpp::L2CFighterCommon) {
    unsafe {
        if WorkModule::is_flag(fighter.module_accessor, FIGHTER_ROSETTA_INSTANCE_WORK_ID_FLAG_MOUSE_CONTROLS) {
            rosetta_frame(fighter);
        }
    }
}

unsafe extern "C" fn cursor_common(weapon: &mut L2CWeaponCommon) {
    let owner = get_owner_boma(weapon);
    let target_x = WorkModule::get_float(owner,FIGHTER_ROSETTA_INSTANCE_WORK_ID_FLOAT_CURSOR_X);
    let target_y = WorkModule::get_float(owner,FIGHTER_ROSETTA_INSTANCE_WORK_ID_FLOAT_CURSOR_Y);
    let target_pos = Vector3f { x: target_x, y: target_y, z: 0.0 };
    PostureModule::set_pos(weapon.module_accessor,&target_pos);
}
unsafe extern "C" fn cursor_respawn_eff(weapon: &mut L2CWeaponCommon) {
    let owner = get_owner_boma(weapon);
    let show_trail = WorkModule::is_flag(owner,FIGHTER_ROSETTA_INSTANCE_WORK_ID_FLAG_MOUSE_TRAIL_ENABLE);

    let eff_id = WorkModule::get_int64(weapon.module_accessor, WEAPON_ROSETTA_CURSOR_INT_EFF) as u32;
    let mut eff = Hash40::new("rosetta_stracapture_line");

    if EffectModule::is_exist_effect(weapon.module_accessor, eff_id) {
        /*
        if !show_trail {
            EffectModule::kill(weapon.module_accessor, eff_id, false, false);
            EffectModule::kill_kind(weapon.module_accessor, eff, false, false);
        } 
        */
        return;
    }
    if !show_trail {return;}

    let new_effect = EffectModule::req_follow(weapon.module_accessor, eff, Hash40::new("special_lw_hit_turn_front_frame"), &VECTOR_ZERO, &VECTOR_ZERO, 1.0, true, 0, 0, 0, 0, 0, false, false);
    EffectModule::enable_sync_init_pos_last(weapon.module_accessor);

    WorkModule::set_int64(weapon.module_accessor, new_effect as u64, WEAPON_ROSETTA_CURSOR_INT_EFF);
}

unsafe extern "C" fn cursor_pre(weapon: &mut L2CWeaponCommon) -> L2CValue {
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
unsafe extern "C" fn cursor_main(weapon: &mut L2CWeaponCommon) -> L2CValue {
    //ModelModule::set_render_offset_position(fighter.module_accessor, &Vector3f::new(0.0, 0.0, 50.0));
    ModelModule::set_depth_offset(weapon.module_accessor, 50.0);

    LinkModule::remove_model_constraint(weapon.module_accessor, false);
    LinkModule::set_attribute(weapon.module_accessor, *WEAPON_LINK_NO_CONSTRAINT, LinkAttribute{_address: *LINK_ATTRIBUTE_REFERENCE_PARENT_POS as u8}, false);
    MotionModule::change_motion(weapon.module_accessor, Hash40::new("capture_1"), 0.0, 0.0, false, 0.0, false, false); //?
    weapon.fastshift(L2CValue::Ptr(cursor_main_loop as *const () as _))
}

unsafe extern "C" fn cursor_main_loop(weapon: &mut L2CWeaponCommon) -> L2CValue {
    cursor_common(weapon);
    return 0.into();

    //cursor_respawn_eff(weapon);
    if MotionModule::is_end(weapon.module_accessor) {
        MotionModule::change_motion(weapon.module_accessor, Hash40::new("capture_1"), 0.0, 1.0, false, 0.0, false, false); 
    }
    0.into()
}
unsafe extern "C" fn effect_capture1(agent: &mut L2CAgentBase) {
    for _ in 0..i32::MAX {
        if macros::is_excute(agent) {
            macros::EFFECT_FOLLOW(agent, Hash40::new("rosetta_stracapture_line"), Hash40::new("special_lw_hit_turn_front_frame"), 0, 0, 0, 0, 0, 0, 1, true);
            EffectModule::enable_sync_init_pos_last(agent.module_accessor);
        }
        wait(agent.lua_state_agent, 60.0);
        if macros::is_excute(agent) {
            macros::EFFECT_OFF_KIND(agent, Hash40::new("rosetta_stracapture_line"), false,false);
        }
    }
}

unsafe extern "C" fn cursorbit_pre(weapon: &mut L2CWeaponCommon) -> L2CValue {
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
unsafe extern "C" fn cursorbit_main(weapon: &mut L2CWeaponCommon) -> L2CValue {
    ModelModule::set_mesh_visibility(weapon.module_accessor, Hash40::new("starpiece"), false);
    ModelModule::set_mesh_visibility(weapon.module_accessor, Hash40::new("starpieceshape"), false);
    MotionModule::change_motion(weapon.module_accessor, Hash40::new(""), 0.0, 0.0, false, 0.0, false, false); //?
    weapon.fastshift(L2CValue::Ptr(cursorbit_main_loop as *const () as _))
}

unsafe extern "C" fn cursorbit_main_loop(weapon: &mut L2CWeaponCommon) -> L2CValue {
    weapon.change_status(WEAPON_ROSETTA_CURSORBIT_STATUS_KIND_FLY.into(),false.into());
    0.into()
}

unsafe extern "C" fn cursorbit_fly_init(weapon: &mut L2CWeaponCommon) -> L2CValue {
    LinkModule::remove_model_constraint(weapon.module_accessor, false);
    LinkModule::unlink(weapon.module_accessor, *WEAPON_LINK_NO_CONSTRAINT);
    /* 
    LinkModule::set_attribute(weapon.module_accessor, *WEAPON_LINK_NO_CONSTRAINT, LinkAttribute{_address: *LINK_ATTRIBUTE_REFERENCE_PARENT_POS as u8}, false);
    LinkModule::set_attribute(weapon.module_accessor, *WEAPON_LINK_NO_CONSTRAINT, LinkAttribute{_address: *LINK_ATTRIBUTE_REFERENCE_PARENT_LR as u8}, false);
    */
    PostureModule::set_lr(weapon.module_accessor, 1.0);
    PostureModule::update_rot_y_lr(weapon.module_accessor);

    let owner = get_owner_boma(weapon);
    let percent_x_adjusted = WorkModule::get_float(owner,FIGHTER_ROSETTA_INSTANCE_WORK_ID_FLOAT_CURSOR_SCREEN_X_PERCENT) - 0.5;
    let max_rot = 5.0;

    //Positive towards right, so if towards the left side of the screen, rotate right
    let rot_y_offset = (percent_x_adjusted*-2.0)*max_rot;
    PostureModule::set_rot(weapon.module_accessor,&Vector3f{x:0.0,y:-90.0+rot_y_offset,z:0.0},0);

    cursor_common(weapon);
    0.into()
}
unsafe extern "C" fn cursorbit_fly_main(weapon: &mut L2CWeaponCommon) -> L2CValue {
    WorkModule::set_int(weapon.module_accessor, 15, *WEAPON_INSTANCE_WORK_ID_INT_INIT_LIFE);
    WorkModule::set_int(weapon.module_accessor, 15, *WEAPON_INSTANCE_WORK_ID_INT_LIFE);

    ModelModule::set_mesh_visibility(weapon.module_accessor, Hash40::new("starpiece"), true);
    ModelModule::set_mesh_visibility(weapon.module_accessor, Hash40::new("starpieceshape"), true);

    MotionModule::change_motion(weapon.module_accessor, Hash40::new("fly"), 0.0, 1.0, false, 0.0, false, false); //?
    weapon.fastshift(L2CValue::Ptr(cursorbit_fly_main_loop as *const () as _))
}

unsafe extern "C" fn cursorbit_fly_main_loop(weapon: &mut L2CWeaponCommon) -> L2CValue {
    let lost_attack = !AttackModule::is_attack(weapon.module_accessor, 0, false) && MotionModule::frame(weapon.module_accessor) > 2.0;
    if MotionModule::is_end(weapon.module_accessor) 
    //AttackModule::is_infliction(weapon.module_accessor, *COLLISION_KIND_MASK_REFLECTOR) 
    //|| lost_attack 
    {
        weapon.change_status(WEAPON_ROSETTA_CURSORBIT_STATUS_KIND_BURST.into(),true.into());
    }

    0.into()
}
unsafe extern "C" fn cursorbit_fly_end(weapon: &mut L2CWeaponCommon) -> L2CValue {    
    0.into()
}

unsafe extern "C" fn cursorbit_burst_main(weapon: &mut L2CWeaponCommon) -> L2CValue {
    WorkModule::set_int(weapon.module_accessor, 2, *WEAPON_INSTANCE_WORK_ID_INT_LIFE);

    ModelModule::set_mesh_visibility(weapon.module_accessor, Hash40::new("starpiece"), false);
    ModelModule::set_mesh_visibility(weapon.module_accessor, Hash40::new("starpieceshape"), false);
    
    MotionModule::change_motion(weapon.module_accessor, Hash40::new("burst"), 0.0, 1.0, false, 0.0, false, false);
    weapon.fastshift(L2CValue::Ptr(cursorbit_burst_main_loop as *const () as _))
}
unsafe extern "C" fn cursorbit_burst_main_loop(weapon: &mut L2CWeaponCommon) -> L2CValue {
    if WorkModule::count_down_int(weapon.module_accessor, *WEAPON_INSTANCE_WORK_ID_INT_LIFE, 0) {
        notify_event_msc_cmd!(weapon, Hash40::new_raw(0x199c462b5d));

    }
    0.into()
}

unsafe extern "C" fn game_fly(agent: &mut L2CAgentBase) {
    if macros::is_excute(agent) {
        macros::ATTACK(agent, 0, 0, Hash40::new("all"), 3.0, 86, 32, 0, 72, 2.3, 0.0, 0.0, 0.0, Some(0.0), Some(0.0), Some(0.0), 0.5, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, -1.5, 0.0, 0, true, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_magic"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_MAGIC, *ATTACK_REGION_OBJECT);
    }
}
unsafe extern "C" fn effect_fly(agent: &mut L2CAgentBase) {
    if macros::is_excute(agent) {
        macros::EFFECT_FOLLOW(agent, Hash40::new("rosetta_strapiece_line"), Hash40::new("all"), 0, 0, 0, 0, 0, 0, 1.3, true);
    }
}
unsafe extern "C" fn sound_fly(agent: &mut L2CAgentBase) {
    if macros::is_excute(agent) {
        macros::PLAY_SE(agent, Hash40::new("se_rosetta_final02"));
    }
}
unsafe extern "C" fn game_burst(agent: &mut L2CAgentBase) {
    if macros::is_excute(agent) {
        /*
        ControlModule::set_rumble(agent.module_accessor, Hash40::new("rbkind_erase"), 0, false, *BATTLE_OBJECT_ID_INVALID as u32);

        macros::ATTACK(agent, 0, 0, Hash40::new("top"), 10.0, 115, 100, 50, 0, 12.5, 0.0, 0.0, 0.0, None, None, None, 0.5, 0.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, true, 0, -1.0, 3, false, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_MAGIC);
        */
    }
    wait(agent.lua_state_agent, 1.0);
    if macros::is_excute(agent) {
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x199c462b5d));
    }
}
unsafe extern "C" fn effect_burst(agent: &mut L2CAgentBase) {
    if macros::is_excute(agent) {
        macros::EFFECT(agent, Hash40::new("rosetta_strapiece_break"), Hash40::new("all"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
        EFFECT_DETACH_KIND(agent, Hash40::new("rosetta_strapiece_break"), 0);
    }
}
unsafe extern "C" fn sound_burst(agent: &mut L2CAgentBase) {
    if macros::is_excute(agent) {
        macros::PLAY_SE(agent, Hash40::new("se_rosetta_special_s01"));
    }
}

pub fn install() {   
    Agent::new("rosetta")
        .status(Init, *FIGHTER_STATUS_KIND_SPECIAL_LW, rosetta_special_lw_init)
        .on_line(Main, rosetta_frame_wrapper)
    .install();

    Agent::new("rosetta_cursor")
        .acmd("effect_capture1", effect_capture1, Priority::Default)
        .status(Pre, WEAPON_ROSETTA_CURSOR_STATUS_KIND_MAIN, cursor_pre)
        .status(Main, WEAPON_ROSETTA_CURSOR_STATUS_KIND_MAIN, cursor_main)
        .status(End, WEAPON_ROSETTA_CURSOR_STATUS_KIND_MAIN, empty_status)
    .install();

    Agent::new("rosetta_cursorbit")
        .acmd("game_fly", game_fly, Priority::Default)
        .acmd("effect_fly", effect_fly, Priority::Default)
        .acmd("sound_fly", sound_fly, Priority::Default)
        .acmd("game_burst", game_burst, Priority::Default)
        .acmd("effect_burst", effect_burst, Priority::Default)
        .acmd("sound_burst", sound_burst, Priority::Default)
        .status(Pre, WEAPON_ROSETTA_CURSORBIT_STATUS_KIND_TEMP, cursorbit_pre)
        .status(Init, WEAPON_ROSETTA_CURSORBIT_STATUS_KIND_TEMP, cursorbit_fly_init)
        .status(Main, WEAPON_ROSETTA_CURSORBIT_STATUS_KIND_TEMP, cursorbit_main)
        .status(End, WEAPON_ROSETTA_CURSORBIT_STATUS_KIND_TEMP, empty_status)

        .status(Pre, WEAPON_ROSETTA_CURSORBIT_STATUS_KIND_FLY, cursorbit_pre)
        .status(Init, WEAPON_ROSETTA_CURSORBIT_STATUS_KIND_FLY, cursorbit_fly_init)
        .status(Main, WEAPON_ROSETTA_CURSORBIT_STATUS_KIND_FLY, cursorbit_fly_main)
        .status(End, WEAPON_ROSETTA_CURSORBIT_STATUS_KIND_FLY, cursorbit_fly_end)

        .status(Pre, WEAPON_ROSETTA_CURSORBIT_STATUS_KIND_BURST, cursorbit_pre)
        .status(Main, WEAPON_ROSETTA_CURSORBIT_STATUS_KIND_BURST, cursorbit_burst_main)
        .status(End, WEAPON_ROSETTA_CURSORBIT_STATUS_KIND_BURST, empty_status)
    .install();
}

#[skyline::from_offset(0x33bd9c0 + 0x5b0)]
pub unsafe extern "C" fn normal_weapon_hit_handler(vtable: u64, weapon: *mut smash::app::Weapon, something: u32) -> u64;

unsafe extern "C" fn cursorbit_on_attack_mask(vtable: u64, weapon: &mut smash::app::Weapon, collision_kind_mask: u32) -> u64 {
    for _ in 0..3 {
        println!("ON HIT...");
    }
    if collision_kind_mask & (*COLLISION_KIND_MASK_HIT | *COLLISION_KIND_MASK_SHIELD | *COLLISION_KIND_MASK_REFLECTOR) as u32 != 0 {
        for _ in 0..3 {
            println!("BRUST");
        }
        StatusModule::change_status_request(weapon.battle_object.module_accessor, WEAPON_ROSETTA_CURSORBIT_STATUS_KIND_BURST, false);
        return 1;
    }
    let original: unsafe extern "C" fn(vtable: u64, weapon: *mut smash::app::Weapon, collision_kind_mask: u32) -> u64 = core::mem::transmute(
        get_original_weapon_vtable(WEAPON_KIND_CURSOR_BIT,WeaponVtableSlot::WeaponOnAttackMask),
    );
    return original(vtable,weapon,collision_kind_mask);
}
unsafe extern "C" fn cursorbit_is_pocketable(_obj: *mut u8, _weapon: &mut BattleObject) -> bool {
    false
}
unsafe extern "C" fn cursorbit_on_remove(_obj: *mut u8, _weapon: &mut BattleObject) {
}

pub fn install_hook() {
    unsafe {
        replace_weapon_vtable(
            WEAPON_KIND_CURSOR_BIT,
            WeaponVtableSlot::WeaponOnAttackMask,
            cursorbit_on_attack_mask as *const () as _
        );
        replace_weapon_vtable(
            WEAPON_KIND_CURSOR_BIT,
            WeaponVtableSlot::Unk58,
            cursorbit_is_pocketable as usize
        );
        replace_weapon_vtable(
            WEAPON_KIND_CURSOR_BIT,
            WeaponVtableSlot::OnWeaponRemove,
            cursorbit_on_remove as *const () as _
        );
        
    }
}