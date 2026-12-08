use super::model::Order;

pub const MOCK_ORDERS: [Order; 5] = [
    Order {
        customer: "Elena Rostova",
        id: "#PF-4821",
        status: "washing",
        status_label: "Washing",
        service: "Wash & Fold · 6.5 kg",
        price: "$32.50",
        searchable: "elena rostova #pf-4821",
    },
    Order {
        customer: "Marcus Vance",
        id: "#PF-4819",
        status: "ready",
        status_label: "Ready",
        service: "Dry Cleaning · 4 items",
        price: "$48.00",
        searchable: "marcus vance #pf-4819",
    },
    Order {
        customer: "Priya Nair",
        id: "#PF-4822",
        status: "pending",
        status_label: "Pending",
        service: "Express Ironing · 8 pcs",
        price: "$24.00",
        searchable: "priya nair #pf-4822",
    },
    Order {
        customer: "David Kim",
        id: "#PF-4820",
        status: "washing",
        status_label: "Washing",
        service: "Bedding & Duvet · 9.0 kg",
        price: "$54.00",
        searchable: "david kim #pf-4820",
    },
    Order {
        customer: "Sarah Jenkins",
        id: "#PF-4814",
        status: "completed",
        status_label: "Completed",
        service: "Wash & Fold · 4.2 kg",
        price: "$21.00",
        searchable: "sarah jenkins #pf-4814",
    },
];
