use super::model::{ManagerProfile, NotificationPreferences, StoreInfo};

pub const MOCK_MANAGER_PROFILE: ManagerProfile = ManagerProfile {
    full_name: "Maya Lin",
    first_name: "Maya",
    initials: "ML",
    role: "Store Manager",
    email: "maya@pressflow.io",
};

pub const MOCK_STORE_INFO: StoreInfo = StoreInfo {
    brand: "PressFlow",
    location: "Downtown #04",
    address: "412 Market St, San Francisco, CA",
};

pub const MOCK_NOTIFICATION_PREFERENCES: NotificationPreferences = NotificationPreferences {
    has_unread_alerts: true,
    order_ready_alerts: true,
    daily_revenue_summary: true,
};
