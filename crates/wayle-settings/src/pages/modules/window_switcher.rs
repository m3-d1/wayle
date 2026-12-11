//! Window switcher module settings.

use wayle_config::Config;

use crate::{
    editors::{number::number_u32, text::text, toggle::toggle, toml_editor::toml_editor},
    pages::{
        nav::LeafEntry,
        sections::bar_button::{
            BarButtonFields, actions_section, bar_display_section, colors_section,
        },
        spec::{SectionSpec, page_spec},
    },
};

pub(crate) fn entry(config: &Config) -> LeafEntry {
    let module = &config.modules.window_switcher;

    let fields = BarButtonFields {
        icon_show: &module.icon_show,
        label_show: &module.label_show,
        label_max_length: &module.label_max_length,
        border_show: &module.border_show,
        icon_color: &module.icon_color,
        icon_bg_color: &module.icon_bg_color,
        label_color: &module.label_color,
        button_bg_color: &module.button_bg_color,
        border_color: &module.border_color,
        left_click: &module.left_click,
        right_click: &module.right_click,
        middle_click: &module.middle_click,
        scroll_up: &module.scroll_up,
        scroll_down: &module.scroll_down,
    };

    LeafEntry {
        id: "window-switcher",
        i18n_key: "settings-nav-window-switcher",
        icon: "ld-app-window-symbolic",
        spec: page_spec(
            "settings-page-window-switcher",
            vec![
                SectionSpec {
                    title_key: "settings-section-general",
                    items: vec![
                        text(&module.icon),
                        toggle(&module.hide_when_empty),
                        number_u32(&module.max_title_length),
                        toml_editor(
                            &module.ignore_app_id,
                            "ignore-app-id",
                            &config.styling.palette.bg,
                        ),
                        text(&module.close_command),
                    ],
                },
                bar_display_section(&fields),
                colors_section(&fields),
                actions_section(&fields),
            ],
        ),
    }
}
