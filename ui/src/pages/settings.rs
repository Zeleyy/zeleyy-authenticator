use gpui_kit::{
    AppContext, Context, Entity, InteractiveElement, ParentElement, Render, SharedString,
    StatefulInteractiveElement, Styled, Subscription, Window,
    base::{
        StyledExt,
        input::{InputEvent, InputState},
    },
    div,
    prelude::FluentBuilder,
    px, svg,
};

use crate::{
    APP_AUTHOR, APP_DISPLAY_NAME, APP_VERSION,
    app::routes::go_back,
    shared::{
        AppConfig, AppTheme, ColorScheme, DEFAULT_CUSTOM_COLOR, I18n, Locale, ThemeMode,
        lib::version::is_update_available,
        theme::palette::hex_to_oklch,
        ui::{Button, ButtonSize, Input, Select, Switch, container},
    },
    widgets::{
        settings_group_title::settings_group_title, settings_item::SettingsItem,
        settings_section::SettingsSection,
    },
};

pub struct SettingsPage {
    custom_input: Entity<InputState>,
    custom_error: Option<SharedString>,
    _subscription: Subscription,
}

impl SettingsPage {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let custom_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(DEFAULT_CUSTOM_COLOR)
                .default_value(cx.global::<AppConfig>().custom_color.clone())
        });

        let _subscription = cx.subscribe(&custom_input, |this, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) && this.custom_error.is_some() {
                this.custom_error = None;
                cx.notify();
            }
        });

        Self {
            custom_input,
            custom_error: None,
            _subscription,
        }
    }
}

