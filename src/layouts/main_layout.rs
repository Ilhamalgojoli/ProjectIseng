use crate::features::profile::data::{MOCK_NOTIFICATION_PREFERENCES, MOCK_STORE_INFO};
use crate::routes::route::Route;
use dioxus::prelude::*;

#[component]
pub fn MainLayout() -> Element {
    let transition_direction = use_signal(|| 1_i8);
    use_context_provider(|| transition_direction);

    rsx! {
        div { class: "pf-app-shell",
            Outlet::<Route> {}
        }
    }
}

#[component]
pub fn TopAppBar(title: String) -> Element {
    rsx! {
        header { class: "pf-app-bar",
            div { class: "pf-app-bar__brand",
                div { class: "pf-app-bar__mark",
                    span { class: "material-symbols-outlined", aria_hidden: "true", "local_laundry_service" }
                }
                div {
                    h1 { class: "pf-app-bar__title", "{title}" }
                    p { class: "pf-app-bar__subtitle", "{MOCK_STORE_INFO.brand} · {MOCK_STORE_INFO.location}" }
                }
            }
            button {
                class: "pf-icon-button",
                r#type: "button",
                aria_label: "Notifications",
                span { class: "material-symbols-outlined", aria_hidden: "true", "notifications" }
                if MOCK_NOTIFICATION_PREFERENCES.has_unread_alerts {
                    span { class: "pf-notification-dot", role: "status", aria_label: "Unread alerts" }
                }
            }
        }
    }
}
