use mlua::prelude::*;
use topi_core::toolkit::rand::{random, randrange};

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

    Ok(export)
}
