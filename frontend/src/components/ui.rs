use dioxus::prelude::*;
use gloo_timers::future::TimeoutFuture;

use crate::components::icons::IconX;

#[derive(Clone, Debug, PartialEq)]
pub enum ToastKind {
    Success,
    Error,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Toast {
    pub id: u64,
    pub message: String,
    pub kind: ToastKind,
}

pub static TOASTS: GlobalSignal<Vec<Toast>> = Signal::global(Vec::new);
static NEXT_TOAST_ID: GlobalSignal<u64> = Signal::global(|| 1);

pub fn push_toast(message: impl Into<String>, kind: ToastKind) {
    let id = {
        let mut next = NEXT_TOAST_ID.write();
        let current = *next;
        *next += 1;
        current
    };

    TOASTS.write().push(Toast {
        id,
        message: message.into(),
        kind,
    });

    spawn(async move {
        TimeoutFuture::new(4000).await;
        TOASTS.write().retain(|t| t.id != id);
    });
}

pub fn toast_ok(message: impl Into<String>) {
    push_toast(message, ToastKind::Success);
}

pub fn toast_err(message: impl Into<String>) {
    push_toast(message, ToastKind::Error);
}

#[component]
pub fn ToastHost() -> Element {
    let toasts = TOASTS.read().clone();
    if toasts.is_empty() {
        return rsx! {};
    }

    rsx! {
        div { class: "toast-stack", role: "status", aria_live: "polite",
            for toast in toasts {
                div {
                    key: "{toast.id}",
                    class: match toast.kind {
                        ToastKind::Success => "toast toast-success",
                        ToastKind::Error => "toast toast-error",
                    },
                    span { "{toast.message}" }
                    button {
                        class: "toast-close",
                        r#type: "button",
                        aria_label: "Dismiss notification",
                        onclick: move |_| TOASTS.write().retain(|t| t.id != toast.id),
                        IconX { size: 14 }
                    }
                }
            }
        }
    }
}

#[component]
pub fn Modal(
    #[props(into)] title: String,
    on_close: EventHandler<()>,
    #[props(default)] wide: bool,
    children: Element,
) -> Element {
    rsx! {
        div {
            class: "modal-backdrop",
            onkeydown: move |evt| {
                if evt.key() == Key::Escape {
                    on_close.call(());
                }
            },
            onclick: move |_| on_close.call(()),
            div {
                class: if wide { "modal-card modal-wide" } else { "modal-card" },
                role: "dialog",
                aria_modal: "true",
                aria_label: "{title}",
                tabindex: "-1",
                onclick: move |evt| evt.stop_propagation(),
                div { class: "modal-header",
                    h2 { "{title}" }
                    button {
                        class: "icon-btn",
                        r#type: "button",
                        aria_label: "Close dialog",
                        onclick: move |_| on_close.call(()),
                        IconX { size: 18 }
                    }
                }
                div { class: "modal-body",
                    {children}
                }
            }
        }
    }
}

#[component]
pub fn ConfirmModal(
    #[props(into)] title: String,
    #[props(into)] message: String,
    #[props(into)] confirm_label: String,
    #[props(default)] danger: bool,
    #[props(default)] busy: bool,
    on_confirm: EventHandler<()>,
    on_cancel: EventHandler<()>,
) -> Element {
    rsx! {
        Modal { title, on_close: on_cancel,
            p { class: "confirm-message", "{message}" }
            div { class: "modal-footer",
                button {
                    class: "btn btn-secondary",
                    r#type: "button",
                    disabled: busy,
                    onclick: move |_| on_cancel.call(()),
                    "Cancel"
                }
                button {
                    class: if danger { "btn btn-danger" } else { "btn" },
                    r#type: "button",
                    disabled: busy,
                    onclick: move |_| on_confirm.call(()),
                    if busy { "Working..." } else { "{confirm_label}" }
                }
            }
        }
    }
}

#[component]
pub fn Pill(#[props(into)] label: String, #[props(default)] tone: String) -> Element {
    let class_name = if tone.is_empty() {
        format!("pill pill-{}", slug(&label))
    } else {
        format!("pill pill-{tone}")
    };

    rsx! {
        span { class: "{class_name}", "{label}" }
    }
}

fn slug(value: &str) -> String {
    value.trim().to_lowercase().replace(' ', "-")
}

#[component]
pub fn LoadingState(#[props(default = "Loading...".to_string(), into)] label: String) -> Element {
    rsx! {
        div { class: "state-box", role: "status",
            div { class: "spinner", aria_hidden: "true" }
            span { "{label}" }
        }
    }
}

#[component]
pub fn ErrorBanner(
    #[props(into)] message: String,
    #[props(default)] on_retry: Option<EventHandler<()>>,
) -> Element {
    rsx! {
        div { class: "error-banner", role: "alert",
            span { "{message}" }
            if let Some(retry) = on_retry {
                button {
                    class: "btn btn-secondary btn-sm",
                    r#type: "button",
                    onclick: move |_| retry.call(()),
                    "Retry"
                }
            }
        }
    }
}

#[component]
pub fn EmptyState(
    #[props(into)] title: String,
    #[props(into)] description: String,
    children: Element,
) -> Element {
    rsx! {
        div { class: "empty-state",
            h3 { "{title}" }
            p { "{description}" }
            div { class: "empty-actions", {children} }
        }
    }
}

#[component]
pub fn PageHeader(
    #[props(into)] title: String,
    #[props(default, into)] subtitle: String,
    children: Element,
) -> Element {
    rsx! {
        div { class: "page-header",
            div {
                h1 { "{title}" }
                if !subtitle.is_empty() {
                    p { class: "page-subtitle", "{subtitle}" }
                }
            }
            div { class: "page-actions", {children} }
        }
    }
}
