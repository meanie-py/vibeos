//! The shipping files themselves, against a model of one endpoint (xHCI 1.2b, 4.6.6, 4.6.8, 4.6.9).
#![cfg(test)]
#![allow(dead_code)]

#[path = "../../usbxhci-rust/src/hw.rs"]
mod hw;
#[path = "../../usbxhci-rust/src/pipe_reset.rs"]
mod pipe_reset;

use hw::{CC_CONTEXT_STATE, CC_SUCCESS};
use pipe_reset::*;

const CC_BANDWIDTH: u32 = 8;

struct Model {
    state: u32,
    count: u32,
    /// Ring index: where software writes next, and where the controller reads next.
    enqueue: u32,
    dequeue: u32,
    refuse_stop: Option<u32>,
    refuse_configure: Option<u32>,
    log: Vec<&'static str>,
}

fn model(state: u32) -> Model {
    Model {
        state,
        count: 1,
        enqueue: 7,
        dequeue: 7,
        refuse_stop: None,
        refuse_configure: None,
        log: vec![],
    }
}

impl Pipe for Model {
    fn state(&mut self) -> u32 {
        self.state
    }
    fn stop(&mut self) -> u32 {
        self.log.push("stop");
        if let Some(code) = self.refuse_stop {
            return code;
        }
        if self.state != EP_STATE_RUNNING {
            return CC_CONTEXT_STATE;
        }
        self.state = EP_STATE_STOPPED;
        CC_SUCCESS
    }
    fn empty_ring(&mut self) {
        self.log.push("empty");
        assert_ne!(
            self.state, EP_STATE_RUNNING,
            "the controller may be reading the ring"
        );
        self.enqueue = 0;
    }
    fn drop_and_add(&mut self) -> u32 {
        self.log.push("drop and add");
        assert!(
            matches!(self.state, EP_STATE_STOPPED | EP_STATE_RUNNING),
            "only a stopped or an idle endpoint may be dropped"
        );
        if let Some(code) = self.refuse_configure {
            return code;
        }
        self.state = EP_STATE_RUNNING;
        self.count = 0;
        self.dequeue = self.enqueue;
        CC_SUCCESS
    }
}

#[test]
fn a_running_endpoint_starts_from_zero() {
    let mut m = model(EP_STATE_RUNNING);
    assert_eq!(restart(&mut m), Outcome::Restarted);
    assert_eq!(m.log, ["stop", "empty", "drop and add"]);
    assert_eq!((m.state, m.count), (EP_STATE_RUNNING, 0));
    assert_eq!((m.enqueue, m.dequeue), (0, 0));
}

#[test]
fn a_stopped_endpoint_starts_from_zero() {
    let mut m = model(EP_STATE_STOPPED);
    assert_eq!(restart(&mut m), Outcome::Restarted);
    assert_eq!((m.state, m.count, m.dequeue), (EP_STATE_RUNNING, 0, 0));
}

#[test]
fn a_halted_endpoint_is_left_to_reset_endpoint() {
    for state in [EP_STATE_HALTED, EP_STATE_ERROR] {
        let mut m = model(state);
        assert_eq!(restart(&mut m), Outcome::Halted);
        assert_eq!(m.log, ["stop"]);
        assert_eq!((m.state, m.enqueue), (state, 7));
    }
}

#[test]
fn an_endpoint_that_does_not_stop_keeps_its_ring() {
    let mut m = model(EP_STATE_RUNNING);
    m.refuse_stop = Some(CC_CONTEXT_STATE);
    assert!(matches!(
        restart(&mut m),
        Outcome::Failed {
            command: hw::TRB_STOP_ENDPOINT,
            ..
        }
    ));
    assert_eq!((m.log.len(), m.enqueue), (1, 7));
}

#[test]
fn a_refused_configure_is_reported() {
    let mut m = model(EP_STATE_RUNNING);
    m.refuse_configure = Some(CC_BANDWIDTH);
    assert_eq!(
        restart(&mut m),
        Outcome::Failed {
            command: hw::TRB_CONFIGURE_ENDPOINT,
            code: CC_BANDWIDTH
        }
    );
}
