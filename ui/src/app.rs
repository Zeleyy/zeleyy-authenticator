use gpui_kit::base::StyledExt;
use gpui_kit::base::input::InputState;
use gpui_kit::component::input::Input;
use gpui_kit::*;

use crate::shared::theme::palette::hex_to_oklch;
use crate::shared::ui::{Button, ButtonVariant};
use crate::shared::{AppConfig, AppTheme, ColorScheme, DEFAULT_CUSTOM_COLOR, I18n};
use crate::widgets::titlebar::titlebar;

pub struct MainWindow {
    custom_input: Entity<InputState>,
}

impl MainWindow {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let custom_input =
            cx.new(|cx| InputState::new(window, cx).placeholder(DEFAULT_CUSTOM_COLOR));

        Self { custom_input }
    }
}

impl Render for MainWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.global::<AppTheme>().clone();
        let t = cx.global::<I18n>();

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
            .child(
                Button::new("language-change")
                    .variant(ButtonVariant::Accent)
                    .label(t.settings.appearance.language.label.clone())
                    .on_click(|_, _, cx| {
                        AppConfig::update(cx, |c| c.language = c.language.toggle());
                    }),
            )
    }
}
