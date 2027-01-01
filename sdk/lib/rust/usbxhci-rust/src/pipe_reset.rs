//! Start the packet count (USB 2 data toggle, USB 3 sequence number) of an endpoint that is not
//! halted from zero again, as the device does when it gets CLEAR_FEATURE(ENDPOINT_HALT).
//!
//! Reset Endpoint is only for a halted endpoint. For any other the specification (xHCI 1.2b,
//! 4.6.8, the last note) gives this way: a Configure Endpoint command with the Drop and the Add
//! flag of the endpoint, which must be stopped, or running and idle. The Add gives the controller
//! a dequeue pointer, so the ring is emptied first and both sides begin at its start.
//!
//! No dependency on the kernel: usbxhci-pipe-test runs this file on the host against a model
//! controller.

use super::hw::{CC_CONTEXT_STATE, CC_SUCCESS, TRB_CONFIGURE_ENDPOINT, TRB_STOP_ENDPOINT};

/// Endpoint Context states (6.2.3).
pub const EP_STATE_RUNNING: u32 = 1;
pub const EP_STATE_HALTED: u32 = 2;
pub const EP_STATE_STOPPED: u32 = 3;
pub const EP_STATE_ERROR: u32 = 4;

/// The steps, each on one endpoint with no transfer queued. Commands return a completion code.
pub trait Pipe {
    fn state(&mut self) -> u32;
    fn stop(&mut self) -> u32;
    /// Only called while the controller is not using the ring.
    fn empty_ring(&mut self);
    /// Configure Endpoint with Drop and Add for this endpoint.
    fn drop_and_add(&mut self) -> u32;
}

#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    Restarted,
    /// It was halted after all: Reset Endpoint is the way, and sets the count to zero itself.
    Halted,
    Failed {
        command: u32,
        code: u32,
    },
}

pub fn restart<P: Pipe>(p: &mut P) -> Outcome {
    let code = p.stop();
    if code != CC_SUCCESS {
        // Context State Error: it was not running. Stopped is what is wanted.
        match p.state() {
            EP_STATE_STOPPED if code == CC_CONTEXT_STATE => {}
            EP_STATE_HALTED | EP_STATE_ERROR if code == CC_CONTEXT_STATE => return Outcome::Halted,
            _ => {
                return Outcome::Failed {
                    command: TRB_STOP_ENDPOINT,
                    code,
                }
            }
        }
    }
    p.empty_ring();
    match p.drop_and_add() {
        CC_SUCCESS => Outcome::Restarted,
        code => Outcome::Failed {
            command: TRB_CONFIGURE_ENDPOINT,
            code,
        },
    }
}
