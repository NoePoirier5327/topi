pub mod color;
pub mod rect;

use mlua::prelude::*;
use color::LuaColor;
use rect::LuaRect;

/// Exporte les types préfabriqués de topi vers lua.
pub fn export_types_lua(lua: &Lua) -> LuaResult<LuaTable> {
    let types_export = lua.create_table()?;

    let color_export = LuaColor::export_lua(lua)?;
    let rect_export = LuaRect::export_lua(lua)?;

    types_export.set("Color", color_export)?;
    types_export.set("Rect", rect_export)?;

    Ok(types_export)
}
