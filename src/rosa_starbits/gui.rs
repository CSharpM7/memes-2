use sharpsmashlinesuite::imports::imports_agent::*;
use super::*;

extern "C" {
    #[link_name = "_ZN3app6camera13get_camera_rangeEv"]
    fn get_camera_range() -> Rect; //Vector4f?
}

#[repr(simd)]
#[derive(Clone, Copy)]
struct Rect {
    vec: [f32; 4]
}
impl Rect {
    pub fn x(self) -> f32 {
        unsafe { core::intrinsics::simd::simd_extract(self, 0) }
    }
    pub fn set_x(&mut self, value: f32) {
        unsafe {
            *self = core::intrinsics::simd::simd_insert(*self, 0, value);
        }
    }
    pub fn y(self) -> f32 {
        unsafe { core::intrinsics::simd::simd_extract(self, 1) }
    }
    pub fn set_y(&mut self, value: f32) {
        unsafe {
            *self = core::intrinsics::simd::simd_insert(*self, 1, value);
        }
    }
    pub fn z(self) -> f32 {
        unsafe { core::intrinsics::simd::simd_extract(self, 2) }
    }
    pub fn set_z(&mut self, value: f32) {
        unsafe {
            *self = core::intrinsics::simd::simd_insert(*self, 2, value);
        }
    }
    pub fn w(self) -> f32 {
        unsafe { core::intrinsics::simd::simd_extract(self, 3) }
    }
    pub fn set_w(&mut self, value: f32) {
        unsafe {
            *self = core::intrinsics::simd::simd_insert(*self, 3, value);
        }
    }
    fn contains(&self, x: f32, y: f32) -> bool {
        (self.x() <= x && x <= self.y()) && (self.w() <= y && y <= self.z())
    }
    fn grow(&mut self, x: f32, y: f32) {
        self.set_x(self.x() - x);
        self.set_y(self.y() + x);
        self.set_z(self.z() + y);
        self.set_w(self.w() - y);
    }
    fn contains(&mut self, x: f32, y: f32) -> bool {
        ((self.vec[0] <= x && x <= self.vec[1]) && (self.vec[3] <= y && y <= self.vec[2]))
    }
    fn left(&mut self) -> f32 {self.vec[0]}
    fn right(&mut self) -> f32 {self.vec[1]}
    fn up(&mut self) -> f32 {self.vec[2]}
    fn down(&mut self) -> f32 {self.vec[3]}
}
pub unsafe fn mouse_to_world_position() -> Vector2f {
    let mouse = MouseState::get_current_state();
    let disp_size = (*igGetIO()).DisplaySize;
    let mouse_x_percent = (mouse.x as f32) / disp_size.x;
    let mouse_y_percent = (mouse.y as f32) / disp_size.y;

    let cam_zone = get_camera_range();
    let cam_width = (cam_zone.right() - cam_zone.left());
    let cam_to_world_x = (cam_width * mouse_x_percent) + cam_zone.left();
    let cam_height = (cam_zone.up() - cam_zone.down());
    let cam_to_world_y = (cam_height * mouse_y_percent) + cam_zone.down();

    println!("{mouse_x_percent} * {cam_width} = {cam_to_world_x} ; {mouse_y_percent} * {cam_height} = {cam_to_world_y}");
    return  Vector2f { x: cam_to_world_x, y: cam_to_world_y };
}

enum MouseButton {
    Left = 0,
    Right = 1,
    Middle = 2,
    Forward = 3,
    Back = 4
}
#[repr(C)]
#[derive(Default)]
struct MouseState {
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

pub static mut IS_IN_GAME: bool = false;
pub unsafe fn update_show_mouse() {
    imgui_api::imgui_smash_show_mouse(IS_IN_GAME);
}

#[skyline::hook(offset = 0x15812b8, inline)]
unsafe fn once_per_frame(ctx: &mut skyline::hooks::InlineCtx) {
    //let mouse = MouseState::get_current_state();
    if MouseState::button_clicked(MouseButton::Left) && !super::MOUSE_CLICK {
        super::MOUSE_CLICK = true;
    }
    else {
        super::MOUSE_CLICK = false;
    }

    //Just so that the dev plugin can be used with this
    let cursor_pos = mouse_to_world_position();
    super::CURSOR_X = cursor_pos.x;
    super::CURSOR_Y = cursor_pos.y;

    for x in 0..8 {
        if let Some(object_id) = get_active_battle_object_id_from_entry_id(x) {
            let object = get_battle_object_from_id(object_id);
            if !object.is_null() {
                let module_accessor = (&mut *(*object).module_accessor);
                let fighter_kind = utility::get_kind(boma);
                if fighter_kind == *FIGHTER_KIND_ROSETTA {
                    WorkModule::set_float(module_accessor,CURSOR_X,FIGHTER_ROSETTA_INSTANCE_WORK_ID_FLOAT_CURSOR_X);
                    WorkModule::set_float(module_accessor,CURSOR_Y,FIGHTER_ROSETTA_INSTANCE_WORK_ID_FLOAT_CURSOR_Y);
                    WorkModule::set_flag(module_accessor,MOUSE_CLICK,FIGHTER_ROSETTA_INSTANCE_WORK_ID_FLAG_MOUSE_CLICK);
                }
            }
        }
    }
}

#[skyline::hook(offset = 0x1b7b814+0x0, inline)]
unsafe fn match_load(ctx: &mut skyline::hooks::InlineCtx) {
    IS_IN_GAME = true;
    update_show_mouse();
}
#[skyline::hook(offset = 0x1585b20)]
unsafe fn game_over_declare(param_1: u64) {
    IS_IN_GAME = false;
    update_show_mouse();
    call_original!(param_1);
}
// game_end handles the normal end of game flow
#[skyline::hook(offset = 0x14d6590)]
unsafe fn game_end(game_state: u64) {
    IS_IN_GAME = false;
    update_show_mouse();
    call_original!(game_state);
}
// game_exit handles player-initiated end of game flow
#[skyline::hook(offset = 0x14d7ef0)]
unsafe fn game_exit(game_state: u64, arg: u64) {
    IS_IN_GAME = false;
    update_show_mouse();
    call_original!(game_state, arg);
}

pub fn install_hook() {
    skyline::install_hooks!(
        once_per_frame,

        match_load,
        game_over_declare,
        game_end,
        game_exit,
    );
}