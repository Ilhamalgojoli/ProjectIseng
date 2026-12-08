use super::model::{Customer, CustomerSummary};

pub const MOCK_CUSTOMERS: [Customer; 4] = [
    Customer {
        name: "Elena Rostova",
        initials: "ER",
        phone: "(415) 555-0194",
        orders: "18 orders",
        total: "$642",
        searchable: "elena rostova 415 555 0194",
        avatar_class: "pf-avatar pf-avatar--primary",
    },
    Customer {
        name: "Marcus Vance",
        initials: "MV",
        phone: "(415) 555-0142",
        orders: "12 orders",
        total: "$518",
        searchable: "marcus vance 415 555 0142",
        avatar_class: "pf-avatar pf-avatar--soft",
    },
    Customer {
        name: "Priya Nair",
        initials: "PN",
        phone: "(415) 555-0187",
        orders: "9 orders",
        total: "$284",
        searchable: "priya nair 415 555 0187",
        avatar_class: "pf-avatar pf-avatar--soft",
    },
    Customer {
        name: "David Kim",
        initials: "DK",
        phone: "(415) 555-0163",
        orders: "24 orders",
        total: "$910",
        searchable: "david kim 415 555 0163",
        avatar_class: "pf-avatar pf-avatar--soft",
    },
];

pub const MOCK_CUSTOMER_SUMMARY: CustomerSummary = CustomerSummary {
    total_customers: 318,
    repeat_rate_percent: 74,
};
