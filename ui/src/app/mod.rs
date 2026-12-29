use gpui_kit::base::StyledExt;
use gpui_kit::base::input::InputState;
use gpui_kit::*;

use crate::shared::theme::palette::hex_to_oklch;
use crate::shared::ui::{Button, ButtonVariant, Input, Select, Switch};
use crate::shared::{AppConfig, AppTheme, ColorScheme, DEFAULT_CUSTOM_COLOR, I18n, Locale};
use crate::widgets::titlebar::titlebar;

pub struct MainWindow {
    custom_input: Entity<InputState>,
    notifications_enabled: bool,
    dark_mode: bool,
}

impl MainWindow {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let custom_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(DEFAULT_CUSTOM_COLOR)
                .default_value(cx.global::<AppConfig>().custom_color.clone())
        });

        Self {
            custom_input,
            notifications_enabled: true,
            dark_mode: true,
        }
    }
}

impl Render for MainWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.global::<AppTheme>().clone();
        let t = cx.global::<I18n>();
        let current_locale = cx.global::<AppConfig>().language;

        div()
            .flex()
            .flex_col()
            .size_full()
            .bg(theme.bg_primary)
            .text_color(theme.text_primary)
            .child(titlebar(window, &theme, cx))
            .child(
                div()
                    .bg(theme.primary)
                    .text_color(theme.text_on_primary)
                    .px_4()
                    .py_2()
                    .rounded_md()
                    .font_medium()
                    .child(t.home.search.placeholder.clone()),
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
                                    div()
                                        .flex()
                                        .items_center()
                                        .justify_between()
                                        .w(px(300.0))
                                        .child(
                                            div()
                                                .text_color(theme.text_primary)
                                                .child("Уведомления"),
                                        )
                                        .child(
                                            Switch::new("notifications-switch")
                                                .checked(self.notifications_enabled)
                                                // 2. Обновляем состояние через cx.listener
                                                .on_change(cx.listener(
                                                    |this, checked, _window, cx| {
                                                        this.notifications_enabled = *checked;
                                                        cx.notify();
                                                    },
                                                )),
                                        ),
                                )
                                // Пример 2: Отключенный (disabled) переключатель
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .justify_between()
                                        .w(px(300.0))
                                        .child(
                                            div()
                                                .text_color(theme.text_secondary)
                                                .child("Тёмная тема (недоступно)"),
                                        )
                                        .child(
                                            Switch::new("dark-mode-switch")
                                                .checked(self.dark_mode)
                                                .disabled(true),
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
