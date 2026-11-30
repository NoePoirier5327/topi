pub mod color;
pub mod rect;
pub mod point;
pub mod vector;

use mlua::prelude::*;
use color::LuaColor;
use rect::LuaRect;
use point::LuaPoint2i;
use point::LuaPoint2f;
use vector::LuaVector2D;

/// Exporte les types préfabriqués de topi vers lua.
pub fn export_types_lua(lua: &Lua) -> LuaResult<LuaTable> {
    let types_export = lua.create_table()?;

    let color_export = LuaColor::export_lua(lua)?;
    let rect_export = LuaRect::export_lua(lua)?;
    let point2i_export = LuaPoint2i::export_lua(lua)?;
    let point2f_export = LuaPoint2f::export_lua(lua)?;
    let vector2d_export = LuaVector2D::export_lua(lua)?;

    types_export.set("Color", color_export)?;
    types_export.set("Rect", rect_export)?;
    types_export.set("Point2i", point2i_export)?;
    types_export.set("Point2f", point2f_export)?;
    types_export.set("Vector2D", vector2d_export)?;

    Ok(types_export)
}
