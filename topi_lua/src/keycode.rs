use topi_core::keycode::*;
use mlua::prelude::*;

/// Exporte les Keycodes de topi vers lua.
pub fn export_lua(lua: &Lua) -> LuaResult<LuaTable> {
    let keycode_export = lua.create_table()?;

    keycode_export.set("KEY_RETURN", KEY_RETURN)?;
    keycode_export.set("KEY_ESCAPE", KEY_ESCAPE)?;
    keycode_export.set("KEY_BACKSPACE", KEY_BACKSPACE)?;
    keycode_export.set("KEY_TAB", KEY_TAB)?;
    keycode_export.set("KEY_RSHIFT", KEY_RSHIFT)?;
    keycode_export.set("KEY_LSHIFT", KEY_LSHIFT)?;
    keycode_export.set("KEY_CAPSLOCK", KEY_CAPSLOCK)?;
    keycode_export.set("KEY_SPACE", KEY_SPACE)?;
    keycode_export.set("KEY_RCTRL", KEY_RCTRL)?;
    keycode_export.set("KEY_LCTRL", KEY_LCTRL)?;

    keycode_export.set("KEY_EXCLAM", KEY_EXCLAM)?;
    keycode_export.set("KEY_AT", KEY_AT)?;
    keycode_export.set("KEY_HASH", KEY_HASH)?;
    keycode_export.set("KEY_DOLLAR", KEY_DOLLAR)?;
    keycode_export.set("KEY_PERCENT", KEY_PERCENT)?;
    keycode_export.set("KEY_CARET", KEY_CARET)?;
    keycode_export.set("KEY_AMPERSAND", KEY_AMPERSAND)?;
    keycode_export.set("KEY_ASTERISK", KEY_ASTERISK)?;
    keycode_export.set("KEY_RPAREN", KEY_RPAREN)?;
    keycode_export.set("KEY_LPAREN", KEY_LPAREN)?;
    keycode_export.set("KEY_MINUS", KEY_MINUS)?;
    keycode_export.set("KEY_UNDERSCORE", KEY_UNDERSCORE)?;
    keycode_export.set("KEY_PLUS", KEY_PLUS)?;
    keycode_export.set("KEY_EQUAL", KEY_EQUAL)?;
    keycode_export.set("KEY_RBRACKET", KEY_RBRACKET)?;
    keycode_export.set("KEY_LBRACKET", KEY_LBRACKET)?;
    keycode_export.set("KEY_SEMICOLON", KEY_SEMICOLON)?;
    keycode_export.set("KEY_COLON", KEY_COLON)?;
    keycode_export.set("KEY_SINGLEQUOTE", KEY_SINGLEQUOTE)?;
    keycode_export.set("KEY_DOUBLEQUOTE", KEY_DOUBLEQUOTE)?;
    keycode_export.set("KEY_BACKQUOTE", KEY_BACKQUOTE)?;
    keycode_export.set("KEY_COMMA", KEY_COMMA)?;
    keycode_export.set("KEY_DOT", KEY_DOT)?;
    keycode_export.set("KEY_SLASH", KEY_SLASH)?;
    keycode_export.set("KEY_BACKSLASH", KEY_BACKSLASH)?;
    keycode_export.set("KEY_LESS", KEY_LESS)?;
    keycode_export.set("KEY_GREATER", KEY_GREATER)?;
    keycode_export.set("KEY_QUESTION", KEY_QUESTION)?;

    keycode_export.set("KEY_0", KEY_0)?;
    keycode_export.set("KEY_1", KEY_1)?;
    keycode_export.set("KEY_2", KEY_2)?;
    keycode_export.set("KEY_3", KEY_3)?;
    keycode_export.set("KEY_4", KEY_4)?;
    keycode_export.set("KEY_5", KEY_5)?;
    keycode_export.set("KEY_6", KEY_6)?;
    keycode_export.set("KEY_7", KEY_7)?;
    keycode_export.set("KEY_8", KEY_8)?;
    keycode_export.set("KEY_9", KEY_9)?;

    keycode_export.set("KEY_A", KEY_A)?;
    keycode_export.set("KEY_B", KEY_B)?;
    keycode_export.set("KEY_C", KEY_C)?;
    keycode_export.set("KEY_D", KEY_D)?;
    keycode_export.set("KEY_E", KEY_E)?;
    keycode_export.set("KEY_F", KEY_F)?;
    keycode_export.set("KEY_G", KEY_G)?;
    keycode_export.set("KEY_H", KEY_H)?;
    keycode_export.set("KEY_I", KEY_I)?;
    keycode_export.set("KEY_J", KEY_J)?;
    keycode_export.set("KEY_K", KEY_K)?;
    keycode_export.set("KEY_L", KEY_L)?;
    keycode_export.set("KEY_M", KEY_M)?;
    keycode_export.set("KEY_N", KEY_N)?;
    keycode_export.set("KEY_O", KEY_O)?;
    keycode_export.set("KEY_P", KEY_P)?;
    keycode_export.set("KEY_Q", KEY_Q)?;
    keycode_export.set("KEY_R", KEY_R)?;
    keycode_export.set("KEY_S", KEY_S)?;
    keycode_export.set("KEY_T", KEY_T)?;
    keycode_export.set("KEY_U", KEY_U)?;
    keycode_export.set("KEY_V", KEY_V)?;
    keycode_export.set("KEY_W", KEY_W)?;
    keycode_export.set("KEY_X", KEY_X)?;
    keycode_export.set("KEY_Y", KEY_Y)?;
    keycode_export.set("KEY_Z", KEY_Z)?;

    keycode_export.set("KEY_UP", KEY_UP)?;
    keycode_export.set("KEY_DOWN", KEY_DOWN)?;
    keycode_export.set("KEY_RIGHT", KEY_LEFT)?;
    keycode_export.set("KEY_LEFT", KEY_RIGHT)?;

    Ok(keycode_export)
}
