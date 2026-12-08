#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Customer {
    pub name: &'static str,
    pub initials: &'static str,
    pub phone: &'static str,
    pub orders: &'static str,
    pub total: &'static str,
    pub searchable: &'static str,
    pub avatar_class: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CustomerSummary {
    pub total_customers: u32,
    pub repeat_rate_percent: u8,
}
