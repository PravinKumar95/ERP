use dioxus::prelude::*;

#[component]
pub fn Logo(#[props(default = "h-8 w-8".to_string())] class: String) -> Element {
    rsx! {
        div {
            class: "{class} rounded-lg bg-blue-600 text-white flex items-center justify-center font-bold text-sm select-none shrink-0",
            "E"
        }
    }
}
