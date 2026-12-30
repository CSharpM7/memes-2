use sharpsmashlinesuite::imports::imports_agent::*;
use super::*;
use imgui_api::bindings::*;

extern "C" {
    #[link_name = "_ZN3app6camera13get_camera_rangeEv"]
    fn get_camera_range() -> Vector4f; //Vector4f?
}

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
pub unsafe fn mouse_to_world_position() -> Vector2f {
    let mouse = MouseState::get_current_state();
    let disp_size = (*igGetIO()).DisplaySize;
    let mouse_x_percent = (mouse.x as f32) / disp_size.x;
    let mouse_y_percent = (mouse.y as f32) / disp_size.y;

    let mut cam_zone = get_camera_range();
    let cam_width = (cam_zone.x - cam_zone.y);
    let cam_to_world_x = (cam_width * mouse_x_percent) + cam_zone.x;
    let cam_height = (cam_zone.z - cam_zone.w);
    let cam_to_world_y = (cam_height * mouse_y_percent) + cam_zone.w;

    println!("{mouse_x_percent} * {cam_width} = {cam_to_world_x} ; {mouse_y_percent} * {cam_height} = {cam_to_world_y}");
    return  Vector2f { x: cam_to_world_x, y: cam_to_world_y };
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
    return;
    if !is_in_game() {return;}
    let mouse = MouseState::get_current_state();
    if mouse.button_clicked(MouseButton::Left) && !super::MOUSE_CLICK {
        super::MOUSE_CLICK = true;
        println!("CLICK!");
    }
    else {
        super::MOUSE_CLICK = false;
    }

    //Just so that the dev plugin can be used with this
    let cursor_pos = mouse_to_world_position();
    super::CURSOR_X = cursor_pos.x;
    super::CURSOR_Y = cursor_pos.y;
    for entry_id in 0..FighterManager::entry_count(singletons::FighterManager() as _) as u32 {
        let id = get_active_battle_object_id_from_entry_id(entry_id).unwrap_or(*BATTLE_OBJECT_ID_INVALID as u32);
        if id == *BATTLE_OBJECT_ID_INVALID as u32 {continue;}

        let object = get_battle_object_from_id(id);
        if object.is_null() { continue; }
        let object = unsafe { &mut *object };
        let module_accessor = sv_battle_object::module_accessor(id);

        let fighter_kind = utility::get_kind(&mut *module_accessor);
        if fighter_kind == *FIGHTER_KIND_ROSETTA {
            WorkModule::set_float(module_accessor,CURSOR_X,FIGHTER_ROSETTA_INSTANCE_WORK_ID_FLOAT_CURSOR_X);
            WorkModule::set_float(module_accessor,CURSOR_Y,FIGHTER_ROSETTA_INSTANCE_WORK_ID_FLOAT_CURSOR_Y);
            WorkModule::set_flag(module_accessor,MOUSE_CLICK,FIGHTER_ROSETTA_INSTANCE_WORK_ID_FLAG_MOUSE_CLICK);
        }
    }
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


pub unsafe fn update_game_state(state: &GameState) {
    match state {
        GameState::WAITING_FOR_GAME_START => {
            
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
            CURRENT_GAME_STATE = GameState::GAME_IN_PROGRESS;
        },
        GameState::GAME_IN_PROGRESS => {
            if lua_bind::FighterManager::is_result_mode(singletons::FighterManager() as _) {
                CURRENT_GAME_STATE = GameState::WAITING_FOR_GAME_START;
            }
            else {
                //once_per_frame_inner();
            }
        },
    };
}

pub static TOOL_TITLE: &str = "Memes\0";
pub static SAMPLE_TEXT: &str = "Yay a window from another plugin!\0";
pub const SOURCE_DISP_WIDTH: f32 = 1920.0;
pub const SOURCE_DISP_HEIGHT: f32 = 1080.0;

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
        imgui_api::imgui_smash_show_mouse(true);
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
        igText(SAMPLE_TEXT.as_ptr() as _);
    
        igEnd();
    }

}

pub unsafe extern "C" fn setup_imgui_context(imgui_ctx: *mut u64){
    igSetCurrentContext(imgui_ctx as _);
}

pub fn install_hook() {
    skyline::install_hooks!(
        //once_per_frame,
        match_load,
        game_over_declare,
        game_end,
        game_exit,
    );
    unsafe {
        imgui_api::imgui_setup_context(setup_imgui_context);
        imgui_api::imgui_smash_add_on_draw_frame(draw as _);
    }
    std::thread::spawn(|| {
        std::thread::sleep(std::time::Duration::from_secs(2));
        
        loop {
            std::thread::sleep(std::time::Duration::from_millis(1000 / 16));
            unsafe { update_game_state(&CURRENT_GAME_STATE); }
        }
    }); 
}