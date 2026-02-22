use crate::tabbar::parse_status_text;
use config::keyassignment::KeyAssignment;
use mux::pane::PaneId;
use mux::tab::TabId;
use termwiz::cell::CellAttributes;
use termwiz_funcs::{format_as_escapes, FormatItem};
use wezterm_term::Line;
use mlua::FromLua;

/// Lua-provided text for a sidebar row: either a plain string or a FormatItem array
pub enum LuaSidebarText {
    Plain(String),
    Formatted(Vec<FormatItem>),
}

/// A single row as parsed from Lua (before pixel layout)
pub struct LuaSidebarRow {
    pub text: LuaSidebarText,
    pub tab_id: Option<TabId>,
    pub pane_id: Option<PaneId>,
    pub on_click: Option<KeyAssignment>,
}

/// Information about a single rendered row in the sidebar
#[derive(Clone, Debug, PartialEq)]
pub struct SidebarRow {
    /// If Some, clicking this row activates that tab (lower priority than pane_id/on_click)
    pub tab_id: Option<TabId>,
    /// If Some, clicking this row activates that pane (lower priority than on_click)
    pub pane_id: Option<PaneId>,
    /// If Some, clicking this row fires this KeyAssignment (highest click priority)
    pub on_click: Option<KeyAssignment>,
    /// Pixel y position of this row
    pub y: usize,
    /// Pixel height of this row (= cell_height)
    pub height: usize,
}

/// Pre-rendered sidebar state
#[derive(Clone, Debug, Default)]
pub struct SidebarState {
    /// One Line per row of the sidebar
    pub rows: Vec<Line>,
    /// Semantic info (tab_id, position) per row
    pub row_map: Vec<SidebarRow>,
}

impl SidebarState {
    /// Build a SidebarState from parsed Lua rows.
    pub fn build(lua_rows: Vec<LuaSidebarRow>, cell_height: usize) -> SidebarState {
        let mut rows = vec![];
        let mut row_map = vec![];

        for (idx, lua_row) in lua_rows.into_iter().enumerate() {
            let line = match lua_row.text {
                LuaSidebarText::Plain(s) => {
                    parse_status_text(&s, CellAttributes::default())
                }
                LuaSidebarText::Formatted(items) => {
                    match format_as_escapes(items) {
                        Ok(esc) => parse_status_text(&esc, CellAttributes::default()),
                        Err(err) => {
                            log::warn!("set_sidebar_content: format error: {}", err);
                            parse_status_text("", CellAttributes::default())
                        }
                    }
                }
            };
            let y = idx * cell_height;
            row_map.push(SidebarRow {
                tab_id: lua_row.tab_id,
                pane_id: lua_row.pane_id,
                on_click: lua_row.on_click,
                y,
                height: cell_height,
            });
            rows.push(line);
        }

        SidebarState { rows, row_map }
    }
}

/// Parse a single mlua::Value as a LuaSidebarRow.
pub fn parse_lua_sidebar_row<'lua>(
    lua: &'lua mlua::Lua,
    val: mlua::Value<'lua>,
) -> mlua::Result<LuaSidebarRow> {
    match &val {
        mlua::Value::String(s) => Ok(LuaSidebarRow {
            text: LuaSidebarText::Plain(s.to_str()?.to_string()),
            tab_id: None,
            pane_id: None,
            on_click: None,
        }),
        mlua::Value::Table(t) => {
            // Check if it's a row table (has "text" key) or a FormatItem array (has numeric keys)
            let has_text_key = t.contains_key("text")?;
            if has_text_key {
                // Full row table: { text = ..., tab_id = ..., pane_id = ..., on_click = ... }
                let text_val: mlua::Value = t.get("text")?;
                let text = parse_row_text(lua, text_val)?;
                let tab_id: Option<TabId> = t.get("tab_id")?;
                let pane_id: Option<PaneId> = t.get("pane_id")?;
                let on_click: Option<KeyAssignment> = match t.get("on_click")? {
                    mlua::Value::Nil => None,
                    v => Some(KeyAssignment::from_lua(v, lua)?),
                };
                Ok(LuaSidebarRow {
                    text,
                    tab_id,
                    pane_id,
                    on_click,
                })
            } else {
                // FormatItem array
                let items = <Vec<FormatItem>>::from_lua(val, lua)?;
                Ok(LuaSidebarRow {
                    text: LuaSidebarText::Formatted(items),
                    tab_id: None,
                    pane_id: None,
                    on_click: None,
                })
            }
        }
        _ => {
            let s = String::from_lua(val, lua)?;
            Ok(LuaSidebarRow {
                text: LuaSidebarText::Plain(s),
                tab_id: None,
                pane_id: None,
                on_click: None,
            })
        }
    }
}

fn parse_row_text<'lua>(
    lua: &'lua mlua::Lua,
    val: mlua::Value<'lua>,
) -> mlua::Result<LuaSidebarText> {
    match &val {
        mlua::Value::String(s) => Ok(LuaSidebarText::Plain(s.to_str()?.to_string())),
        mlua::Value::Table(_) => {
            let items = <Vec<FormatItem>>::from_lua(val, lua)?;
            Ok(LuaSidebarText::Formatted(items))
        }
        _ => {
            let s = String::from_lua(val, lua)?;
            Ok(LuaSidebarText::Plain(s))
        }
    }
}
