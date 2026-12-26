use dioxus::prelude::*;
use dioxus_sdk::storage::{use_storage, LocalStorage};
use serde::Serialize;

use crate::components::button::{Button, ButtonVariant};
use crate::components::input::Input;
use crate::components::toast::{use_toast, ToastOptions};
use crate::models::Party;
use crate::services::{use_auth, use_parties};

const ADD_NEW_PARTY_VALUE: &str = "__ADD_NEW_PARTY__";

#[derive(Serialize)]
struct CreatePartyPayload {
    name: String,
    party_type: String,
    current_balance: f64,
}

#[derive(Props, Clone, PartialEq)]
pub struct PartySelectProps {
    pub value: String,
    pub filter_type: Option<String>,
    pub onchange: EventHandler<(String, String)>, // (party_id, party_name)
    #[props(default = false)]
    pub required: bool,
    #[props(default = "Select a party...".to_string())]
    pub placeholder: String,
}

#[component]
pub fn PartySelect(props: PartySelectProps) -> Element {
    let mut parties_res = use_parties();
    let api = use_auth();
    let toast_api = use_toast();
    let api_parties = parties_res.cloned().and_then(|r| r.ok()).unwrap_or_default();
    let api_missing = matches!(
        parties_res.cloned(),
        Some(Err(ref err)) if err.starts_with("HTTP 404") || err.contains("404 Not Found")
    );

    let mut custom_parties = use_storage::<LocalStorage, Vec<Party>>(
        "erp_custom_parties".to_string(),
        Vec::new,
    );
    let mut adding_new = use_signal(|| false);
    let mut is_creating = use_signal(|| false);
    let mut new_party_name = use_signal(String::new);

    let default_type = props
        .filter_type
        .clone()
        .unwrap_or_else(|| "SUPPLIER".to_string())
        .to_uppercase();

    // Merge API parties and locally saved custom parties (deduped by id or case-insensitive name).
    let mut combined: Vec<Party> = Vec::new();
    let mut push_unique = |party: Party| {
        let trimmed = party.name.trim();
        if !trimmed.is_empty()
            && !combined.iter().any(|existing| {
                (!party.id.is_empty() && existing.id == party.id)
                    || existing.name.eq_ignore_ascii_case(trimmed)
            })
        {
            combined.push(party);
        }
    };
    for p in api_parties {
        push_unique(p);
    }
    if api_missing {
        for p in custom_parties.read().iter().cloned() {
            push_unique(p);
        }
    }
    drop(push_unique);

    if !props.value.trim().is_empty()
        && !combined
            .iter()
            .any(|p| p.id == props.value || p.name.eq_ignore_ascii_case(&props.value))
    {
        combined.push(Party {
            id: String::new(),
            name: props.value.trim().to_string(),
            party_type: default_type.clone(),
            current_balance: 0.0,
            user_id: None,
            created_at: None,
        });
    }

    let filtered_parties: Vec<Party> = if let Some(ref f_type) = props.filter_type {
        let matched: Vec<Party> = combined
            .iter()
            .filter(|p| p.party_type.eq_ignore_ascii_case(f_type))
            .cloned()
            .collect();
        if matched.is_empty() {
            combined
        } else {
            matched
        }
    } else {
        combined
    };

    let mut filtered_parties = filtered_parties;
    filtered_parties.sort_by_key(|p| p.name.to_lowercase());

    let parties_for_onchange = filtered_parties.clone();
    let onchange = props.onchange;
    let default_type_for_add = default_type.clone();

    let mut commit_new_party = move || {
        if is_creating() {
            return;
        }
        let name = new_party_name().trim().to_string();
        if name.is_empty() {
            return;
        }

        if api_missing {
            let mut list = custom_parties();
            let existing = list
                .iter()
                .find(|p| p.name.eq_ignore_ascii_case(&name))
                .cloned();
            let chosen = if let Some(p) = existing {
                p
            } else {
                let created = Party {
                    id: format!("local-party-{}", chrono::Utc::now().timestamp_millis()),
                    name,
                    party_type: default_type_for_add.clone(),
                    current_balance: 0.0,
                    user_id: None,
                    created_at: None,
                };
                list.push(created.clone());
                custom_parties.set(list);
                created
            };
            onchange.call((chosen.id, chosen.name));
            new_party_name.set(String::new());
            adding_new.set(false);
            return;
        }

        let payload = CreatePartyPayload {
            name: name.clone(),
            party_type: default_type_for_add.clone(),
            current_balance: 0.0,
        };
        is_creating.set(true);
        spawn(async move {
            match api.post_json::<_, Party>("/api/parties", &payload).await {
                Ok(created) => {
                    onchange.call((created.id, created.name));
                    new_party_name.set(String::new());
                    adding_new.set(false);
                    parties_res.restart();
                    toast_api.success(
                        "Success".to_string(),
                        ToastOptions::new().description("Supplier party added."),
                    );
                }
                Err(err) => {
                    toast_api.error("Error".to_string(), ToastOptions::new().description(err));
                }
            }
            is_creating.set(false);
        });
    };

    if adding_new() {
        return rsx! {
            div { class: "flex items-center gap-2",
                div { class: "flex-1 min-w-0",
                    Input {
                        placeholder: "Enter new supplier name",
                        value: "{new_party_name}",
                        disabled: is_creating(),
                        oninput: move |e: Event<FormData>| new_party_name.set(e.value()),
                    }
                }
                Button {
                    r#type: "button",
                    disabled: is_creating(),
                    loading: is_creating(),
                    onclick: move |_| commit_new_party(),
                    "Add"
                }
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Outline,
                    disabled: is_creating(),
                    onclick: move |_| {
                        adding_new.set(false);
                        new_party_name.set(String::new());
                    },
                    "Cancel"
                }
            }
        };
    }

    rsx! {
        select {
            class: "flex h-10 w-full rounded-md border border-stone-300 dark:border-stone-700 bg-white dark:bg-stone-900 px-3 py-2 text-sm text-stone-900 dark:text-stone-100 shadow-sm focus:outline-none focus:ring-2 focus:ring-blue-500",
            value: "{props.value}",
            required: props.required,
            onchange: move |evt: Event<FormData>| {
                let selected_val = evt.value();
                if selected_val == ADD_NEW_PARTY_VALUE {
                    adding_new.set(true);
                    new_party_name.set(String::new());
                    return;
                }
                if let Some(matched) = parties_for_onchange
                    .iter()
                    .find(|p| p.id == selected_val || p.name == selected_val)
                {
                    props.onchange.call((matched.id.clone(), matched.name.clone()));
                } else {
                    props.onchange.call((String::new(), selected_val));
                }
            },
            option { value: "", disabled: props.required, "{props.placeholder}" }
            for p in filtered_parties {
                option {
                    key: "{p.id}-{p.name}",
                    value: if p.id.is_empty() { "{p.name}" } else { "{p.id}" },
                    selected: props.value == p.id || props.value.eq_ignore_ascii_case(&p.name),
                    "{p.name} ({p.party_type})"
                }
            }
            option { value: "{ADD_NEW_PARTY_VALUE}", "+ Add new party..." }
        }
    }
}
