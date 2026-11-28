use mlua::prelude::*;
use topi_core::types::color::*;

// Couleurs préfabriquées.
pub const LUA_WHITE: LuaColor = LuaColor(WHITE);
pub const LUA_BLACK: LuaColor = LuaColor(BLACK);
pub const LUA_RED: LuaColor = LuaColor(RED);
pub const LUA_GREEN: LuaColor = LuaColor(GREEN);
pub const LUA_BLUE: LuaColor = LuaColor(BLUE);
pub const LUA_ORANGE: LuaColor = LuaColor(ORANGE);
pub const LUA_YELLOW: LuaColor = LuaColor(YELLOW);
pub const LUA_CYAN: LuaColor = LuaColor(CYAN);
pub const LUA_PINK: LuaColor = LuaColor(PINK);
pub const LUA_TRANSPARENT: LuaColor = LuaColor(TRANSPARENT);

/// Wrapper pour les couleurs de topi vers lua.
pub struct LuaColor(Color);

impl LuaColor {
    /// Construit une nouvelle couleur et la renvoie.
    pub fn new(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self(Color::RGBA(r, g, b, a))
    }

    /// Exporte le type courant vers lua.
    pub fn export_lua(lua: &Lua) -> LuaResult<LuaTable> {
        let color_export = lua.create_table()?;

        color_export.set(
            "new",
            lua.create_function(|_, (r, g, b, a): (u8, u8, u8, Option<u8>)| {
                Ok(LuaColor::new(r, g, b, a.unwrap_or(255)))
            })?
        )?;

        color_export.set("WHITE", lua.create_userdata(LUA_WHITE)?)?;
        color_export.set("BLACK", lua.create_userdata(LUA_BLACK)?)?;
        color_export.set("RED", lua.create_userdata(LUA_RED)?)?;
        color_export.set("GREEN", lua.create_userdata(LUA_GREEN)?)?;
        color_export.set("BLUE", lua.create_userdata(LUA_BLUE)?)?;
        color_export.set("ORANGE", lua.create_userdata(LUA_ORANGE)?)?;
        color_export.set("YELLOW", lua.create_userdata(LUA_YELLOW)?)?;
        color_export.set("CYAN", lua.create_userdata(LUA_CYAN)?)?;
        color_export.set("PINK", lua.create_userdata(LUA_PINK)?)?;
        color_export.set("TRANSPARENT", lua.create_userdata(LUA_TRANSPARENT)?)?;

        Ok(color_export)
    }

    /// Renvoie la valeur au format topi wrappée dans l'instance courante.
    pub fn as_topi_format(&self) -> Color {
        self.0
    }
}

impl LuaUserData for LuaColor {
    fn add_fields<F: LuaUserDataFields<Self>>(fields: &mut F) {
        fields.add_field_method_get("r", |_, this| Ok(this.0.r));
        fields.add_field_method_get("g", |_, this| Ok(this.0.g));
        fields.add_field_method_get("b", |_, this| Ok(this.0.b));
        fields.add_field_method_get("a", |_, this| Ok(this.0.a));

        fields.add_field_method_set("r", |_, this, r: u8| { this.0.r = r; Ok(()) });
        fields.add_field_method_set("g", |_, this, g: u8| { this.0.g = g; Ok(()) });
        fields.add_field_method_set("b", |_, this, b: u8| { this.0.b = b; Ok(()) });
        fields.add_field_method_set("a", |_, this, a: u8| { this.0.a = a; Ok(()) });
    }
}
