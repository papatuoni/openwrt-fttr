use crate::controller::business::verify;
use crate::pon_engine::omci::OmciSession;
use std::{
    io,
    sync::{atomic::AtomicBool, Arc},
};

/// K662d sub-gateway service entry point.
///
/// The model keeps the HWTC vendor bridge topology, but its own identity is
/// checked against ME 257 before any profile write, so a mismatched ONU never
/// receives the K662d contract or the K662d-specific OMCI policy.
pub fn configure(
    platform: crate::platform::context::PlatformContext,
    id: u8,
    cancellation: Option<Arc<AtomicBool>>,
) -> io::Result<()> {
    super::super::service::configure_profile(
        platform,
        id,
        cancellation,
        super::super::Profile::K662d,
    )
}

/// ME 257 equipment_id on the K662d reads back as "K662d" (same string as the
/// CWMP ProductClass). Use a narrow mask: a wide-mask GET can legitimately
/// return result 9 on HWTC ONUs, which must never be read as "absent".
pub(in crate::devices::hwtc) fn verify_identity(session: &mut OmciSession) -> io::Result<()> {
    let equipment = session.get(257, 0, 0x8000)?;
    let bytes = equipment
        .payload
        .get(3..23)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "short ME 257 equipment_id"))?;
    let end = bytes
        .iter()
        .position(|b| *b == 0 || *b == 0xff)
        .unwrap_or(bytes.len());
    if bytes[..end] != *b"K662d" {
        return Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "K662d identity required",
        ));
    }
    // Re-check the ONU-G vendor with the same narrow evidence path used by the
    // standard profile; PLOAM vendor code and ME 256 VendorId are distinct.
    verify(session, 256, 0, 0x8000, b"HWTC")?;
    Ok(())
}
