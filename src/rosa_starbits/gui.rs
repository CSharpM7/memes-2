use sharpsmashlinesuite::imports::imports_agent::*;
use smash_rs::phx::Vec2;
use super::*;
use imgui_api::bindings::*;
/*
extern "C" {
    #[link_name = "_ZN3app6camera13get_camera_rangeEv"]
    fn get_camera_range() -> Vector4f; //Vector4f?
} */

extern "C" {
    #[link_name = "\u{1}_ZN2nn3hid13GetMouseStateEPNS0_10MouseStateE"]
    pub fn get_mouse_state(
        arg1: *const MouseState
    );
    /*
    #[link_name = "\u{1}_ZN2nn3hid16GetKeyboardStateEPNS0_13KeyboardStateE"]
    pub fn get_keyboard_state(
        arg1: *const KeyboardState
    ); */
    #[link_name = "\u{1}_ZN3app11FighterUtil15is_photo_cameraEv"]
    pub fn is_photo_camera() -> bool;
}
/*
#[repr(simd)]
#[derive(Clone, Copy)]
struct Rect {
    vec: [f32; 4]
}
impl Rect {
    fn contains(&mut self, x: f32, y: f32) -> bool {
        ((self.vec[0] <= x && x <= self.vec[1]) && (self.vec[3] <= y && y <= self.vec[2]))
    }
    fn left(&mut self) -> f32 {self.vec[0]}
    fn right(&mut self) -> f32 {self.vec[1]}
    fn up(&mut self) -> f32 {self.vec[2]}
    fn down(&mut self) -> f32 {self.vec[3]}
} */
pub unsafe fn screen_pos_to_world_position(screen_x: f32, screen_y: f32) -> Vector2f {
    //let mouse = MouseState::get_current_state();
    let disp_size = get_display_size(); //(*igGetIO()).DisplaySize;
    let mouse_x_percent = (screen_x as f32) / disp_size.x;
    let mouse_y_percent = (screen_y as f32) / disp_size.y;

    let mut cam_zone = smash_rs::app::camera::get_camera_range();//Vector4f{x:0.0,y:200.0,z:200.0,w:0.0};//get_camera_range();
    let cam_width = (cam_zone.right - cam_zone.left).abs();
    let cam_to_world_x = (cam_width * mouse_x_percent) + cam_zone.left;
    let cam_height = (cam_zone.top - cam_zone.bottom).abs();
    let cam_to_world_y = cam_zone.top - (cam_height * mouse_y_percent);
    //println!("In X: {screen_x} / {} = {mouse_x_percent}",disp_size.x);

    //println!("{mouse_x_percent} * {cam_width} = {cam_to_world_x} ; {mouse_y_percent} * {cam_height} = {cam_to_world_y}");
    return  Vector2f { x: cam_to_world_x, y: cam_to_world_y };
}
pub unsafe fn mouse_to_world_position() -> Vector2f {
    let mouse = MouseState::get_current_state();
    return screen_pos_to_world_position(mouse.x as f32,mouse.y as f32);
}

pub enum MouseButton {
    Left = 0,
    Right = 1,
    Middle = 2,
    Forward = 3,
    Back = 4
}
#[repr(C)]
#[derive(Default)]
pub struct MouseState {
    pub sampling_number: u64,
    pub x: i32,
    pub y: i32,
    pub delta_x: i32,
    pub delta_y: i32,
    pub wheel_delta_x: i32,
    pub wheel_delta_y: i32,
    pub buttons: u32,
    pub attributes: u32,
}
impl MouseState {
    pub fn get_current_state() -> MouseState {
        let state = MouseState::default();
        unsafe {
            get_mouse_state(&state as _);
        }
        state
    }

    pub fn button_clicked(&self, btn: MouseButton) -> bool {
        self.buttons & (1 << btn as u32) != 0
    }
}

pub static mut IS_ENTERING_GAME: bool = false;
pub static mut CURRENT_GAME_STATE: GameState = GameState::WAITING_FOR_GAME_START;
pub static mut ROSETTA_ENTRY: i32 = -1;
pub static mut ROSETTA_ID: u32 = 0x50000000;
pub static mut ROSETTA_CHECKED: bool = false;
pub const USE_CUSTOM_CURSOR: bool = true;

