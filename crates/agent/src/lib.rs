// SPDX-License-Identifier: Apache-2.0
//! `velarx-agent`: runs an AI agent in a velarx sandbox.  The sandbox has no
//! network and no secret; one process outside of it, the broker, adds the
//! secrets to the calls that the policy allows and records each of them.  The
//! run ends with a signed receipt.

pub mod policy;
pub mod tree;

pub type Res<T> = Result<T, String>;

pub(crate) fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}
