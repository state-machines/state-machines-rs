//! Target side: links `state-machines` with no features, not even `alloc`.
//! The host-built macro has its `dynamic` feature on (see `build.rs`), and the
//! dynamic wrapper it would emit needs `alloc`: it must vanish here, since
//! this machine never asked for it, rather than fail to find `Vec`.
//!
//! Build this package on its own (`cargo build --manifest-path tests/dynamic_split/Cargo.toml`); a
//! workspace-wide build unifies features and hides the split.

use state_machines::state_machine;

state_machine! {
    name: Lamp,
    initial: Off,
    states: [Off, On],
    events {
        toggle {
            transition: { from: Off, to: On }
        }
    }
}

fn main() {
    let lamp = Lamp::new(());
    let _lamp = lamp.toggle().unwrap();
}
