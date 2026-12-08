use crate::components::navigation::bottom_nav::{BottomNav, NavigationTab};
use crate::features::dashboard::data::MOCK_DASHBOARD;
use crate::features::dashboard::model::OrderStatus;
use crate::features::profile::data::MOCK_MANAGER_PROFILE;
use crate::layouts::main_layout::TopAppBar;
use crate::routes::route::Route;
use dioxus::prelude::*;

#[component]
pub fn HomeAdmin() -> Element {
    let mut transition_direction = use_context::<Signal<i8>>();
    let transition_class = if transition_direction() < 0 {
        "pf-slide-in-from-left"
    } else {
        "pf-slide-in-from-right"
    };
    let active_order_count = MOCK_DASHBOARD
        .status_counts
        .iter()
        .map(|status| status.count)
        .sum::<u32>();

    rsx! {
        div { class: "pf-page-screen",
            div { class: "pf-page-transition {transition_class}",
                TopAppBar { title: "Dashboard".to_string() }
                main { class: "pf-main-content",
                    section { class: "pf-greeting",
                        div {
                            h2 { class: "pf-headline-md",
                                "Good morning, {MOCK_MANAGER_PROFILE.first_name}"
                            }
                            p { class: "pf-body-sm pf-muted", "{MOCK_DASHBOARD.shift_label}" }
                        }
                        Link {
                            to: Route::Orders {},
                            class: "pf-button pf-button--primary pf-button--compact",
                            onclick: move |_| transition_direction.set(1),
                            span {
                                class: "material-symbols-outlined",
                                aria_hidden: "true",
                                "add"
                            }
                            "New Order"
                        }
                    }

                    section {
                        class: "pf-kpi-grid",
                        aria_label: "Operational summary",
                        article { class: "pf-card pf-card--elevated pf-kpi-card",
                            header { class: "pf-kpi-card__header",
                                h3 { class: "pf-label-md pf-muted", "Total Orders" }
                                span {
                                    class: "material-symbols-outlined pf-icon-secondary",
                                    aria_hidden: "true",
                                    "inventory_2"
                                }
                            }
                            div {
                                p { class: "pf-headline-lg pf-tabular-nums",
                                    "{MOCK_DASHBOARD.total_orders.value}"
                                }
                                p { class: "pf-body-sm pf-success pf-tabular-nums",
                                    "{MOCK_DASHBOARD.total_orders.detail}"
                                }
                            }
                        }
                        article { class: "pf-card pf-card--elevated pf-kpi-card",
                            header { class: "pf-kpi-card__header",
                                h3 { class: "pf-label-md pf-muted", "Active Orders" }
                                span {
                                    class: "material-symbols-outlined pf-info",
                                    aria_hidden: "true",
                                    "local_laundry_service"
                                }
                            }
                            div {
                                p { class: "pf-headline-lg pf-tabular-nums",
                                    "{MOCK_DASHBOARD.active_orders.value}"
                                }
                                p { class: "pf-body-sm pf-muted pf-tabular-nums",
                                    "{MOCK_DASHBOARD.active_orders.detail}"
                                }
                            }
                        }
                        article { class: "pf-card pf-card--elevated pf-kpi-card",
                            header { class: "pf-kpi-card__header",
                                h3 { class: "pf-label-md pf-muted", "Completed" }
                                span {
                                    class: "material-symbols-outlined pf-success",
                                    aria_hidden: "true",
                                    "check_circle"
                                }
                            }
                            div {
                                p { class: "pf-headline-lg pf-tabular-nums",
                                    "{MOCK_DASHBOARD.completed_orders.value}"
                                }
                                p { class: "pf-body-sm pf-muted pf-tabular-nums",
                                    "{MOCK_DASHBOARD.completed_orders.detail}"
                                }
                            }
                        }
                        article { class: "pf-card pf-kpi-card pf-kpi-card--primary",
                            header { class: "pf-kpi-card__header",
                                h3 { class: "pf-label-md pf-on-primary-container",
                                    "Revenue"
                                }
                                span {
                                    class: "material-symbols-outlined pf-on-primary-container",
                                    aria_hidden: "true",
                                    "payments"
                                }
                            }
                            div {
                                p { class: "pf-headline-lg pf-tabular-nums",
                                    "{MOCK_DASHBOARD.revenue.value}"
                                }
                                p { class: "pf-body-sm pf-on-primary-container pf-tabular-nums",
                                    "{MOCK_DASHBOARD.revenue.detail}"
                                }
                            }
                        }
                    }

                    section { class: "pf-content-section",
                        h3 { class: "pf-title-md", "Quick Actions" }
                        div { class: "pf-quick-actions",
                            Link {
                                to: Route::Orders {},
                                class: "pf-quick-action is-primary",
                                onclick: move |_| transition_direction.set(1),
                                span {
                                    class: "material-symbols-outlined",
                                    aria_hidden: "true",
                                    "add_shopping_cart"
                                }
                                span { class: "pf-label-sm", "Create Order" }
                            }
                            Link {
                                to: Route::Customers {},
                                class: "pf-quick-action",
                                onclick: move |_| transition_direction.set(1),
                                span {
                                    class: "material-symbols-outlined",
                                    aria_hidden: "true",
                                    "person_add"
                                }
                                span { class: "pf-label-sm", "Add Customer" }
                            }
                            button { class: "pf-quick-action", r#type: "button",
                                span {
                                    class: "material-symbols-outlined",
                                    aria_hidden: "true",
                                    "qr_code_scanner"
                                }
                                span { class: "pf-label-sm", "Scan Tag" }
                            }
                        }
                    }

                    section { class: "pf-card pf-card--elevated pf-content-card",
                        div { class: "pf-section-heading",
                            h3 { class: "pf-title-md", "Order Status Overview" }
                            span { class: "pf-label-sm pf-muted pf-tabular-nums",
                                "{active_order_count} active"
                            }
                        }
                        div { class: "pf-status-grid",
                            for status in MOCK_DASHBOARD.status_counts.iter() {
                                div {
                                    class: match status.status {
                                        OrderStatus::Pending => "pf-status-tile pf-status-tile--pending",
                                        OrderStatus::Washing => "pf-status-tile pf-status-tile--washing",
                                        OrderStatus::Ready => "pf-status-tile pf-status-tile--ready",
                                    },
                                    span { class: "pf-label-sm",
                                        match status.status {
                                            OrderStatus::Pending => "Pending",
                                            OrderStatus::Washing => "Washing",
                                            OrderStatus::Ready => "Ready",
                                        }
                                    }
                                    span { class: "pf-headline-md pf-tabular-nums", "{status.count}" }
                                }
                            }
                        }
                    }

                    section { class: "pf-card pf-card--elevated pf-content-card",
                        div { class: "pf-section-heading",
                            div {
                                h3 { class: "pf-title-md", "Weekly Revenue" }
                                p { class: "pf-body-sm pf-muted", "Last 7 days" }
                            }
                            span { class: "pf-title-md pf-primary pf-tabular-nums",
                                "{MOCK_DASHBOARD.weekly_revenue_total}"
                            }
                        }
                        div {
                            class: "pf-revenue-chart",
                            aria_label: "Weekly revenue chart",
                            for bar in MOCK_DASHBOARD.weekly_revenue_bars.iter() {
                                div { class: "pf-chart-column",
                                    div {
                                        class: if bar.is_today { "pf-chart-bar pf-chart-bar--today" } else { "pf-chart-bar" },
                                        style: "height: {bar.height_px}px;",
                                    }
                                    span { class: if bar.is_today { "pf-label-sm pf-primary" } else { "pf-label-sm pf-muted" },
                                        "{bar.day}"
                                    }
                                }
                            }
                        }
                    }

                    section { class: "pf-content-section",
                        div { class: "pf-section-heading",
                            h3 { class: "pf-title-md", "Recent Transactions" }
                            Link {
                                to: Route::Orders {},
                                class: "pf-text-link pf-label-md",
                                onclick: move |_| transition_direction.set(1),
                                "View All"
                            }
                        }
                        for transaction in MOCK_DASHBOARD.recent_transactions.iter() {
                            article { class: "pf-card pf-card--elevated pf-transaction",
                                div { class: "pf-transaction__customer",
                                    div { class: "pf-transaction__icon",
                                        span {
                                            class: "material-symbols-outlined",
                                            aria_hidden: "true",
                                            "{transaction.icon}"
                                        }
                                    }
                                    div {
                                        h4 { class: "pf-label-lg", "{transaction.customer}" }
                                        p { class: "pf-body-sm pf-muted",
                                            "{transaction.order_id} · {transaction.payment_method} · {transaction.time}"
                                        }
                                    }
                                }
                                div { class: "pf-transaction__amount",
                                    p { class: "pf-label-lg pf-tabular-nums", "{transaction.amount}" }
                                    span { class: "pf-payment-badge pf-payment-badge--paid",
                                        "{transaction.payment_status}"
                                    }
                                }
                            }
                        }
                    }
                }
            }
            BottomNav { current: NavigationTab::Dashboard }
        }
    }
}
