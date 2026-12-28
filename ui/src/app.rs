use gpui_kit::base::StyledExt;
use gpui_kit::base::input::InputState;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::Input;
use gpui_kit::*;

use crate::theme::{AppTheme, BrandScheme, ThemeMode, apply_theme};
use crate::widgets::titlebar::titlebar;

pub struct MainWindow {
    custom_input: Entity<InputState>,
}

impl MainWindow {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let custom_input = cx.new(|cx| InputState::new(window, cx).placeholder("#ec4899"));

        Self { custom_input }
    }
}

impl Render for MainWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.global::<AppTheme>().clone();

        div()
            .flex()
            .flex_col()
            .size_full()
            .bg(theme.bg_primary)
            .text_color(theme.text_primary)
            .child(titlebar(window, &theme))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .p_3()
                    .gap_4()
                    .child(
                        div()
                            .flex()
                            .gap_2()
                            .child(
                                Button::new("mode-toggle")
                                    .primary()
                                    .label(match theme.mode {
                                        ThemeMode::Dark => "Светлая тема",
                                        ThemeMode::Light => "Тёмная тема",
                                    })
                                    .on_click(move |_, _, cx| {
                                        let next_mode = match theme.mode {
                                            ThemeMode::Dark => ThemeMode::Light,
                                            ThemeMode::Light => ThemeMode::Dark,
                                        };
                                        apply_theme(next_mode, theme.brand, cx);
                                    }),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .child(Button::new("brand-purple").label("Purple").on_click(
                                        move |_, _, cx| {
                                            apply_theme(theme.mode, BrandScheme::Purple, cx);
                                        },
                                    ))
                                    .child(Button::new("brand-orange").label("Orange").on_click(
                                        move |_, _, cx| {
                                            apply_theme(theme.mode, BrandScheme::Orange, cx);
                                        },
                                    ))
                                    .child(Button::new("brand-green").label("Green").on_click(
                                        move |_, _, cx| {
                                            apply_theme(theme.mode, BrandScheme::Green, cx);
                                        },
                                    ))
                                    .child(Button::new("brand-blue").label("Blue").on_click(
                                        move |_, _, cx| {
                                            apply_theme(theme.mode, BrandScheme::Blue, cx);
                                        },
                                    ))
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap_2()
                                            .child(
                                                div().w_40().child(Input::new(&self.custom_input)),
                                            )
                                            .child(
                                                Button::new("brand-custom")
                                                    .primary()
                                                    .label("Custom")
                                                    .on_click(cx.listener(|this, _, _, cx| {
                                                        let raw_hex =
                                                            this.custom_input.read(cx).value();
                                                        let current_mode =
                                                            cx.global::<AppTheme>().mode;

                                                        if let Some(scheme) =
                                                            BrandScheme::from_hex(&raw_hex)
                                                        {
                                                            apply_theme(current_mode, scheme, cx);
                                                            cx.notify();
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
    }
}
