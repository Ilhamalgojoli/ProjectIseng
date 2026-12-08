//! Order domain models.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Order {
    pub customer: &'static str,
    pub id: &'static str,
    pub status: &'static str,
    pub status_label: &'static str,
    pub service: &'static str,
    pub price: &'static str,
    pub searchable: &'static str,
}
