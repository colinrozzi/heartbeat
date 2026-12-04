//! `heartbeat` — the first actor the supervisors run (doc/supervisors, experiment 0263).
//!
//! On init it starts one interval timer; on each tick it logs a numbered beat.
//! Each beat is a host call, so the actor's chain grows by a few entries a tick
//! and the supervisor relays them as `actor.events`: a running heartbeat is
//! visible in the field as its branch growing. It asks for nothing but its own
//! `self` handler and the timer, so its manifest grants nothing outside it.

#![no_std]
extern crate alloc;

use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use core::sync::atomic::{AtomicU64, Ordering};
use packr_guest::{export, import, pack_types, Value, ValueType};

packr_guest::setup_guest!();

/// Between beats, in milliseconds.
const EVERY_MS: u64 = 15_000;
/// Shown in every beat, so the field says which release is running.
const VERSION: &str = env!("CARGO_PKG_VERSION");

static BEATS: AtomicU64 = AtomicU64::new(0);
/// When init ran (timer.now), for each beat's uptime.
static STARTED: AtomicU64 = AtomicU64::new(0);

pack_types! {
    imports {
        theater:simple/self {
            log: func(msg: string),
        }
        theater:simple/timer {
            now: func() -> u64,
            set-interval: func(name: string, interval-ms: u64) -> result<string, string>,
        }
    }
    exports {
        theater:simple/actor.init: func(config: value) -> result<_, string>,
        theater:simple/timer.handle-tick: func(timer-name: string) -> result<_, string>,
    }
}

#[import(module = "theater:simple/self", name = "log")]
fn log(msg: String);
#[import(module = "theater:simple/timer", name = "now")]
fn now() -> u64;
#[import(module = "theater:simple/timer", name = "set-interval")]
fn set_interval(name: String, interval_ms: u64) -> Result<String, String>;

/// result<_, string>: ok(()) or err(why)
fn result(r: Result<(), String>) -> Value {
    let unit = Value::Tuple(alloc::vec::Vec::new());
    Value::Result {
        ok_type: unit.infer_type(),
        err_type: ValueType::String,
        value: match r {
            Ok(()) => Ok(Box::new(unit)),
            Err(e) => Err(Box::new(Value::String(e))),
        },
    }
}

#[export(name = "theater:simple/actor.init")]
fn init(_config: Value) -> Value {
    STARTED.store(now(), Ordering::Relaxed);
    log(format!("heartbeat {VERSION}: starting, a beat every {} s", EVERY_MS / 1000));
    result(set_interval(String::from("beat"), EVERY_MS).map(|_| ()))
}

#[export(name = "theater:simple/timer.handle-tick")]
fn handle_tick(_timer: String) -> Value {
    let n = BEATS.fetch_add(1, Ordering::Relaxed) + 1;
    let up = now().saturating_sub(STARTED.load(Ordering::Relaxed)) / 1000;
    log(format!("heartbeat {VERSION}: beat {n}, up {up} s"));
    result(Ok(()))
}
