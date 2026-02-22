# `window:set_sidebar_content(rows)`

*Since: nightly builds only*

Sets the content of the [sidebar panel](../config/sidebar.md). Typically
called from an [`update-status`](../window-events/update-status.md) handler,
following the same pattern as `window:set_right_status()`.

Passing `nil` clears the sidebar content.

## Row format

Each element of `rows` can be one of:

### Plain string

```lua
"plain text row"  -- ANSI/SGR escape sequences are supported
```

### FormatItem array

The same format used by [`wezterm.format()`](../wezterm/format.md) and
[`format-tab-title`](../window-events/format-tab-title.md):

```lua
{ { Foreground = { Color = "red" } }, { Text = "colored row" } }
```

### Full row table

```lua
{
  text = "Tab 1",          -- string OR FormatItem array
  tab_id = 3,              -- optional: left-click activates this tab
  pane_id = 42,            -- optional: left-click activates this pane
  on_click = wezterm.action_callback(function(win, pane)
    -- called when the row is left-clicked
  end),
}
```

Click priority: `on_click` > `pane_id` > `tab_id`.

## Full example

```lua
local wezterm = require 'wezterm'
local config = wezterm.config_builder()

config.sidebar = {
  enabled = true,
  position = 'left',
  width = 30,
}

wezterm.on('update-status', function(window, pane)
  local mux_win = window:mux_window()
  local tabs = mux_win:tabs_with_info()

  local rows = {}
  for _, tab_info in ipairs(tabs) do
    local is_active = tab_info.is_active
    -- Row with click-to-activate and colored text
    table.insert(rows, {
      text = {
        { Foreground = { Color = is_active and '#c0c0ff' or '#808080' } },
        { Text = (is_active and '▶ ' or '  ') .. tab_info.tab:get_title() },
      },
      tab_id = tab_info.tab:tab_id(),
    })
  end

  -- A static row with a custom click handler
  table.insert(rows, {
    text = '  + New tab',
    on_click = wezterm.action_callback(function(win, _pane)
      win:perform_action(wezterm.action.SpawnTab 'CurrentPaneDomain', _pane)
    end),
  })

  window:set_sidebar_content(rows)
end)

return config
```

## See also

* [`config.sidebar`](../config/sidebar.md) — enable the sidebar
* [`update-status`](../window-events/update-status.md) — event that drives sidebar updates
* [`wezterm.format()`](../wezterm/format.md) — FormatItem format reference
