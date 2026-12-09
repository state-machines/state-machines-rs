//! Host side: links `state-machines` with `dynamic`, so every machine here
//! gets its dynamic wrapper without saying `dynamic: true`.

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
    let lamp = DynamicLamp::new(());
    assert_eq!(lamp.current_state(), LampState::Off);
}
