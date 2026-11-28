use mlua::prelude::*;
use topi_core::types::rect::Rect;

/// Wrapper pour l'export vers lua sur le type Rect de l'api rust.
pub struct LuaRect(Rect);

impl LuaRect {
    /// Construit une nouvelle instance de Rect wrappée sur lua.
    pub fn new(x: i32, y: i32, w: u32, h: u32) -> Self {
        Self(Rect::new(x, y, w, h))
    }

    /// Exporte le type courant vers lua.
    pub fn export_lua(lua: &Lua) -> LuaResult<LuaTable> {
        let rect_export = lua.create_table()?;
        rect_export.set(
            "new",
            lua.create_function(|_, (x, y, w, h): (i32, i32, u32, u32)| {
                Ok(LuaRect::new(x, y, w, h))
            })?
        )?;
        Ok(rect_export)
    }

    /// Renvoie la valeur wrappée dans l'instance courante.
    pub fn as_topi_format(&self) -> Rect {
        self.0
    }
}

impl LuaUserData for LuaRect {
    fn add_fields<F: LuaUserDataFields<Self>>(fields: &mut F) {
        fields.add_field_method_get("x", |_, this| Ok(this.0.x));
        fields.add_field_method_get("y", |_, this| Ok(this.0.y));
        fields.add_field_method_get("w", |_, this| Ok(this.0.w));
        fields.add_field_method_get("h", |_, this| Ok(this.0.h));

        fields.add_field_method_set("x", |_, this, x: i32| { this.0.x = x; Ok(()) });
        fields.add_field_method_set("y", |_, this, y: i32| { this.0.y = y; Ok(()) });
        fields.add_field_method_set("w", |_, this, w: u32| { this.0.w = w as i32; Ok(()) });
        fields.add_field_method_set("h", |_, this, h: u32| { this.0.h = h as i32; Ok(()) });
    }
}
