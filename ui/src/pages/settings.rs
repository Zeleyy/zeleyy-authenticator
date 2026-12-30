use gpui_kit::{
    AppContext, Context, Entity, ParentElement, Render, Styled, Window,
    base::{StyledExt, input::InputState},
    div, px,
};

use crate::{
    app::routes::{Route, navigate},
    shared::{
        AppConfig, AppTheme, ColorScheme, DEFAULT_CUSTOM_COLOR, I18n, Locale,
        theme::palette::hex_to_oklch,
        ui::{Button, ButtonVariant, Input, Select},
    },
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
        let current_locale = cx.global::<AppConfig>().language;

        div()
            .child(
                div()
                    .flex()
                    .gap_1()
                    .items_center()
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
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .p_3()
                    .gap_4()
                    .child(
                        div().flex().gap_2().child(
                            div()
                                .flex()
                                .flex_col()
                                .child(Button::new("brand-green").label("Green").on_click(
                                    |_, _, cx| {
                                        AppConfig::update(cx, |c| {
                                            c.color_scheme = ColorScheme::Green
                                        });
                                    },
                                ))
                                .child(
                                    Button::new("brand-orange")
                                        .variant(ButtonVariant::Secondary)
                                        .label("Orange")
                                        .on_click(|_, _, cx| {
                                            AppConfig::update(cx, |c| {
                                                c.color_scheme = ColorScheme::Orange
                                            });
                                        }),
                                )
                                .child(
                                    Button::new("brand-purple")
                                        .variant(ButtonVariant::Ghost)
                                        .label("Purple")
                                        .on_click(|_, _, cx| {
                                            AppConfig::update(cx, |c| {
                                                c.color_scheme = ColorScheme::Purple
                                            });
                                        }),
                                )
                                .child(
                                    Button::new("brand-blue")
                                        .variant(ButtonVariant::Danger)
                                        .label("Blue")
                                        .on_click(|_, _, cx| {
                                            AppConfig::update(cx, |c| {
                                                c.color_scheme = ColorScheme::Blue
                                            });
                                        }),
                                )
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
