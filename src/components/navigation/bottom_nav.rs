use crate::routes::route::Route;
use dioxus::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum NavigationTab {
    Dashboard,
    Orders,
    Customers,
    Profile,
}

impl NavigationTab {
    fn direction_to(self, destination: Self) -> i8 {
        if destination > self {
            1
        } else {
            -1
        }
    }
}

#[component]
pub fn BottomNav(current: NavigationTab) -> Element {
    let mut transition_direction = use_context::<Signal<i8>>();

    rsx! {
        nav { class: "pf-bottom-nav", aria_label: "Primary",
            Link {
            to: Route::HomeAdmin {},
                class: if current == NavigationTab::Dashboard { "pf-nav-link is-active" } else { "pf-nav-link" },
                aria_current: if current == NavigationTab::Dashboard { "page" } else { "" },
                onclick: move |_| {
                    if current != NavigationTab::Dashboard {
                        transition_direction.set(current.direction_to(NavigationTab::Dashboard));
                    }
                },
                span { class: "material-symbols-outlined", aria_hidden: "true", "grid_view" }
                span { "Dashboard" }
            }
            Link {
                to: Route::Orders {},
                class: if current == NavigationTab::Orders { "pf-nav-link is-active" } else { "pf-nav-link" },
                aria_current: if current == NavigationTab::Orders { "page" } else { "" },
                onclick: move |_| {
                    if current != NavigationTab::Orders {
                        transition_direction.set(current.direction_to(NavigationTab::Orders));
                    }
                },
                span { class: "material-symbols-outlined", aria_hidden: "true", "receipt_long" }
                span { "Orders" }
            }
            Link {
                to: Route::Customers {},
                class: if current == NavigationTab::Customers { "pf-nav-link is-active" } else { "pf-nav-link" },
                aria_current: if current == NavigationTab::Customers { "page" } else { "" },
                onclick: move |_| {
                    if current != NavigationTab::Customers {
                        transition_direction.set(current.direction_to(NavigationTab::Customers));
                    }
                },
                span { class: "material-symbols-outlined", aria_hidden: "true", "group" }
                span { "Customers" }
            }
            Link {
                to: Route::Profile {},
                class: if current == NavigationTab::Profile { "pf-nav-link is-active" } else { "pf-nav-link" },
                aria_current: if current == NavigationTab::Profile { "page" } else { "" },
                onclick: move |_| {
                    if current != NavigationTab::Profile {
                        transition_direction.set(current.direction_to(NavigationTab::Profile));
                    }
                },
                span { class: "material-symbols-outlined", aria_hidden: "true", "person" }
                span { "Profile" }
            }
        }
    }
}
