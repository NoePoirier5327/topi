mod input;
mod render;
mod types;

use input::LuaInputContext;
use render::LuaRenderContext;

use mlua::prelude::*;
use topi_core::{App, AppContext, AppLogic, RenderContext};

use crate::types::color::*;

/// Point d'entré vers le module lua.
#[mlua::lua_module]
fn topi(lua: &Lua) -> LuaResult<LuaTable> {
    // Table d'accès global à l'export global.
    let exports = lua.create_table()?;

    // Tables contenants les points d'accès vers les composantes de topi.
    let app_export = lua.create_table()?;
    let types_export = lua.create_table()?;
    let color_export = lua.create_table()?;
    let rect_export = lua.create_table()?;

    app_export.set(
        "new",
        lua.create_function(|lua, (title, width, height, table): (String, u32, u32, LuaTable)| {
            let logic = LuaAppLogic::new(lua, table)?;
            let app = App::new(&title, width, height, logic);
            Ok(LuaApp(app))
        })?
    )?;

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

    rect_export.set(
        "new",
        lua.create_function(|_, (x, y, w, h): (i32, i32, u32, u32)| {
            Ok(types::rect::LuaRect::new(x, y, w, h))
        })?
    )?;

    // Accès dans l'export global.
    types_export.set("Color", color_export)?;
    types_export.set("Rect", rect_export)?;

    exports.set("App", app_export)?;
    exports.set("types", types_export)?;

    // Renvoie de l'export lua.
    Ok(exports)
}

/// Version lua du App de topi_core.
struct LuaApp(App);

/// Interface d'accès générique à lua pour l'app.
impl LuaUserData for LuaApp {
    fn add_methods<M: LuaUserDataMethods<Self>>(methods: &mut M) {
        // Accès à la méthode de lancement de l'application.
        methods.add_method_mut("run", |_, this, _: ()| {
            this.0.run();
            Ok(())
        });
    }
}

/// Interface vers l'instance de la logique du jeu sous-jacente à l'App.
struct LuaAppLogic {
    lua: Lua,
    table: LuaTable,
    update_func: LuaFunction,
    display_func: LuaFunction
}

impl LuaAppLogic {
    /// Construit un nouvel à une logique de jeu pour App.
    /// L'accès se fait sous forme de ciblage de fonctions de table lua.
    ///
    /// # Arguments
    /// * `lua` référence vers l'instance lua courante.
    /// * `table` table lua contenant la logique.
    ///
    /// # Return
    /// Instance vers la logique de jeu compatible avec lua.
    fn new(lua: &Lua, table: LuaTable) -> LuaResult<Self> {
        let update_func = table.get("update")?;
        let display_func = table.get("display")?;

        Ok(Self {
            lua: lua.clone(),
            table,
            update_func,
            display_func,
        })
    }
}

/// Interface générique vers la logique topi.
impl AppLogic for LuaAppLogic {
    fn update(&mut self, dt: f64, ctxt: &mut AppContext) {
        // Exécution de la fonction lua.
        let result = self.lua.scope(|scope| {
            let input_wrapper = scope.create_userdata(LuaAppContext(ctxt))?;
            self.update_func.call::<()>((self.table.clone(), dt, input_wrapper))
        });

        // Traitement de l'erreur.
        if let Err(e) = result {
            eprintln!("Lua update wrapper got an error : {e}");
        }
    }

    fn display(&self, renderer: &mut RenderContext) {
        // Execution de la fonction lua.
        let result = self.lua.scope(|scope| {
            let render_wrapper = scope.create_userdata(LuaRenderContext::new(renderer))?;
            self.display_func.call::<()>((self.table.clone(), render_wrapper))
        });

        // Traitement de l'erreur.
        if let Err(e) = result {
            eprintln!("Lua render wrapper got an error : {e}");
        }
    }
}

/// Interface vers le contexte d'exécution d'une `App`.
struct LuaAppContext<'a>(&'a mut AppContext);

impl<'a> LuaUserData for LuaAppContext<'a> {
    fn add_fields<F: LuaUserDataFields<Self>>(fields: &mut F) {
        fields.add_field_method_get("input", |_, this| Ok(LuaInputContext::new(this.0.input.clone())));
    }
}
