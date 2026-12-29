use gpui_kit::{
    App, ClickEvent, ElementId, InteractiveElement, IntoElement, ParentElement, RenderOnce,
    SharedString, StatefulInteractiveElement, Styled, Window, base::StyledExt, div,
    prelude::FluentBuilder, px, relative, svg, transparent_black,
};

use crate::shared::AppTheme;

#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub enum ButtonVariant {
    #[default]
    Primary,
    Secondary,
    Accent,
    Danger,
    Subtle,
    Ghost,
}

#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub enum ButtonSize {
    Sm,
    #[default]
    Md,
    Icon,
}

#[derive(IntoElement)]
pub struct Button {
    id: ElementId,
    label: Option<SharedString>,
    icon: Option<&'static str>,
    variant: ButtonVariant,
    size: ButtonSize,
    disabled: bool,
    full_width: bool,
    on_click: Option<Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>>,
}

impl Button {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            label: None,
            icon: None,
            variant: ButtonVariant::default(),
            size: ButtonSize::default(),
            disabled: false,
            full_width: false,
            on_click: None,
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn icon(mut self, path: &'static str) -> Self {
        self.icon = Some(path);
        self
    }

    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn primary(self) -> Self {
        self.variant(ButtonVariant::Primary)
    }
    pub fn secondary(self) -> Self {
        self.variant(ButtonVariant::Secondary)
    }
    pub fn accent(self) -> Self {
        self.variant(ButtonVariant::Accent)
    }
    pub fn danger(self) -> Self {
        self.variant(ButtonVariant::Danger)
    }
    pub fn subtle(self) -> Self {
        self.variant(ButtonVariant::Subtle)
    }
    pub fn ghost(self) -> Self {
        self.variant(ButtonVariant::Ghost)
    }

    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn full_width(mut self) -> Self {
        self.full_width = true;
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for Button {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.global::<AppTheme>();

        let (bg, hover_bg, active_bg, text_color, border) = match self.variant {
            ButtonVariant::Primary => (
                theme.primary,
                theme.primary_hover,
                theme.primary_active,
                theme.text_on_primary,
                None,
            ),
            ButtonVariant::Secondary => (
                theme.bg_surface,
                theme.bg_surface_hover,
                theme.bg_secondary,
                theme.text_primary,
                Some(theme.border_strong),
            ),
            ButtonVariant::Accent => (
                theme.accent,
                theme.accent_hover,
                theme.accent,
                theme.text_on_accent,
                None,
            ),
            ButtonVariant::Danger => (
                theme.danger,
                theme.danger_hover,
                theme.danger_hover,
                theme.text_on_danger,
                None,
            ),
            ButtonVariant::Subtle => (
                theme.primary_subtle_bg,
                theme.primary_subtle_border,
                theme.primary_subtle_bg,
                theme.primary,
                Some(theme.primary_subtle_border),
            ),
            ButtonVariant::Ghost => (
                transparent_black(),
                theme.bg_surface,
                theme.bg_surface_hover,
                theme.text_primary,
                None,
            ),
        };

        let (height, px_val, icon_size, is_square) = match self.size {
            ButtonSize::Sm => (px(28.0), px(10.0), px(14.0), false),
            ButtonSize::Md => (px(34.0), px(14.0), px(16.0), false),
            ButtonSize::Icon => (px(32.0), px(0.0), px(16.0), true),
        };

        div()
            .id(self.id)
            .flex()
            .items_center()
            .justify_center()
            .gap_2()
            .h(height)
            .when(is_square, |this| this.w(height))
            .when(!is_square, |this| this.px(px_val))
            .rounded_md()
            .bg(bg)
            .text_color(text_color)
            .text_xs()
            .font_medium()
            .line_height(relative(1.0))
            .when(self.full_width, |this| this.w_full())
            .when_some(border, |this, border_color| {
                this.border_1().border_color(border_color)
            })
            .when(self.disabled, |this| {
                this.opacity(0.45).cursor_not_allowed()
            })
            .when(!self.disabled, |this| {
                this.cursor_pointer()
                    .hover(move |s| s.bg(hover_bg))
                    .active(move |s| s.bg(active_bg))
                    .when_some(self.on_click, |this, handler| {
                        this.on_click(move |ev, window, cx| handler(ev, window, cx))
                    })
            })
            .when_some(self.icon, |this, path| {
                this.child(svg().size(icon_size).text_color(text_color).path(path))
            })
            .when_some(self.label, |this, label| this.child(label))
    }
}
