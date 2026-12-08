use crate::components::navigation::bottom_nav::{BottomNav, NavigationTab};
use crate::features::profile::data::{
    MOCK_MANAGER_PROFILE, MOCK_NOTIFICATION_PREFERENCES, MOCK_STORE_INFO,
};
use crate::layouts::main_layout::TopAppBar;
use dioxus::prelude::*;

#[component]
pub fn Profile() -> Element {
    let transition_direction = use_context::<Signal<i8>>();
    let transition_class = if transition_direction() < 0 {
        "pf-slide-in-from-left"
    } else {
        "pf-slide-in-from-right"
    };
    let mut ready_alerts = use_signal(|| MOCK_NOTIFICATION_PREFERENCES.order_ready_alerts);
    let mut revenue_summary = use_signal(|| MOCK_NOTIFICATION_PREFERENCES.daily_revenue_summary);

    rsx! {
        div { class: "pf-page-screen",
            div { class: "pf-page-transition {transition_class}",
                TopAppBar { title: "Profile".to_string() }
                main { class: "pf-main-content pf-main-content--spacious",
                section { class: "pf-card pf-card--elevated pf-profile-identity",
                    div { class: "pf-profile-avatar", "{MOCK_MANAGER_PROFILE.initials}" }
                    div { class: "pf-profile-identity__details",
                        h2 { class: "pf-title-md", "{MOCK_MANAGER_PROFILE.full_name}" }
                        p { class: "pf-body-sm pf-muted", "{MOCK_MANAGER_PROFILE.role} · {MOCK_MANAGER_PROFILE.email}" }
                    }
                    button {
                        class: "pf-icon-button pf-icon-button--soft",
                        r#type: "button",
                        aria_label: "Edit profile",
                        span { class: "material-symbols-outlined", aria_hidden: "true", "edit" }
                    }
                }

                section { class: "pf-settings-section",
                    h3 { class: "pf-label-md pf-muted", "Store Information" }
                    div { class: "pf-card pf-settings-list",
                        button { class: "pf-setting-row", r#type: "button",
                            div { class: "pf-setting-row__content",
                                span { class: "material-symbols-outlined pf-icon-secondary", aria_hidden: "true", "storefront" }
                                div {
                                    p { class: "pf-label-lg", "{MOCK_STORE_INFO.brand} {MOCK_STORE_INFO.location}" }
                                    p { class: "pf-body-sm pf-muted", "{MOCK_STORE_INFO.address}" }
                                }
                            }
                            span { class: "material-symbols-outlined pf-muted", aria_hidden: "true", "chevron_right" }
                        }
                        button { class: "pf-setting-row", r#type: "button",
                            div { class: "pf-setting-row__content",
                                span { class: "material-symbols-outlined pf-icon-secondary", aria_hidden: "true", "receipt" }
                                div {
                                    p { class: "pf-label-lg", "Transactions & Payouts" }
                                    p { class: "pf-body-sm pf-muted", "View payment ledger & daily totals" }
                                }
                            }
                            span { class: "material-symbols-outlined pf-muted", aria_hidden: "true", "chevron_right" }
                        }
                    }
                }

                section { class: "pf-settings-section",
                    h3 { class: "pf-label-md pf-muted", "Notification Preferences" }
                    div { class: "pf-card pf-settings-list",
                        label { class: "pf-setting-row pf-setting-row--toggle",
                            div {
                                p { class: "pf-label-lg", "Order Ready Alerts" }
                                p { class: "pf-body-sm pf-muted", "Push alert when wash cycle completes" }
                            }
                            input {
                                class: "pf-switch",
                                r#type: "checkbox",
                                checked: ready_alerts(),
                                aria_label: "Order Ready Alerts",
                                onchange: move |_| ready_alerts.set(!ready_alerts()),
                            }
                        }
                        label { class: "pf-setting-row pf-setting-row--toggle",
                            div {
                                p { class: "pf-label-lg", "Daily Revenue Summary" }
                                p { class: "pf-body-sm pf-muted", "Send closing shift report at 8:00 PM" }
                            }
                            input {
                                class: "pf-switch",
                                r#type: "checkbox",
                                checked: revenue_summary(),
                                aria_label: "Daily Revenue Summary",
                                onchange: move |_| revenue_summary.set(!revenue_summary()),
                            }
                        }
                    }
                }

                section { class: "pf-settings-section",
                    h3 { class: "pf-label-md pf-muted", "Account Settings" }
                    div { class: "pf-card pf-settings-list",
                        button { class: "pf-setting-row", r#type: "button",
                            div { class: "pf-setting-row__content",
                                span { class: "material-symbols-outlined pf-muted", aria_hidden: "true", "lock" }
                                span { class: "pf-label-lg", "Change Password" }
                            }
                            span { class: "material-symbols-outlined pf-muted", aria_hidden: "true", "chevron_right" }
                        }
                        button { class: "pf-setting-row", r#type: "button",
                            div { class: "pf-setting-row__content",
                                span { class: "material-symbols-outlined pf-muted", aria_hidden: "true", "print" }
                                span { class: "pf-label-lg", "Receipt Printer Setup" }
                            }
                            span { class: "material-symbols-outlined pf-muted", aria_hidden: "true", "chevron_right" }
                        }
                    }
                    button { class: "pf-button pf-button--destructive",
                        r#type: "button",
                        span { class: "material-symbols-outlined", aria_hidden: "true", "logout" }
                        "Log Out"
                    }
                }
            }
            }
            BottomNav { current: NavigationTab::Profile }
        }
    }
}
