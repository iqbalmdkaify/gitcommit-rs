use notify::event::CreateKind;
use notify::{Config, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use std::time::{Duration, Instant};
use std::{path::Path, sync::mpsc::channel};

const WORKSPACE_PATH: &str = ".";
const DEBOUNCE_TIME_IN_MILLI: u64 = 250;

/** This function will start running until the TUI is active.
 *  Will own the exec_porcelain command originally for auto-refreshing of the
 *  changed files.
 */
pub fn watch_for_create_event() {
    let (sender, reciever) = channel();

    let mut watcher = RecommendedWatcher::new(sender, Config::default()).unwrap();

    let mut from_now: Instant = Instant::now();

    // all the file of the root dir will be watcher for events
    watcher
        .watch(Path::new(WORKSPACE_PATH), RecursiveMode::Recursive)
        .unwrap();

    // with debouncing of 250ms
    for event in reciever.iter() {
        match event {
            Err(e) => eprintln!("{e}"),
            Ok(recvd_event) if recvd_event.kind == EventKind::Create(CreateKind::File) => {
                let fired_time: Instant = Instant::now();

                if fired_time.duration_since(from_now)
                    > Duration::from_millis(DEBOUNCE_TIME_IN_MILLI)
                {
                    println!("event firing");
                    from_now = fired_time;
                }
            }
            Ok(_) => println!("other kinds probably"),
        };
    }
}
