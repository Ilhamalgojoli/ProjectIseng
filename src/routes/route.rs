use crate::layouts::main_layout::MainLayout;
use crate::pages::customers::Customers;
use crate::pages::home_admin::HomeAdmin;
use crate::pages::orders::Orders;
use crate::pages::profile::Profile;
use dioxus::prelude::*;

#[derive(Debug, Clone, Routable, PartialEq)]
#[rustfmt::skip]
pub enum Route {
    #[layout(MainLayout)]
    #[route("/")]
    HomeAdmin {},
    #[route("/orders")]
    Orders {},
    #[route("/customers")]
    Customers {},
    #[route("/profile")]
    Profile {},
}
