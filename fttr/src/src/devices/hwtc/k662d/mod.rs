//! K662d FTTR sub-gateway model profile.
//!
//! Identity is checked against ME 257 equipment_id (`K662d`) before any write;
//! CWMP ProductClass reports the same string and the hex CPE SerialNumber
//! satisfies the HWTC vendor-code rule. The model reuses the HWTC vendor
//! bridge topology, but its management and WLAN parameter contract lives in
//! `super::cwmp::K662D_CONTRACT` so the ACS can bootstrap and write WiFi.
pub mod service;
pub use super::cwmp::K662D_CONTRACT;
