use super::model::{
    DashboardData, DashboardMetric, OrderStatus, OrderStatusCount, RecentTransaction,
    WeeklyRevenueBar,
};

pub const MOCK_DASHBOARD: DashboardData = DashboardData {
    shift_label: "Sun, Dec 6 · Shift 1",
    total_orders: DashboardMetric {
        value: "142",
        detail: "+12% this week",
    },
    active_orders: DashboardMetric {
        value: "28",
        detail: "6 ready for pickup",
    },
    completed_orders: DashboardMetric {
        value: "114",
        detail: "98.4% on time",
    },
    revenue: DashboardMetric {
        value: "$1,842",
        detail: "Today · 19 paid",
    },
    status_counts: [
        OrderStatusCount {
            status: OrderStatus::Pending,
            count: 8,
        },
        OrderStatusCount {
            status: OrderStatus::Washing,
            count: 14,
        },
        OrderStatusCount {
            status: OrderStatus::Ready,
            count: 6,
        },
    ],
    weekly_revenue_total: "$9,420",
    weekly_revenue_bars: [
        WeeklyRevenueBar {
            day: "M",
            height_px: 48,
            is_today: false,
        },
        WeeklyRevenueBar {
            day: "T",
            height_px: 64,
            is_today: false,
        },
        WeeklyRevenueBar {
            day: "W",
            height_px: 56,
            is_today: false,
        },
        WeeklyRevenueBar {
            day: "T",
            height_px: 80,
            is_today: false,
        },
        WeeklyRevenueBar {
            day: "F",
            height_px: 64,
            is_today: false,
        },
        WeeklyRevenueBar {
            day: "S",
            height_px: 96,
            is_today: false,
        },
        WeeklyRevenueBar {
            day: "S",
            height_px: 80,
            is_today: true,
        },
    ],
    recent_transactions: [
        RecentTransaction {
            customer: "Elena Rostova",
            order_id: "#PF-4821",
            payment_method: "Card",
            time: "10:42 AM",
            amount: "$32.50",
            icon: "credit_card",
            payment_status: "Paid",
        },
        RecentTransaction {
            customer: "Marcus Vance",
            order_id: "#PF-4819",
            payment_method: "Cash",
            time: "09:15 AM",
            amount: "$48.00",
            icon: "account_balance_wallet",
            payment_status: "Paid",
        },
    ],
};
