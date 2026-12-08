use dioxus::prelude::*;

/// Renders the PressFlow washing machine icon.
#[component]
pub fn WashingIcon(class_name: String) -> Element {
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            width: "24",
            height: "24",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            class: "{class_name}",
            style: "background-color: var(--pf-primary); padding: 24px;",

            path { d: "M3 6h3" }
            path { d: "M17 6h.01" }
            rect {
                width: "18",
                height: "20",
                x: "3",
                y: "2",
                rx: "2",
            }
            circle { cx: "12", cy: "13", r: "5" }
            path { d: "M12 18a2.5 2.5 0 0 0 0-5 2.5 2.5 0 0 1 0-5" }
        }
    }
}
