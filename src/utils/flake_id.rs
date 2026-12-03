use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

const MACHINE_ID: u64 = 55;
const TIME_OFFSET: u64 = (2013 - 1970) * 31_536_000 * 1000;
const MAX_SEQ: u64 = 4095;

static FLAKE_ID: FlakeId = FlakeId::new(MACHINE_ID);

struct State {
    last_time: u64,
    seq: u64,
}

struct FlakeId {
    mid: u64,
    state: Mutex<State>,
}

impl FlakeId {
    const fn new(mid: u64) -> Self {
        Self {
            mid: mid % 1023,
            state: Mutex::new(State {
                last_time: 0,
                seq: 0,
            }),
        }
    }

    fn generate(&self) -> u64 {
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        let mut time = now_ms().max(state.last_time);

        if time == state.last_time {
            state.seq = (state.seq + 1) & MAX_SEQ;
            if state.seq == 0 {
                while time <= state.last_time {
                    std::hint::spin_loop();
                    time = now_ms();
                }
            }
        } else {
            state.seq = 0;
        }

        state.last_time = time;
        ((time - TIME_OFFSET) << 22) | (self.mid << 12) | state.seq
    }
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system clock is before 1970")
        .as_millis() as u64
}

pub fn generate_id() -> String {
    FLAKE_ID.generate().to_string()
}
