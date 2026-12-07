use mlua::prelude::*;
use topi_core::InputContext;
use crate::types::point::LuaPoint2i;

/// Wrapper lua pour le InputContext de topi.
pub struct LuaInputContext(InputContext);

impl LuaInputContext {
    /// Construit un wrapper sur le input_context en paramètre et le renvoie.
    #[inline]
    pub fn new(input_context: InputContext) -> Self {
        Self(input_context)
    }
}

/// Interface vers lua.
impl LuaUserData for LuaInputContext {
    fn add_methods<M: LuaUserDataMethods<Self>>(methods: &mut M) {
        methods.add_method("isKeyHeld", |_, this, key: u32| {
            Ok(this.0.borrow().is_key_held(key))
        });

        methods.add_method("isKeyPressed", |_, this, key: u32| {
            Ok(this.0.borrow().is_key_pressed(key))
        });

        methods.add_method("isAnyKeyHeld", |_, this, _: ()| {
            Ok(this.0.borrow().is_any_key_held())
        });

        methods.add_method("isAnyKeyPressed", |_, this, _: ()| {
            Ok(this.0.borrow().is_any_key_pressed())
        });

        methods.add_method("getLastKbInput", |_, this, _: ()| {
            Ok(this.0.borrow().get_last_kb_input())
        });

        methods.add_method("getMousePos", |_, this, _: ()| {
            Ok(LuaPoint2i::from(this.0.borrow().get_mouse_pos()))
        });

        methods.add_method("isAnyMouseButtonClicked", |_, this, _: ()| {
            Ok(this.0.borrow().is_any_mouse_button_clicked())
        });

        methods.add_method("isLeftMouseButtonClicked", |_, this, _: ()| {
            Ok(this.0.borrow().is_left_mouse_button_clicked())
        });

        methods.add_method("isRightMouseButtonClicked", |_, this, _: ()| {
            Ok(this.0.borrow().is_right_mouse_button_clicked())
        });

        methods.add_method("isAnyMouseButtonHeld", |_, this, _: ()| {
            Ok(this.0.borrow().is_any_mouse_button_held())
        });

        methods.add_method("isLeftMouseButtonHeld", |_, this, _: ()| {
            Ok(this.0.borrow().is_left_mouse_button_held())
        });

        methods.add_method("isRightMouseButtonHeld", |_, this, _: ()| {
            Ok(this.0.borrow().is_right_mouse_button_held())
        });

        methods.add_method("isLeftMouseButtonReleased", |_, this, _: ()| {
            Ok(this.0.borrow().is_left_mouse_button_released())
        });

        methods.add_method("isRightMouseButtonReleased", |_, this, _: ()| {
            Ok(this.0.borrow().is_right_mouse_button_released())
        });

        methods.add_method("isAnyMouseButtonReleased", |_, this, _: ()| {
            Ok(this.0.borrow().is_any_mouse_button_released())
        });
    }
}
