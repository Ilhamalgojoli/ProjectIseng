use crate::components::navigation::bottom_nav::{BottomNav, NavigationTab};
use crate::features::orders::data::MOCK_ORDERS;
use crate::layouts::main_layout::TopAppBar;
use dioxus::prelude::*;

#[component]
pub fn Orders() -> Element {
    let transition_direction = use_context::<Signal<i8>>();
    let transition_class = if transition_direction() < 0 {
        "pf-slide-in-from-left"
    } else {
        "pf-slide-in-from-right"
    };
    let mut search = use_signal(String::new);
    let mut active_filter = use_signal(|| "all".to_string());

    let search_text = search().trim().to_lowercase();
    let selected_filter = active_filter();
    let all_orders_label = format!("All ({})", MOCK_ORDERS.len());
    let filtered_orders = MOCK_ORDERS
        .iter()
        .filter(|order| {
            (selected_filter == "all" || order.status == selected_filter)
                && (search_text.is_empty() || order.searchable.contains(&search_text))
        })
        .collect::<Vec<_>>();

    rsx! {
        div { class: "pf-page-screen",
            div { class: "pf-page-transition {transition_class}",
                TopAppBar { title: "Orders".to_string() }
                main { class: "pf-main-content pf-main-content--spacious",
                section { class: "pf-search-row",
                    label { class: "pf-search-field",
                        span { class: "pf-sr-only", "Search orders" }
                        span { class: "material-symbols-outlined pf-search-icon", aria_hidden: "true", "search" }
                        input {
                            r#type: "search",
                            placeholder: "Search #PF ID or customer...",
                            value: "{search}",
                            aria_label: "Search orders by order ID or customer",
                            oninput: move |event| search.set(event.value()),
                        }
                    }
                    button {
                        class: "pf-button pf-button--primary pf-button--compact",
                        r#type: "button",
                        span { class: "material-symbols-outlined", aria_hidden: "true", "add" }
                        "New"
                    }
                }

                section { class: "pf-filter-row", aria_label: "Filter by order status",
                    for (key, label) in [
                        ("all", all_orders_label.as_str()),
                        ("pending", "Pending"),
                        ("washing", "Washing"),
                        ("ready", "Ready"),
                        ("completed", "Completed"),
                    ] {
                        button {
                            class: if selected_filter == key { "pf-filter-chip is-active" } else { "pf-filter-chip" },
                            r#type: "button",
                            aria_pressed: if selected_filter == key { "true" } else { "false" },
                            onclick: move |_| active_filter.set(key.to_string()),
                            "{label}"
                        }
                    }
                }

                if filtered_orders.is_empty() {
                    section { class: "pf-empty-state",
                        span { class: "material-symbols-outlined pf-empty-state__icon", aria_hidden: "true", "inbox" }
                        h2 { class: "pf-title-md", "No matching orders" }
                        p { class: "pf-body-sm pf-muted", "Try clearing your search or switching status filters." }
                    }
                } else {
                    section { class: "pf-order-list", aria_label: "Orders list",
                        for order in filtered_orders.iter() {
                            article { class: "pf-card pf-card--elevated pf-order-card",
                                header { class: "pf-order-card__header",
                                    div {
                                        h2 { class: "pf-title-md", "{order.customer}" }
                                        p { class: "pf-mono-md pf-muted", "{order.id}" }
                                    }
                                    span {
                                        class: match order.status {
                                            "washing" => "pf-status-badge pf-status-badge--washing",
                                            "ready" => "pf-status-badge pf-status-badge--ready",
                                            "pending" => "pf-status-badge pf-status-badge--pending",
                                            _ => "pf-status-badge pf-status-badge--completed",
                                        },
                                        role: "status",
                                        "{order.status_label}"
                                    }
                                }
                                div { class: "pf-order-card__footer",
                                    span { class: "pf-body-sm pf-muted", "{order.service}" }
                                    span { class: "pf-label-lg pf-tabular-nums", "{order.price}" }
                                }
                            }
                        }
                    }
                }
            }
            }
            BottomNav { current: NavigationTab::Orders }
        }
    }
}
