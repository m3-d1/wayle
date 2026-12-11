---
title: window-switcher
outline: [2, 3]
---

# window-switcher

<div v-pre>

Open-window counter with a dropdown to switch between windows.

Backed by the generic `wlr-foreign-toplevel-management-unstable-v1`
Wayland protocol. Works on any wlroots-based compositor (e.g. Sway).

Distinct from `window-title`, which only displays the currently focused
window's title and has no list/switcher of its own.

The protocol carries no focus history, so the dropdown lists windows in
a stable order rather than most-recently-used.

Add it to your layout with `window-switcher`:

```toml
[[bar.layout]]
monitor = "*"
right = ["window-switcher"]
```

## General

| Field | Type | Default | Description |
|---|---|---|---|
| `icon` | string | `"ld-app-window-symbolic"` | Icon shown in the bar. |
| `label-show` | bool | `true` | Display the open-window count label next to the icon. |
| `label-max-length` | u32 | `0` | Max label characters before truncation with ellipsis. Set to 0 to disable. Has no practical effect on the count label itself, but follows the same convention as other bar-button modules. |
| `hide-when-empty` | bool | `false` | Hide the count label entirely when there are zero windows, instead of showing "0". |
| `max-title-length` | u32 | `48` | Max title length shown per row in the dropdown before truncation. Set to 0 to disable truncation. |
| `ignore-app-id` | array of string | `[]` | Windows to hide from the dropdown and count. |
| `close-command` | string | `""` | Shell command run each time the dropdown closes from a row click, Return or Escape. Empty by default. |
| `border-show` | bool | `false` | Display border around button. |
| `icon-show` | bool | `true` | Display module icon. |

::: details More about `ignore-app-id`

Glob patterns matched against the window's app-id.

:::

::: details More about `close-command`

Use it to leave a compositor binding mode that drives keyboard
cycling, for example `swaymsg mode default` on Sway.

:::

## Colors

| Field | Type | Default | Description |
|---|---|---|---|
| `border-color` | [`ColorValue`](/config/types#color-value) | `"auto"` | Border color token. |
| `icon-color` | [`ColorValue`](/config/types#color-value) | `"auto"` | Icon foreground color. Auto selects based on variant for contrast. |
| `icon-bg-color` | [`ColorValue`](/config/types#color-value) | `"auto"` | Icon container background color token. |
| `label-color` | [`ColorValue`](/config/types#color-value) | `"auto"` | Count label text color token. |
| `button-bg-color` | [`ColorValue`](/config/types#color-value) | `"bg-surface-elevated"` | Button background color token. |

::: details More about `button-bg-color`

Deliberately not `Auto` (which resolves to the same accent token as
the default `label-color`/`icon-bg-color`): an accent-on-accent
background would make the count label invisible.

:::

## Click actions

| Field | Type | Default | Description |
|---|---|---|---|
| `left-click` | [`ClickAction`](/config/types#click-action) | `"dropdown:window-switcher"` | Action on left click. Defaults to opening the window list dropdown. |
| `middle-click` | [`ClickAction`](/config/types#click-action) | `""` | Action on middle click. |
| `right-click` | [`ClickAction`](/config/types#click-action) | `""` | Action on right click. |
| `scroll-up` | [`ClickAction`](/config/types#click-action) | `""` | Action on scroll up. |
| `scroll-down` | [`ClickAction`](/config/types#click-action) | `""` | Action on scroll down. |

## Default configuration

```toml
[modules.window-switcher]
icon = "ld-app-window-symbolic"
label-show = true
label-max-length = 0
hide-when-empty = false
max-title-length = 48
ignore-app-id = []
close-command = ""
border-show = false
border-color = "auto"
icon-show = true
icon-color = "auto"
icon-bg-color = "auto"
label-color = "auto"
button-bg-color = "bg-surface-elevated"
left-click = "dropdown:window-switcher"
middle-click = ""
right-click = ""
scroll-up = ""
scroll-down = ""
```


</div>