#[derive(PartialEq, Clone, Debug)]
enum GameState {
    WAITING_FOR_GAME_START = 0,
    GAME_STARTED = 2,
    GAME_IN_PROGRESS = 3,
}
pub unsafe fn is_in_game() -> bool {
    CURRENT_GAME_STATE == GameState::GAME_IN_PROGRESS
}
pub unsafe fn update_show_mouse() {
    //imgui_api::imgui_smash_show_mouse(IS_IN_GAME);
    println!("Show mouse: {}",IS_ENTERING_GAME);
    if !IS_ENTERING_GAME {
        ROSETTA_CHECKED = false;
        ROSETTA_ID = *BATTLE_OBJECT_ID_INVALID as u32;
        CURRENT_GAME_STATE = GameState::WAITING_FOR_GAME_START;
    }
    else {
        CURRENT_GAME_STATE = GameState::GAME_STARTED;
    }
}

#[skyline::hook(offset = 0x15812b8, inline)]
unsafe fn once_per_frame(ctx: &mut skyline::hooks::InlineCtx) {
    once_per_frame_inner();
}

unsafe fn once_per_frame_inner() {
    //Find Rosa
    if !ROSETTA_CHECKED {
        println!("Finding Rosa...");
        ROSETTA_CHECKED = true;
        for entry_id in 0..FighterManager::entry_count(singletons::FighterManager() as _) as u32 {
            let id = get_active_battle_object_id_from_entry_id(entry_id).unwrap_or(*BATTLE_OBJECT_ID_INVALID as u32);
            if id == *BATTLE_OBJECT_ID_INVALID as u32 {continue;}
    
            let object = get_battle_object_from_id(id);
            if object.is_null() { continue; }
            let object = unsafe { &mut *object };
            let module_accessor = sv_battle_object::module_accessor(id);
    
            let fighter_kind = utility::get_kind(&mut *module_accessor);
            if fighter_kind == *FIGHTER_KIND_ROSETTA {
                println!("Found her!");
                super::CURSOR_X = SOURCE_DISP_WIDTH / 2.0;
                super::CURSOR_Y = SOURCE_DISP_HEIGHT / 2.0;
                ROSETTA_ENTRY = entry_id as i32;
                ROSETTA_ID = id;
                WorkModule::on_flag(module_accessor,FIGHTER_ROSETTA_INSTANCE_WORK_ID_FLAG_MOUSE_CONTROLS);
                break;
            }
        }
    }

    //Make sure a rosa exists
    if ROSETTA_ENTRY == -1 {return;}
    let rosa_id = get_active_battle_object_id_from_entry_id(ROSETTA_ENTRY as u32).unwrap_or(*BATTLE_OBJECT_ID_INVALID as u32);
    if rosa_id == *BATTLE_OBJECT_ID_INVALID as u32 {return;}
    let rosa_object = get_battle_object_from_id(rosa_id);
    if rosa_object.is_null() { println!("Rosa object is null"); return; }
    let rosa_object = unsafe { &mut *rosa_object };
    if !sv_battle_object::is_active(rosa_id) {println!("Rosa boma is inactive"); return;}
    let rosa_module_accessor = sv_battle_object::module_accessor(rosa_id);

    let mouse = MouseState::get_current_state();
    if mouse.button_clicked(MouseButton::Left) && !super::MOUSE_CLICK {
        super::MOUSE_CLICK = true;
        println!("CLICK!");
        WorkModule::on_flag(rosa_module_accessor,FIGHTER_ROSETTA_INSTANCE_WORK_ID_FLAG_MOUSE_CLICK);
    }
    else {
        super::MOUSE_CLICK = false;
        WorkModule::off_flag(rosa_module_accessor,FIGHTER_ROSETTA_INSTANCE_WORK_ID_FLAG_MOUSE_CLICK);
    }

    //Just so that the dev plugin can be used with this
    //let cursor_pos = mouse_to_world_position();
    
    let disp_size = get_display_size();//(*igGetIO()).DisplaySize;
    let delta_x = mouse.delta_x as f32;
    let delta_y = mouse.delta_y as f32;
    let min_delta = 0.75;
    let is_mouse_moving = delta_x.abs() >= min_delta || delta_y.abs() >= min_delta;
    WorkModule::set_flag(rosa_module_accessor,is_mouse_moving,FIGHTER_ROSETTA_INSTANCE_WORK_ID_FLAG_MOUSE_TRAIL_ENABLE);

    //if !is_mouse_moving { return;}
    let mut new_cursor_x = 0.0;
    let mut new_cursor_y = 0.0;
    let mut lerp_amount = 0.0;

    if !USE_CUSTOM_CURSOR {
        //Use mouse.x/mouse.y
        new_cursor_x = mouse.x as f32;
        new_cursor_y = mouse.y as f32;
        lerp_amount = 0.25;
    }
    else {
        //Create a custom mouse pos using delta
        let cursor_speed = 50.0;
        new_cursor_x = (super::CURSOR_X + (delta_x*cursor_speed)).clamp(0.0, disp_size.x);
        new_cursor_y = (super::CURSOR_Y + (delta_y*cursor_speed)).clamp(0.0, disp_size.y);

        lerp_amount = if is_mouse_moving {0.1} else {0.25};

    }

    //IDEALLY WE ALSO LERP, maybe only do it on the model side?
    //lerp_amount = 1.0;
    super::CURSOR_X = lerp(super::CURSOR_X,new_cursor_x,lerp_amount);
    super::CURSOR_Y = lerp(super::CURSOR_Y,new_cursor_y,lerp_amount);

    let disp_size = get_display_size(); //(*igGetIO()).DisplaySize;
    let mouse_x_percent = (CURSOR_X as f32) / disp_size.x;
    WorkModule::set_float(rosa_module_accessor,mouse_x_percent,FIGHTER_ROSETTA_INSTANCE_WORK_ID_FLOAT_CURSOR_SCREEN_X_PERCENT);
    let world_cursor_pos = screen_pos_to_world_position(CURSOR_X,CURSOR_Y);
    //let world_cursor_pos = Vector2f{x:super::CURSOR_X,y:super::CURSOR_X};

    WorkModule::set_float(rosa_module_accessor,world_cursor_pos.x,FIGHTER_ROSETTA_INSTANCE_WORK_ID_FLOAT_CURSOR_X);
    WorkModule::set_float(rosa_module_accessor,world_cursor_pos.y,FIGHTER_ROSETTA_INSTANCE_WORK_ID_FLOAT_CURSOR_Y);
    
    let spawn_pos = screen_pos_to_world_position(disp_size.x*0.5,disp_size.y*0.5);
    WorkModule::set_float(rosa_module_accessor,spawn_pos.x,FIGHTER_ROSETTA_INSTANCE_WORK_ID_FLOAT_SCREEN_CENTER_X);
    WorkModule::set_float(rosa_module_accessor,spawn_pos.y,FIGHTER_ROSETTA_INSTANCE_WORK_ID_FLOAT_SCREEN_CENTER_Y);
}

