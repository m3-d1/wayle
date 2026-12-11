---
title: ext-workspaces
outline: [2, 3]
---

# ext-workspaces

<div v-pre>

Workspace indicators for any compositor with `ext-workspace-v1`.

Backed by the generic `ext-workspace-v1` Wayland protocol. Works on any
compositor advertising `ext_workspace_manager_v1` (e.g. Sway), unlike the
compositor-specific `hyprland-workspaces` and `niri-workspaces` modules.

The protocol carries no window list, so there is no occupied/empty
distinction or per-window app icons here - only the active/urgent/hidden
state that the compositor reports for each workspace.

Add it to your layout with `ext-workspaces`:

```toml
[[bar.layout]]
monitor = "*"
right = ["ext-workspaces"]
```

## General

| Field | Type | Default | Description |
|---|---|---|---|
| `display-mode` | [`DisplayMode`](/config/types#display-mode) | `"label"` | What identifies each workspace button. |
| `urgent-show` | bool | `true` | Pulse animation on workspaces the compositor marks urgent. |
| `active-indicator` | [`ActiveIndicator`](/config/types#active-indicator) | `"background"` | Visual indicator for the active workspace. |
| `show-hidden` | bool | `true` | Show workspaces the compositor marks hidden. |
| `icon-size` | [`ScaleFactor`](/config/types#scale-factor) | `1` | Scale multiplier for workspace icons. Range: 0.25-3.0. |
| `label-size` | [`ScaleFactor`](/config/types#scale-factor) | `1` | Scale multiplier for workspace labels. Range: 0.25-3.0. |
| `workspace-padding` | [`Spacing`](/config/types#spacing) | `0.5` | Padding for workspace content along the bar direction. |
| `workspace-ignore` | array of string | `[]` | Workspaces to hide from the display. |
| `active-color` | [`ColorValue`](/config/types#color-value) | `"accent"` | Color for the active workspace. |
| `inactive-color` | [`ColorValue`](/config/types#color-value) | `"fg-muted"` | Color for inactive workspaces. |
| `container-bg-color` | [`ColorValue`](/config/types#color-value) | `"bg-surface-elevated"` | Background color for the workspaces container. |
| `border-show` | bool | `false` | Display border around the workspaces container. |
| `border-color` | [`ColorValue`](/config/types#color-value) | `"border-default"` | Border color for the workspaces container. |
| `workspace-map` | [`ExtWorkspaceMap`](/config/types#ext-workspace-map) | `{}` | Per-workspace icon and color overrides, keyed by name. |
| `left-click` | [`WorkspaceClickAction`](/config/types#workspace-click-action) | `"focus:this"` | Action on left click. Defaults to activating the clicked workspace. |
| `middle-click` | [`WorkspaceClickAction`](/config/types#workspace-click-action) | `""` | Action on middle click. |
| `right-click` | [`WorkspaceClickAction`](/config/types#workspace-click-action) | `""` | Action on right click. |
| `scroll-up` | [`WorkspaceClickAction`](/config/types#workspace-click-action) | `"focus:previous"` | Action on scroll up. |
| `scroll-down` | [`WorkspaceClickAction`](/config/types#workspace-click-action) | `"focus:next"` | Action on scroll down. |

::: details More about `display-mode`

- `label` (default): show the workspace name
- `icon`: show an icon from `workspace-map` (falls back to label if unmapped)
- `none`: show nothing

:::

::: details More about `show-hidden`

Per the protocol, hidden workspaces are not currently visible in
their workspace group; most compositors do not use this state.

:::

::: details More about `workspace-ignore`

Glob patterns matched against the workspace's name.

:::

::: details More about `active-color`

In `background` indicator mode, also used as the button background.

:::

## Default configuration

```toml
[modules.ext-workspaces]
display-mode = "label"
urgent-show = true
active-indicator = "background"
show-hidden = true
icon-size = 1.0
label-size = 1.0
workspace-padding = 0.5
workspace-ignore = []
active-color = "accent"
inactive-color = "fg-muted"
container-bg-color = "bg-surface-elevated"
border-show = false
border-color = "border-default"
left-click = "focus:this"
middle-click = ""
right-click = ""
scroll-up = "focus:previous"
scroll-down = "focus:next"

[modules.ext-workspaces.workspace-map]
```


</div>
