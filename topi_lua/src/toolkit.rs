mod time;

use mlua::prelude::*;
use topi_core::toolkit::rand::{random, randrange};
use topi_core::toolkit::dist::dist_2d;

/// Exporte les fonctions du toolkit de topi vers lua.
pub fn export_lua(lua: &Lua) -> LuaResult<LuaTable> {
    let export = lua.create_table()?;

    export.set(
        "random",
        lua.create_function(|_, _: ()| {
            Ok(random())
        })?
    )?;

    export.set(
        "numberRandrange",
        lua.create_function(|_, (a, b): (f64, f64)| {
            Ok(randrange(a..=b))
        })?
    )?;

    export.set(
        "integerRandrange",
        lua.create_function(|_, (a, b): (i32, i32)| {
            Ok(randrange(a..=b))
        })?
    )?;

    export.set(
        "dist2d",
        lua.create_function(|_, (x1, x2, y1, y2): (f64, f64, f64, f64)| {
            Ok(dist_2d(x1, x2, y1, y2))
        })?
    )?;

    let time_export = time::export_lua(lua)?;
    export.set("time", time_export)?;

    Ok(export)
}