impl Render for SettingsPage {
    fn render(
        &mut self,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl gpui_kit::prelude::IntoElement {
        let theme = cx.global::<AppTheme>().clone();
        let t = cx.global::<I18n>();
        let config = cx.global::<AppConfig>();
        let current_locale = cx.global::<AppConfig>().language;

        let new_version = "0.1.0";
        let has_update = is_update_available(new_version);
        let is_checking = false;
        let is_installing = false;

        let (status_icon, status_text) = if is_checking {
            (
                "icons/refresh-cw.svg",
                t.settings.updates.status.checking.clone(),
            )
        } else if has_update {
            (
                "icons/sparkles.svg",
                t.settings
                    .updates
                    .status
                    .available_with(new_version)
                    .clone(),
            )
        } else {
            (
                "icons/check.svg",
                t.settings.updates.status.not_available.clone(),
            )
        };

        div()
            .flex()
            .flex_col()
            .size_full()
            .child(
                div()
                    .flex()
                    .flex_shrink_0()
                    .gap_1()
                    .items_center()
                    .p_2()
                    .child(
                        Button::new("back-button")
                            .ghost()
                            .icon("icons/arrow-left.svg")
                            .on_click(|_, _, cx| go_back(cx)),
                    )
                    .child(div().flex_1().text_lg().child(t.settings.title.clone())),
            )
            .child(
                div()
                    .id("settings-scroll")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .child(
                        container()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .p_3()
                            .gap_4()
                            .child(
                                SettingsSection::new("language", t.settings.language.title.clone())
                                    .icon("icons/globe.svg")
                                    .child(
                                        Select::new(
                                            "lang",
                                            vec![
                                                (Locale::Ru, "Русский".into()),
                                                (Locale::En, "English".into()),
                                            ],
                                        )
                                        .selected(Some(current_locale))
                                        .placeholder(t.settings.language.select.clone())
                                        .popover_style(|s| s.p_2().rounded(px(12.)))
                                        .on_change(
                                            |locale, _, cx| {
                                                let next = *locale;
                                                AppConfig::update(cx, |cfg| {
                                                    cfg.language = next;
                                                });
                                            },
                                        ),
                                    ),
                            )
                            .child(
                                SettingsSection::new(
                                    "appearance",
                                    t.settings.appearance.title.clone(),
                                )
                                .icon("icons/sparkles.svg")
                                .child(
                                    settings_group_title(
                                        &theme,
                                        t.settings.appearance.theme.title.clone(),
                                    )
                                    .child(
                                        div()
                                            .flex()
                                            .gap_1()
                                            .child(
                                                Button::new("theme-dark")
                                                    .label(t.settings.appearance.theme.dark.clone())
                                                    .on_click(|_, _, cx| {
                                                        AppConfig::update(cx, |c| {
                                                            c.theme = ThemeMode::Dark
                                                        });
                                                    })
                                                    .when(
                                                        config.theme != ThemeMode::Dark,
                                                        |this| this.secondary(),
                                                    ),
                                            )
                                            .child(
                                                Button::new("theme-light")
                                                    .label(
                                                        t.settings.appearance.theme.light.clone(),
                                                    )
                                                    .on_click(|_, _, cx| {
                                                        AppConfig::update(cx, |c| {
                                                            c.theme = ThemeMode::Light
                                                        });
                                                    })
                                                    .when(
                                                        config.theme != ThemeMode::Light,
                                                        |this| this.secondary(),
                                                    ),
                                            ),
                                    ),
                                )
                                .child(
                                    settings_group_title(
                                        &theme,
                                        t.settings.appearance.color_scheme.title.clone(),
                                    )
                                    .child(
                                        div()
                                            .flex()
                                            .gap_1()
                                            .flex_wrap()
                                            .child(
                                                Button::new("color-green")
                                                    .label(
                                                        t.settings
                                                            .appearance
                                                            .color_scheme
                                                            .green
                                                            .clone(),
                                                    )
                                                    .on_click(|_, _, cx| {
                                                        AppConfig::update(cx, |c| {
                                                            c.color_scheme = ColorScheme::Green
                                                        });
                                                    })
                                                    .when(
                                                        config.color_scheme != ColorScheme::Green,
                                                        |this| this.secondary(),
                                                    ),
                                            )
                                            .child(
                                                Button::new("color-orange")
                                                    .label(
                                                        t.settings
                                                            .appearance
                                                            .color_scheme
                                                            .orange
                                                            .clone(),
                                                    )
                                                    .on_click(|_, _, cx| {
                                                        AppConfig::update(cx, |c| {
                                                            c.color_scheme = ColorScheme::Orange
                                                        });
                                                    })
                                                    .when(
                                                        config.color_scheme != ColorScheme::Orange,
                                                        |this| this.secondary(),
                                                    ),
                                            )
                                            .child(
                                                Button::new("color-purple")
                                                    .label(
                                                        t.settings
                                                            .appearance
                                                            .color_scheme
                                                            .purple
                                                            .clone(),
                                                    )
                                                    .on_click(|_, _, cx| {
                                                        AppConfig::update(cx, |c| {
                                                            c.color_scheme = ColorScheme::Purple
                                                        });
                                                    })
                                                    .when(
                                                        config.color_scheme != ColorScheme::Purple,
                                                        |this| this.secondary(),
                                                    ),
                                            )
                                            .child(
                                                Button::new("color-blue")
                                                    .label(
                                                        t.settings
                                                            .appearance
                                                            .color_scheme
                                                            .blue
                                                            .clone(),
                                                    )
                                                    .on_click(|_, _, cx| {
                                                        AppConfig::update(cx, |c| {
                                                            c.color_scheme = ColorScheme::Blue
                                                        });
                                                    })
                                                    .when(
                                                        config.color_scheme != ColorScheme::Blue,
                                                        |this| this.secondary(),
                                                    ),
                                            )
                                            .child(
                                                div()
                                                    .flex()
                                                    .items_start()
                                                    .gap_1()
                                                    .child(div().w_40().child(
                                                        Input::new(&self.custom_input).when_some(
                                                            self.custom_error.clone(),
                                                            |this, err| this.error(err),
                                                        ),
                                                    ))
                                                    .child(
                                                        Button::new("color-custom")
                                                            .primary()
                                                            .icon("icons/check.svg")
                                                            .on_click(cx.listener(
                                                                |this, _, _, cx| {
                                                                    let raw = this
                                                                        .custom_input
                                                                        .read(cx)
                                                                        .value()
                                                                        .trim()
                                                                        .to_string();

                                                                    let normalized =
                                                                        if raw.starts_with('#') {
                                                                            raw
                                                                        } else {
                                                                            format!("#{raw}")
                                                                        };

                                                                    if hex_to_oklch(&normalized)
                                                                        .is_some()
                                                                    {
                                                                        this.custom_error = None;
                                                                        AppConfig::update(
                                                                            cx,
                                                                            |c| {
                                                                                c.color_scheme =
                                                                        ColorScheme::Custom;
                                                                                c.custom_color =
                                                                                    normalized;
                                                                            },
                                                                        );
                                                                    } else {
                                                                        this.custom_error = Some(
                                                                            "Wrong HEX format"
                                                                                .into(),
                                                                        );
                                                                    }
                                                                    cx.notify();
                                                                },
                                                            ))
                                                            .when(
                                                                config.color_scheme
                                                                    != ColorScheme::Custom,
                                                                |this| this.secondary(),
                                                            ),
                                                    ),
                                            ),
                                    ),
                                )
                                .child(
                                    SettingsItem::new()
                                        .label(t.settings.appearance.animation.label.clone())
                                        .description(
                                            t.settings.appearance.animation.description.clone(),
                                        )
                                        .control(
                                            Switch::new("switch-animation")
                                                .checked(false)
                                                .disabled(true),
                                        ),
                                ),
                            )
                            .child(
                                SettingsSection::new("security", t.settings.security.title.clone())
                                    .icon("icons/shield.svg")
                                    .child(
                                        SettingsItem::new()
                                            .label(t.settings.security.pin.label.clone())
                                            .description(
                                                t.settings.security.pin.description.clone(),
                                            )
                                            .control(
                                                Switch::new("switch-pin")
                                                    .checked(false)
                                                    .disabled(true),
                                            ),
                                    ),
                            )
                            .child(
                                SettingsSection::new("updates", t.settings.updates.title.clone())
                                    .icon("icons/refresh-cw.svg")
                                    .child(
                                        div()
                                            .flex()
                                            .flex_col()
                                            .gap_2()
                                            .child(
                                                div()
                                                    .flex()
                                                    .flex_col()
                                                    .gap_2()
                                                    .bg(theme.bg_primary)
                                                    .rounded_lg()
                                                    .p_3()
                                                    .child(
                                                        div()
                                                            .text_color(theme.text_secondary)
                                                            .text_sm()
                                                            .font_semibold()
                                                            .child(APP_DISPLAY_NAME.to_uppercase()),
                                                    )
                                                    .child(
                                                        div()
                                                            .text_lg()
                                                            .font_bold()
                                                            .child(format!("v{}", APP_VERSION)),
                                                    ),
                                            )
                                            .child(
                                                div()
                                                    .flex()
                                                    .justify_between()
                                                    .items_center()
                                                    .gap_3()
                                                    .child(
                                                        div()
                                                            .flex()
                                                            .items_center()
                                                            .gap_1()
                                                            .child(
                                                                svg()
                                                                    .path(status_icon)
                                                                    .size_4()
                                                                    .text_color(theme.primary),
                                                            )
                                                            .child(status_text),
                                                    )
                                                    .when(has_update, |this| {
                                                        this.child(
                                                            Button::new("install-update-button")
                                                                .size(ButtonSize::Sm)
                                                                .disabled(is_installing)
                                                                .label(t.common.update.clone()), // .on_click(cx.listener(
                                                                                                 //     |this, _event, _window, cx| {
                                                                                                 //         this.install_update(cx);
                                                                                                 //     },
                                                                                                 // )),
                                                        )
                                                    }),
                                            ),
                                    )
                                    .actions(
                                        Button::new("check-update-button")
                                            .secondary()
                                            .size(ButtonSize::Sm)
                                            .label(t.settings.updates.action.check.clone())
                                            .disabled(is_checking),
                                    ),
                            )
                            .child(
                                SettingsSection::new("about", t.settings.about.title.clone())
                                    .icon("icons/info.svg")
                                    .child(
                                        SettingsItem::new()
                                            .label(t.settings.about.name.label.clone())
                                            .description(t.settings.about.name.description.clone())
                                            .control(t.common.app_name.clone()),
                                    )
                                    .child(
                                        SettingsItem::new()
                                            .label(t.settings.about.author.label.clone())
                                            .description(
                                                t.settings.about.author.description.clone(),
                                            )
                                            .control(APP_AUTHOR),
                                    )
                                    .child(
                                        SettingsItem::new()
                                            .label(t.settings.about.github.label.clone())
                                            .description(
                                                t.settings.about.github.description.clone(),
                                            )
                                            .control(APP_DISPLAY_NAME),
                                    )
                                    .child(
                                        SettingsItem::new()
                                            .label(t.settings.about.report.label.clone())
                                            .description(
                                                t.settings.about.report.description.clone(),
                                            )
                                            .control(t.settings.about.report.link.clone()),
                                    )
                                    .child(
                                        SettingsItem::new()
                                            .label(t.settings.about.license.label.clone())
                                            .description(
                                                t.settings.about.license.description.clone(),
                                            )
                                            .control("MIT License"),
                                    ),
                            ),
                    ),
            )
    }
}
