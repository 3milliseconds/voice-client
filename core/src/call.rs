use crate::{VoiceError, VoiceResult};
use std::ptr;
use tracing::{debug, info, warn};
use voice_ffi::{
    check_status, pjsip_inv_end_session, pjsip_inv_invite, pjsip_inv_send_msg,
    pjsip_inv_session, pjsip_tx_data,
};

#[derive(Debug)]
pub struct Call {
    call_id: String,
    remote_number: String,
    local_number: String,
    state: CallState,
    start_time: Option<std::time::Instant>,
    inv_session: Option<*mut pjsip_inv_session>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CallState {
    Initializing,
    Inviting,
    Ringing,
    Connected,
    Terminated,
}

impl Call {
    pub fn new(call_id: String, remote_number: String, local_number: String) -> Self {
        debug!("Creating new call {} to {}", call_id, remote_number);

        Call {
            call_id,
            remote_number,
            local_number,
            state: CallState::Initializing,
            start_time: None,
            inv_session: None,
        }
    }

    pub fn call_id(&self) -> &str {
        &self.call_id
    }

    pub fn remote_number(&self) -> &str {
        &self.remote_number
    }

    pub fn local_number(&self) -> &str {
        &self.local_number
    }

    pub fn state(&self) -> CallState {
        self.state
    }

    pub fn set_state(&mut self, state: CallState) {
        info!(
            "Call {} state changed: {:?} -> {:?}",
            self.call_id, self.state, state
        );
        self.state = state;

        if state == CallState::Connected {
            self.start_time = Some(std::time::Instant::now());
        }
    }

    pub fn duration(&self) -> Option<std::time::Duration> {
        self.start_time.map(|t| t.elapsed())
    }

    pub fn send_invite(&mut self) -> VoiceResult<()> {
        info!("Sending INVITE for call {}", self.call_id);

        self.set_state(CallState::Inviting);

        // In a full implementation, we would:
        // 1. Create a UAC dialog via pjsip_dlg_create_uac
        // 2. Create an INVITE session via pjsip_inv_create_uac
        // 3. Create INVITE message via pjsip_inv_invite
        // 4. Send the message via pjsip_inv_send_msg

        if let Some(inv) = self.inv_session {
            unsafe {
                let mut tdata: *mut pjsip_tx_data = ptr::null_mut();
                let status = pjsip_inv_invite(inv, &mut tdata);
                check_status(status).map_err(|e| {
                    VoiceError::SipError(format!("Failed to create INVITE: status {}", e))
                })?;

                let status = pjsip_inv_send_msg(inv, tdata);
                check_status(status).map_err(|e| {
                    VoiceError::SipError(format!("Failed to send INVITE: status {}", e))
                })?;

                debug!("INVITE message sent for call {}", self.call_id);
            }
        } else {
            warn!(
                "No PJSIP session available for call {}, skipping network INVITE",
                self.call_id
            );
        }

        debug!(
            "INVITE initiated for call {} to {}",
            self.call_id, self.remote_number
        );
        Ok(())
    }

    pub fn handle_response(&mut self, status_code: u16) -> VoiceResult<()> {
        debug!(
            "Handling response {} for call {}",
            status_code, self.call_id
        );

        match status_code {
            180 | 183 => {
                self.set_state(CallState::Ringing);
            }
            200 => {
                self.set_state(CallState::Connected);
            }
            400..=699 => {
                self.set_state(CallState::Terminated);
                return Err(VoiceError::CallError(format!(
                    "Call failed with status {}",
                    status_code
                )));
            }
            _ => {}
        }

        Ok(())
    }

    pub fn terminate(&mut self) -> VoiceResult<()> {
        info!("Terminating call {}", self.call_id);

        // Send BYE if we have an active session
        if let Some(inv) = self.inv_session {
            unsafe {
                let mut tdata: *mut pjsip_tx_data = ptr::null_mut();

                // 200 = normal call clearing
                let status = pjsip_inv_end_session(inv, 200, ptr::null(), &mut tdata);
                check_status(status).map_err(|e| {
                    VoiceError::SipError(format!("Failed to create BYE: status {}", e))
                })?;

                if !tdata.is_null() {
                    let status = pjsip_inv_send_msg(inv, tdata);
                    check_status(status).map_err(|e| {
                        VoiceError::SipError(format!("Failed to send BYE: status {}", e))
                    })?;
                    debug!("BYE message sent for call {}", self.call_id);
                }
            }
            self.inv_session = None;
        } else {
            warn!(
                "No PJSIP session available for call {}, skipping network BYE",
                self.call_id
            );
        }

        self.set_state(CallState::Terminated);
        info!("Call {} terminated", self.call_id);
        Ok(())
    }
}
