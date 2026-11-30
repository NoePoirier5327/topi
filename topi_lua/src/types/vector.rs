use mlua::prelude::*;
use topi_core::types::vector::Vector2D;

/// Wrapper sur le type Vector2D pour l'exporter vers lua.
pub struct LuaVector2D(Vector2D);

impl LuaVector2D {
    /// Construit un nouveau vecteur à partir des paramètres de `Vector2D`.
    #[inline]
    pub fn new(x: f64, y: f64) -> Self {
        Self(Vector2D::new(x, y))
    }

    /// Exporte le type courant vers lua.
    pub fn export_lua(lua: &Lua) -> LuaResult<LuaTable> {
        let export = lua.create_table()?;

        export.set(
            "new",
            lua.create_function(|_, (x, y): (f64, f64)| {
                Ok(Self::new(x, y))
            })?
        )?;

        Ok(export)
    }

    /// Construit un nouveau wrapper à partir d'une instance de `Vector2D`.
    #[inline]
    pub fn from(v: Vector2D) -> Self {
        Self(v)
    }

    /// Renvoie le type wrappée dans l'instance courante
    #[inline]
    pub fn as_topi_format(&self) -> Vector2D {
        self.0
    }
}

/// Interface vers lua.
impl LuaUserData for LuaVector2D {
    fn add_methods<M: LuaUserDataMethods<Self>>(methods: &mut M) {
        methods.add_method("magnitude", |_, this, _: ()| { Ok(this.0.magnitude()) });

        methods.add_meta_method("__add", |_, this, v: LuaAnyUserData| {
            let v = v.borrow::<LuaVector2D>()?;
            Ok(LuaVector2D::from(this.as_topi_format() + v.as_topi_format()))
        });

        methods.add_meta_method("__sub", |_, this, v: LuaAnyUserData| {
            let v = v.borrow::<LuaVector2D>()?;
            Ok(LuaVector2D::from(this.as_topi_format() - v.as_topi_format()))
        });

        methods.add_meta_method("__mul", |_, this, scal: f64| {
            Ok(LuaVector2D::from(this.as_topi_format() * scal))
        });

        methods.add_meta_method("__tostring", |_, this, _: ()| {
            Ok(format!("Vector2D ({},{})", this.0.get_x(), this.0.get_y()))
        });
    }

    fn add_fields<F: LuaUserDataFields<Self>>(fields: &mut F) {
        fields.add_field_method_get("x", |_, this| Ok(this.0.get_x()));
        fields.add_field_method_get("y", |_, this| Ok(this.0.get_y()));
        fields.add_field_method_set("x", |_, this, x: f64| { this.0.set_x(x); Ok(()) });
        fields.add_field_method_set("y", |_, this, y: f64| { this.0.set_y(y); Ok(()) });
    }
}
