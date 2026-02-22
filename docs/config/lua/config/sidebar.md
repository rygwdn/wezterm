---
tags:
  - appearance
  - sidebar
---
# `sidebar`

Configures an optional vertical sidebar panel displayed at the left or right
edge of the window, independently of the tab bar.

The sidebar content is provided by calling
[`window:set_sidebar_content()`](../window/set_sidebar_content.md) from inside
an [`update-status`](../window-events/update-status.md) handler. If no content
has been set, the sidebar is blank.

The sidebar and the tab bar are independent — both can coexist at the same
time with no conflict.

## Fields

| Field | Type | Default | Description |
|---|---|---|---|
| `enabled` | boolean | `false` | Show the sidebar |
| `position` | `"left"` or `"right"` | `"left"` | Which edge to place the sidebar on |
| `width` | number | `30` | Width of the sidebar in terminal cells |

## Example

```lua
local wezterm = require 'wezterm'
local config = wezterm.config_builder()

config.sidebar = {
  enabled = true,
  position = 'left',
  width = 30,
}

return config
```

## Custom content via `update-status`

Use the [`update-status`](../window-events/update-status.md) event and call
[`window:set_sidebar_content()`](../window/set_sidebar_content.md) to control
what appears in the sidebar. This fires on tab/pane changes, focus changes, and
periodic status updates — the same triggers as `set_right_status`.

```lua
wezterm.on('update-status', function(window, pane)
  local mux_win = window:mux_window()
  local tabs = mux_win:tabs_with_info()

  local rows = {}
  for _, tab_info in ipairs(tabs) do
    local is_active = tab_info.is_active
    table.insert(rows, {
      text = {
        { Foreground = { Color = is_active and '#ffffff' or '#888888' } },
        { Text = (is_active and '▶ ' or '  ') .. tab_info.tab:get_title() },
      },
      tab_id = tab_info.tab:tab_id(),
    })
  end

  window:set_sidebar_content(rows)
end)
```

## Right-side sidebar

```lua
config.sidebar = {
  enabled = true,
  position = 'right',
  width = 25,
}
```

## See also

* [`window:set_sidebar_content()`](../window/set_sidebar_content.md) — set sidebar content
* [`update-status`](../window-events/update-status.md) — event that drives sidebar updates
* [`enable_tab_bar`](enable_tab_bar.md) — the tab bar is separate from the sidebar
