#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ManagerProfile {
    pub full_name: &'static str,
    pub first_name: &'static str,
    pub initials: &'static str,
    pub role: &'static str,
    pub email: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StoreInfo {
    pub brand: &'static str,
    pub location: &'static str,
    pub address: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NotificationPreferences {
    pub has_unread_alerts: bool,
    pub order_ready_alerts: bool,
    pub daily_revenue_summary: bool,
}
