use mlua::prelude::*;
use topi_core::toolkit::time::*;

/// Exporte les types et fonctions de topi liées au temps.
pub fn export_lua(lua: &Lua) -> LuaResult<LuaTable> {
    let export = lua.create_table()?;
    let timer_export = LuaTimer::export_lua(lua)?;
    let chronometer_export = LuaChronometer::export_lua(lua)?;

    export.set("Timer", timer_export)?;

    export.set("Chronometer", chronometer_export)?;

    export.set(
        "nowAsMilliseconds",
        lua.create_function(|_, _: ()| {
            Ok(now_as_milliseconds())
        })?
    )?;

    Ok(export)
}

/// Wrapper sur le type de timer de topi.
pub struct LuaTimer(Timer);

impl LuaTimer {
    /// Wrapper sur le constructeur du timer de topi, renvoie un timer wrappé dans ce type.
    #[inline]
    pub fn new(milliseconds_to_wait: u64) -> Self {
        Self(Timer::new(milliseconds_to_wait))
    }

    /// Construit un nouveau wrapper sur l'instance de timer en paramètre.
    #[inline]
    pub fn from(timer: Timer) -> Self {
        Self(timer)
    }

    /// Exporte le type courant vers lua.
    pub fn export_lua(lua: &Lua) -> LuaResult<LuaTable> {
        let export = lua.create_table()?;
        export.set(
            "new",
            lua.create_function(|_, milliseconds: u64| {
                Ok(Self::new(milliseconds))
            })?
        )?;
        Ok(export)
    }

    /// Renvoie la valeur stockée dans le wrapper courant.
    #[inline]
    pub fn as_topi_format(&self) -> Timer {
        self.0
    }
}

impl LuaUserData for LuaTimer {
    fn add_methods<M: LuaUserDataMethods<Self>>(methods: &mut M) {
        methods.add_method("getMillisecondsToWait", |_, this, _: ()| Ok(this.0.get_milliseconds_to_wait()));

        methods.add_method_mut("setMillisecondsToWait", |_, this, milliseconds: u64| {
            this.0.set_milliseconds_to_wait(milliseconds);
            Ok(())
        });

        methods.add_method("getElapsedMilliseconds", |_, this, _: ()| Ok(this.0.get_elapsed_milliseconds()));
        methods.add_method("finished", |_, this, _: ()| Ok(this.0.finished()));

        methods.add_method_mut("restart", |_, this, _: ()| {
            this.0.restart();
            Ok(())
        });

        methods.add_method("wait", |_, this, _:()| {
            this.0.wait();
            Ok(())
        });
    }
}

/// Wrapper sur le type de chronometer de topi.
pub struct LuaChronometer(Chronometer);

impl LuaChronometer {
    /// Wrapper sur le constructeur du chronomètre de topi, renvoie un chronomètre wrappé dans ce type.
    #[inline]
    pub fn new() -> Self {
        Self(Chronometer::new())
    }

    /// Construit un nouveau wrapper sur l'instance du chronomètre en paramètre.
    #[inline]
    pub fn from(chronometer: Chronometer) -> Self {
        Self(chronometer)
    }

    /// Exporte le type courant vers lua.
    pub fn export_lua(lua: &Lua) -> LuaResult<LuaTable> {
        let export = lua.create_table()?;
        export.set(
            "new",
            lua.create_function(|_, _: ()| {
                Ok(Self::new())
            })?
        )?;
        Ok(export)
    }

    /// Renvoie la valeur stockée dans le wrapper courant.
    #[inline]
    pub fn as_topi_format(&self) -> Chronometer {
        self.0
    }
}

impl LuaUserData for LuaChronometer {
    fn add_methods<M: LuaUserDataMethods<Self>>(methods: &mut M) {
        methods.add_method("getElapsedMilliseconds", |_, this, _: ()| Ok(this.0.get_elapsed_milliseconds()));

        methods.add_method_mut("restart", |_, this, _: ()| {
            this.0.restart();
            Ok(())
        });
    }
}

