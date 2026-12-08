use crate::components::navigation::bottom_nav::{BottomNav, NavigationTab};
use crate::features::customers::data::{MOCK_CUSTOMERS, MOCK_CUSTOMER_SUMMARY};
use crate::layouts::main_layout::TopAppBar;
use dioxus::prelude::*;

#[component]
pub fn Customers() -> Element {
    let transition_direction = use_context::<Signal<i8>>();
    let transition_class = if transition_direction() < 0 {
        "pf-slide-in-from-left"
    } else {
        "pf-slide-in-from-right"
    };
    let mut search = use_signal(String::new);
    let search_text = search().trim().to_lowercase();
    let filtered_customers = MOCK_CUSTOMERS
        .iter()
        .filter(|customer| search_text.is_empty() || customer.searchable.contains(&search_text))
        .collect::<Vec<_>>();

    rsx! {
        div { class: "pf-page-screen",
            div { class: "pf-page-transition {transition_class}",
                TopAppBar { title: "Customers".to_string() }
                main { class: "pf-main-content pf-main-content--spacious",
                section { class: "pf-search-row",
                    label { class: "pf-search-field",
                        span { class: "pf-sr-only", "Search customers" }
                        span { class: "material-symbols-outlined pf-search-icon", aria_hidden: "true", "search" }
                        input {
                            r#type: "search",
                            placeholder: "Search name or phone...",
                            value: "{search}",
                            aria_label: "Search customers by name or phone number",
                            oninput: move |event| search.set(event.value()),
                        }
                    }
                    button {
                        class: "pf-button pf-button--primary pf-button--compact",
                        r#type: "button",
                        span { class: "material-symbols-outlined", aria_hidden: "true", "person_add" }
                        "Add"
                    }
                }

                section { class: "pf-customer-summary",
                    article { class: "pf-card pf-customer-summary__card",
                        span { class: "pf-label-sm pf-muted", "Total Customers" }
                        span { class: "pf-headline-md pf-tabular-nums", "{MOCK_CUSTOMER_SUMMARY.total_customers}" }
                    }
                    article { class: "pf-card pf-customer-summary__card pf-customer-summary__card--soft",
                        span { class: "pf-label-sm", "Repeat Rate" }
                        span { class: "pf-headline-md pf-tabular-nums", "{MOCK_CUSTOMER_SUMMARY.repeat_rate_percent}%" }
                    }
                }

                if filtered_customers.is_empty() {
                    section { class: "pf-empty-state",
                        span { class: "material-symbols-outlined pf-empty-state__icon", aria_hidden: "true", "person_search" }
                        h2 { class: "pf-title-md", "No customers found" }
                        p { class: "pf-body-sm pf-muted", "Check the spelling or add a new customer profile." }
                    }
                } else {
                    section { class: "pf-customer-list", aria_label: "Customer directory",
                        for customer in filtered_customers.iter() {
                            article { class: "pf-card pf-card--elevated pf-customer-card",
                                div { class: "pf-customer-card__identity",
                                    div { class: "{customer.avatar_class}",
                                        span { class: "pf-label-lg", "{customer.initials}" }
                                    }
                                    div { class: "pf-customer-card__details",
                                        h2 { class: "pf-title-md", "{customer.name}" }
                                        p { class: "pf-body-sm pf-muted pf-tabular-nums", "{customer.phone} · {customer.orders}" }
                                    }
                                }
                                div { class: "pf-customer-card__total",
                                    p { class: "pf-label-lg pf-tabular-nums", "{customer.total}" }
                                    p { class: "pf-body-sm pf-muted", "Total" }
                                }
                                span { class: "material-symbols-outlined pf-muted", aria_hidden: "true", "chevron_right" }
                            }
                        }
                    }
                }
            }
            }
            BottomNav { current: NavigationTab::Customers }
        }
    }
}