#[skyline::hook(offset = 0x1b7b814+0x0, inline)]
unsafe fn match_load(ctx: &mut skyline::hooks::InlineCtx) {
    IS_ENTERING_GAME = true;
    update_show_mouse();
}
#[skyline::hook(offset = 0x1585b20)]
unsafe fn game_over_declare(param_1: u64) {
    IS_ENTERING_GAME = false;
    update_show_mouse();
    call_original!(param_1);
}
// game_end handles the normal end of game flow
#[skyline::hook(offset = 0x14d6590)]
unsafe fn game_end(game_state: u64) {
    IS_ENTERING_GAME = false;
    update_show_mouse();
    call_original!(game_state);
}
// game_exit handles player-initiated end of game flow
#[skyline::hook(offset = 0x14d7ef0)]
unsafe fn game_exit(game_state: u64, arg: u64) {
    IS_ENTERING_GAME = false;
    update_show_mouse();
    call_original!(game_state, arg);
}

use skyline::libc::c_char;
use std::os::raw::c_void;
#[repr(C)]
pub struct HashedString {
    pub length: u32,
    pub hash: u32,
    pub string: [u8; 64],
}
impl HashedString {
    pub fn set(&mut self, replacement: &str) {
        self.length = replacement.len() as u32;
        self.string[..replacement.len()].copy_from_slice(replacement.as_bytes());
        self.string[replacement.len()] = b'\0';
    }

    pub fn as_str(&self) -> &str {
        let len = self.string.iter().position(|&c| c == 0).unwrap_or(self.string.len());
        std::str::from_utf8(&self.string[..len]).unwrap_or("")
    }
}
#[skyline::hook(offset = 0x37266d0)]
unsafe fn scene_transition(
    list_ptr: *mut c_void,
    key_struct: *const HashedString,
    context_struct: *const HashedString,
    factory: *mut c_void
) {
    if !key_struct.is_null() {
        let str_ptr = (key_struct as *const u8).add(8) as *const c_char;
        let initial_key = skyline::from_c_str(str_ptr);
        let str_ptr2 = (context_struct as *const u8).add(8) as *const c_char;
        let context_key = skyline::from_c_str(str_ptr2);
        
        if CURRENT_GAME_STATE == GameState::GAME_IN_PROGRESS {
            IS_ENTERING_GAME = false;
            update_show_mouse();
        }
    }
    call_original!(list_ptr, key_struct, context_struct, factory);
}

pub fn offset_to_addr(offset: usize) -> *const () {
    use skyline::hooks::{getRegionAddress, Region};
    unsafe { (getRegionAddress(Region::Text) as *const u8).add(offset) as _ }
}

