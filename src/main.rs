use dioxus::{core::Task, prelude::*};

fn main() {
    dioxus::launch(App);
}

async fn start_timer(
    mut remaining: Signal<String>,
    seconds: u64,
    mut is_running: Signal<bool>,
    mut task: Signal<Option<Task>>,
) {
    is_running.set(true);
    for seconds_left in (1..=seconds).rev() {
        remaining.set(seconds_left.to_string());
        tokio::time::sleep(std::time::Duration::from_secs(1)).await;
    }
    remaining.set("Time's up. You can set time again".to_string());
    is_running.set(false);
    task.set(None);
}

#[component]
fn App() -> Element {
    let mut remaining = use_signal(|| "Set time".to_string());
    let mut task = use_signal(|| None::<Task>);
    let mut is_running = use_signal(|| false);

    rsx! {
        div {
            h1 { "{remaining}" }

            button {
                onclick: move |_| {
                    let t = spawn(async move {
                    start_timer(remaining, 60, is_running, task).await;
                    });
                    task.set(Some(t))
                },
                disabled: is_running(),
                "Start"
            }

            button {
                onclick: move |_| {
                    if let Some(t) = task.peek().as_ref() {
                        t.cancel();
                    }
                    task.set(None);
                    is_running.set(false);
                    remaining.set("Stopped. You can set time again".to_string());
                },
                disabled: !is_running(),
                "Stop"
            }
        }
    }
}
