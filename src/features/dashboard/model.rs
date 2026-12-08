#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DashboardMetric {
    pub value: &'static str,
    pub detail: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OrderStatus {
    Pending,
    Washing,
    Ready,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OrderStatusCount {
    pub status: OrderStatus,
    pub count: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WeeklyRevenueBar {
    pub day: &'static str,
    pub height_px: u16,
    pub is_today: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RecentTransaction {
    pub customer: &'static str,
    pub order_id: &'static str,
    pub payment_method: &'static str,
    pub time: &'static str,
    pub amount: &'static str,
    pub icon: &'static str,
    pub payment_status: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DashboardData {
    pub shift_label: &'static str,
    pub total_orders: DashboardMetric,
    pub active_orders: DashboardMetric,
    pub completed_orders: DashboardMetric,
    pub revenue: DashboardMetric,
    pub status_counts: [OrderStatusCount; 3],
    pub weekly_revenue_total: &'static str,
    pub weekly_revenue_bars: [WeeklyRevenueBar; 7],
    pub recent_transactions: [RecentTransaction; 2],
}
