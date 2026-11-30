use mlua::prelude::*;
use topi_core::types::point::{Point2i, Point2f};

/// Wrapper sur le type Point2f.
pub struct LuaPoint2f(Point2f);

impl LuaPoint2f {
    /// Construit une nouvelle instance du wrapper Point2f pour lua.
    #[inline]
    pub fn new(x: f64, y: f64) -> Self {
        Self(Point2f::new(x, y))
    }

    /// Exporte le type courant vers lua.
    pub fn export_lua(lua: &Lua) -> LuaResult<LuaTable> {
        let point_export = lua.create_table()?;

        point_export.set(
            "new",
            lua.create_function(|_, (x, y): (f64, f64)| {
                Ok(Self::new(x, y))
            })?
        )?;

        Ok(point_export)
    }

    /// Renvoie la valeur wrappée dans l'instance courante.
    #[inline]
    pub fn as_topi_format(&self) -> Point2f {
        self.0
    }
}

/// Interface vers lua.
impl LuaUserData for LuaPoint2f {
    fn add_methods<M: LuaUserDataMethods<Self>>(methods: &mut M) {
        methods.add_method("dist", |_, this, point: LuaAnyUserData| {
            let point = point.borrow::<LuaPoint2f>()?;
            Ok(Point2f::dist(&this.as_topi_format(), &point.as_topi_format()))
        });

        methods.add_meta_method("__tostring", |_, this, _: ()| {
            let to_disp = format!("Point2F ({},{})", this.0.get_x(), this.0.get_y());
            Ok(to_disp)
        });
    }

    fn add_fields<F: LuaUserDataFields<Self>>(fields: &mut F) {
        fields.add_field_method_get("x", |_, this| Ok(this.0.get_x()));
        fields.add_field_method_get("y", |_, this| Ok(this.0.get_y()));
        fields.add_field_method_set("x", |_, this, x: f64| { this.0.set_x(x); Ok(()) });
        fields.add_field_method_set("y", |_, this, y: f64| { this.0.set_y(y); Ok(()) });
    }
}

/// Wrapper sur le type Point2i.
pub struct LuaPoint2i(Point2i);

impl LuaPoint2i {
    /// Construit une nouvelle instance du wrapper Point2i pour lua.
    #[inline]
    pub fn new(x: i32, y: i32) -> Self {
        Self(Point2i::new(x, y))
    }

    /// Construit une instance du wrapper à partir d'un Point2i.
    #[inline]
    pub fn from(point: Point2i) -> Self {
        Self(point)
    }

    /// Exporte le type courant vers lua.
    pub fn export_lua(lua: &Lua) -> LuaResult<LuaTable> {
        let point_export = lua.create_table()?;

        point_export.set(
            "new",
            lua.create_function(|_, (x, y): (i32, i32)| {
                Ok(Self::new(x, y))
            })?
        )?;

        Ok(point_export)
    }

    /// Renvoie la valeur wrappée dans l'instance courante.
    #[inline]
    pub fn as_topi_format(&self) -> Point2i {
        self.0
    }
}

/// Interface vers lua.
impl LuaUserData for LuaPoint2i {
    fn add_methods<M: LuaUserDataMethods<Self>>(methods: &mut M) {
        methods.add_method("dist", |_, this, point: LuaAnyUserData| {
            let point = point.borrow::<LuaPoint2i>()?;
            Ok(Point2i::dist(&this.as_topi_format(), &point.as_topi_format()))
        });

        methods.add_meta_method("__tostring", |_, this, _: ()| {
            let to_disp = format!("Point2I ({},{})", this.0.get_x(), this.0.get_y());
            Ok(to_disp)
        });
    }

    fn add_fields<F: LuaUserDataFields<Self>>(fields: &mut F) {
        fields.add_field_method_get("x", |_, this| Ok(this.0.get_x()));
        fields.add_field_method_get("y", |_, this| Ok(this.0.get_y()));
        fields.add_field_method_set("x", |_, this, x: i32| { this.0.set_x(x); Ok(()) });
        fields.add_field_method_set("y", |_, this, y: i32| { this.0.set_y(y); Ok(()) });
    }
}
