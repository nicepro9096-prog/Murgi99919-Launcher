use freya::prelude::*;
use sysinfo::{Pid, ProcessesToUpdate, System};

/// This displays the launcher's RSS, not the game's memory consumption.
#[derive(PartialEq)]
pub(crate) struct AdminMemoryHud;

impl Component for AdminMemoryHud {
    fn render(&self) -> impl IntoElement {
        let mut memory = use_state(|| None::<u64>);
        use_hook(move || {
            spawn(async move {
                let pid = Pid::from_u32(std::process::id());
                let mut system = System::new();
                loop {
                    system.refresh_processes(ProcessesToUpdate::Some(&[pid]), true);
                    let used = system.process(pid).map(|process| process.memory() / (1024 * 1024));
                    memory.set(used);
                    tokio::time::sleep(std::time::Duration::from_secs(2)).await;
                }
            });
        });
        let text = match *memory.read() {
            Some(mb) => format!("Launcher memory: {mb} MiB"),
            None => "Launcher memory: unavailable".to_string(),
        };
        rect().position(Position::new_global().top(64.).right(12.))
            .layer(Layer::OverlayLevel(4)).padding(Gaps::new_all(8.))
            .background(Color::from_af32rgb(0.9, 18, 18, 22))
            .corner_radius(crate::theme::rounded(8.))
            .child(label().text(text).font_size(crate::theme::text_size(12.)).color(Color::WHITE))
            .into_element()
    }
}
