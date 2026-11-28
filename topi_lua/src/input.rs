use mlua::prelude::*;
use topi_core::InputContext;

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
}
