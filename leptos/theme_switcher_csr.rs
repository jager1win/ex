use leptos::prelude::*;
use web_sys::window;

#[component]
pub fn ThemeToggle() -> impl IntoView {
    // Get current theme from local storage or system preference
    let current_theme = get_current_theme();
    let (theme, set_theme) = signal(current_theme);
    
    // Apply the theme class to the body
    apply_theme_class(theme.get_untracked());

    let on_click = move |_| {
        let new_theme = if theme.get() == "dark" { "light" } else { "dark" };
        set_theme.set(new_theme);
        apply_theme_class(new_theme);
        save_theme_to_storage(new_theme);
    };
    
    view! {
        <button class="theme-switcher" on:click=on_click>
            "Toggle Theme"
        </button>
    }

}

fn get_current_theme() -> &'static str {
    // 1) Попробуем взять из local storage
    if let Some(win) = window() {
        if let Ok(Some(saved_theme)) = win.local_storage().and_then(|opt| {
            // преобразуем Option<Storage> в Result<Option<String>, _>
            opt.map_or(Ok(None), |storage| storage.get_item("theme"))
        }) {
            return if saved_theme == "dark" { "dark" } else { "light" };
        }

        // 2) fallback prefers-color-scheme
        if let Ok(Some(mql)) = win.match_media("(prefers-color-scheme: dark)") {
            return if mql.matches() { "dark" } else { "light" };
        }
    }

    // 3) default – "light"
    "light"
}

fn apply_theme_class(theme: &str) {
    if let Some(window) = window() {
        if let Some(document) = window.document() {
            if let Some(html_element) = document.document_element() {
                html_element.set_attribute("data-theme", theme).unwrap();
            }
        }
    }
}

fn save_theme_to_storage(theme: &str) {
    if let Some(window) = window() {
        if let Ok(Some(storage)) = window.local_storage() {
            storage.set_item("theme", theme).unwrap();
        }
    }
}