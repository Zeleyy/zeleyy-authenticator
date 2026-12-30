use gpui_kit::{AnyView, App, AppContext, Context, Entity, Global, Window};

use crate::pages::{home::HomePage, settings::SettingsPage};

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Route {
    Home,
    Settings,
}

impl Route {
    pub fn title(&self) -> &'static str {
        match self {
            Route::Home => "Главная",
            Route::Settings => "Настройки",
        }
    }

    pub fn menu_items() -> &'static [Route] {
        &[Route::Home, Route::Settings]
    }
}

pub struct Router {
    history: Vec<Route>,
    current_view: Option<AnyView>,
}

impl Router {
    pub fn new(initial: Route) -> Self {
        Self {
            history: vec![initial],
            current_view: None,
        }
    }

    pub fn current(&self) -> &Route {
        self.history.last().expect("Router history cannot be empty")
    }

    pub fn push(&mut self, route: Route, cx: &mut Context<Self>) {
        if self.current() != &route {
            self.history.push(route);
            self.current_view = None;
            cx.notify();
        }
    }

    pub fn back(&mut self, cx: &mut Context<Self>) -> bool {
        if self.history.len() > 1 {
            self.history.pop();
            self.current_view = None;
            cx.notify();
            true
        } else {
            false
        }
    }

    pub fn resolve_view(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyView {
        if let Some(view) = &self.current_view {
            return view.clone();
        }

        let view: AnyView = match self.current() {
            Route::Home => cx.new(|cx| HomePage::new(window, cx)).into(),
            Route::Settings => cx.new(|cx| SettingsPage::new(window, cx)).into(),
        };

        self.current_view = Some(view.clone());
        view
    }
}

#[derive(Clone)]
pub struct AppRouter(pub Entity<Router>);

impl Global for AppRouter {}

pub fn navigate(route: Route, cx: &mut App) {
    let router = cx.global::<AppRouter>().0.clone();
    router.update(cx, |r, cx| r.push(route, cx));
}

pub fn go_back(cx: &mut App) {
    let router = cx.global::<AppRouter>().0.clone();
    router.update(cx, |r, cx| {
        r.back(cx);
    });
}
