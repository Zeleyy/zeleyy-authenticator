use gpui_kit::{
    AppContext, Context, Entity, ParentElement, Render, Styled, Window,
    base::{StyledExt, input::InputState},
    div,
    prelude::FluentBuilder,
    px,
};

use crate::{
    app::routes::{Route, navigate},
    shared::{
        AppConfig, AppTheme, ColorScheme, DEFAULT_CUSTOM_COLOR, I18n, Locale, ThemeMode,
        theme::palette::hex_to_oklch,
        ui::{Button, Input, Select, container},
    },
    widgets::{settings_group_title::settings_group_title, settings_section::SettingsSection},
};

pub struct SettingsPage {
    custom_input: Entity<InputState>,
}

impl SettingsPage {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let custom_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(DEFAULT_CUSTOM_COLOR)
                .default_value(cx.global::<AppConfig>().custom_color.clone())
        });

        Self { custom_input }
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

        div()
            .child(
                div()
                    .flex()
                    .gap_1()
                    .items_center()
                    .p_2()
                    .child(
                        Button::new("back-button")
                            .ghost()
                            .icon("icons/arrow-left.svg")
                            .on_click(|_, _, cx| {
                                navigate(Route::Home, cx);
                            }),
                    )
                    .child(div().flex_1().text_lg().child(t.settings.title.clone())),
            )
            .child(
                container()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .p_3()
                    .gap_4()
                    .child(
                        SettingsSection::new("appearance", t.settings.appearance.title.clone())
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
                                                .when_else(
                                                    config.theme == ThemeMode::Dark,
                                                    |this| this.primary(),
                                                    |this| this.secondary(),
                                                ),
                                        )
                                        .child(
                                            Button::new("theme-light")
                                                .label(t.settings.appearance.theme.light.clone())
                                                .on_click(|_, _, cx| {
                                                    AppConfig::update(cx, |c| {
                                                        c.theme = ThemeMode::Light
                                                    });
                                                })
                                                .when_else(
                                                    config.theme == ThemeMode::Light,
                                                    |this| this.primary(),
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
                                                .when_else(
                                                    config.color_scheme == ColorScheme::Green,
                                                    |this| this.primary(),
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
                                                .when_else(
                                                    config.color_scheme == ColorScheme::Orange,
                                                    |this| this.primary(),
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
                                                .when_else(
                                                    config.color_scheme == ColorScheme::Purple,
                                                    |this| this.primary(),
                                                    |this| this.secondary(),
                                                ),
                                        )
                                        .child(
                                            Button::new("color-blue")
                                                .label(
                                                    t.settings.appearance.color_scheme.blue.clone(),
                                                )
                                                .on_click(|_, _, cx| {
                                                    AppConfig::update(cx, |c| {
                                                        c.color_scheme = ColorScheme::Blue
                                                    });
                                                })
                                                .when_else(
                                                    config.color_scheme == ColorScheme::Blue,
                                                    |this| this.primary(),
                                                    |this| this.secondary(),
                                                ),
                                        ),
                                ),
                            ),
                    )
                    .child(
                        div().flex().gap_2().child(
                            div()
                                .flex()
                                .flex_col()
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap_2()
                                        .child(div().w_40().child(Input::new(&self.custom_input)))
                                        .child(
                                            Button::new("brand-custom")
                                                .primary()
                                                .label("Custom")
                                                .on_click(cx.listener(|this, _, _, cx| {
                                                    let raw_hex = this
                                                        .custom_input
                                                        .read(cx)
                                                        .value()
                                                        .to_string();

                                                    if hex_to_oklch(&raw_hex).is_some() {
                                                        AppConfig::update(cx, |c| {
                                                            c.color_scheme = ColorScheme::Custom;
                                                            c.custom_color = raw_hex;
                                                        });
                                                    } else {
                                                        println!("Неверный HEX: {:?}", raw_hex);
                                                    }
                                                })),
                                        ),
                                )
                                .child(
                                    Select::new(
                                        "lang",
                                        vec![
                                            (Locale::Ru, "Русский".into()),
                                            (Locale::En, "English".into()),
                                        ],
                                    )
                                    .selected(Some(current_locale))
                                    .placeholder(t.settings.appearance.language.label.clone())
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
                        ),
                    )
                    .child(
                        div()
                            .bg(theme.primary)
                            .text_color(theme.text_on_primary)
                            .px_4()
                            .py_2()
                            .rounded_md()
                            .font_medium()
                            .child("Текст на фоне Primary"),
                    ),
            )
    }
}