pub unsafe fn update_game_state(state: &GameState) {
    match state {
        GameState::WAITING_FOR_GAME_START => {
            if *(offset_to_addr(0x53050f0) as *const u32) == 0x2010000 {
                if FighterManager::is_ready_go(singletons::FighterManager() as _) {
                    CURRENT_GAME_STATE = GameState::GAME_STARTED;
                }
            }
        },
        GameState::GAME_STARTED =>  {
            if !sv_information::is_ready_go() {
                return;
            }
            //ENABLE_FREE_CAM = false;
            for entry_id in 0..FighterManager::entry_count(singletons::FighterManager() as _) as u32 {
                let id = get_active_battle_object_id_from_entry_id(entry_id).unwrap_or(*BATTLE_OBJECT_ID_INVALID as u32);
                if id == *BATTLE_OBJECT_ID_INVALID as u32 {return;}

                let object = get_battle_object_from_id(id);
                if object.is_null() { return; }
            }
            println!("Begin game");
            CURRENT_GAME_STATE = GameState::GAME_IN_PROGRESS;
        },
        GameState::GAME_IN_PROGRESS => {
            if lua_bind::FighterManager::is_result_mode(singletons::FighterManager() as _) {
                CURRENT_GAME_STATE = GameState::WAITING_FOR_GAME_START;
            }
            else {
                once_per_frame_inner();
            }
        },
    };
}

pub static TOOL_TITLE: &str = "Memes\0";
pub static SAMPLE_TEXT: &str = "Yay a window from another plugin!\0";
pub const SOURCE_DISP_WIDTH: f32 = 1270.0;//1920.0;
pub const SOURCE_DISP_HEIGHT: f32 = 720.0;//1080.0;

pub fn get_display_size() -> Vector2f {
    Vector2f{x: SOURCE_DISP_WIDTH, y: SOURCE_DISP_HEIGHT}
    //let disp_size = (*igGetIO()).DisplaySize;
    //return Vector2f{x: disp_size.x, y: disp_size.y};
}
pub fn get_fixed_width(pos: f32, cur_disp_width: f32) -> f32 {
    if(cur_disp_width == SOURCE_DISP_WIDTH){
        pos
    } else {
        let multi = pos / SOURCE_DISP_WIDTH;
        multi * cur_disp_width
    }
}


pub fn get_fixed_height(pos: f32, cur_disp_height: f32) -> f32 {
    if(cur_disp_height == SOURCE_DISP_HEIGHT){
        pos
    } else {
        let multi = pos / SOURCE_DISP_HEIGHT;
        multi * cur_disp_height
    }
}

unsafe extern "C" fn draw() {
    if is_in_game() {
        if ROSETTA_ENTRY == -1 {return;}
        if !USE_CUSTOM_CURSOR {imgui_api::imgui_smash_show_mouse(true);}
        
        return;
        let disp_size = (*igGetIO()).DisplaySize;
        
        let window_width = get_fixed_width(500.0, disp_size.x);
        let window_y_pos = get_fixed_height(700.0, disp_size.y) ;
        let window_height = (disp_size.y - window_y_pos) - (get_fixed_height(14.0, disp_size.y));
        let windwow_x_pos = get_fixed_width(SOURCE_DISP_WIDTH - window_width, disp_size.x);
        igSetNextWindowPos(ImVec2{ x: windwow_x_pos, y: window_y_pos }, ImGuiCond_FirstUseEver as _, ImVec2{ x: 0.0, y: 0.0 });
        igSetNextWindowSize(ImVec2{ x: window_width, y: window_height }, ImGuiCond_FirstUseEver as _);
    
        let mut flags = 0;
        flags |= ImGuiWindowFlags_NoCollapse;
    
        let mut open = true;
        if(!igBegin(TOOL_TITLE.as_ptr() as _, &mut open as *mut bool, flags as _)){
            igEnd();
            return;
        }
        let mut style = igGetStyle();
        igStyleColorsDark(style);
        (*style).FontScaleMain = 1.5;
    
        igEnd();
    }
    else {
        imgui_api::imgui_smash_show_mouse(false);
    }

}


pub fn install_hook() {
    unsafe {
        imgui_api::imgui_smash_add_on_draw_frame(draw as _);
    }
    skyline::install_hooks!(
        //once_per_frame,
        match_load,
        game_over_declare,
        game_end,
        game_exit,
        scene_transition,
    );
    std::thread::spawn(|| {
        std::thread::sleep(std::time::Duration::from_secs(2));
        
        loop {
            std::thread::sleep(std::time::Duration::from_millis(1000 / 16));
            unsafe { update_game_state(&CURRENT_GAME_STATE); }
        }
    });
}

pub fn mods_mounted() {
    unsafe {
        igSetCurrentContext(imgui_api::imgui_get_context() as _);
    }
    install_hook();
}