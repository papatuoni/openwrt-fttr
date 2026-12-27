use crate::cwmp::{contract::*, vendor::hw};

// Preserve existing HWTC WAN/WLAN behavior. Binding remains unavailable.
pub const CONTRACT: Contract = Contract {
    id: fttr_core::cwmp_ids::HWTC,
    writes_verified: true,
    wlan: TR098_WLAN,
    capability_groups: Capabilities {
        wan: Support::Supported,
        wlan: Support::Supported,
        binding: Support::Unverified,
    },
    ..hw::BASE
};

// V152 exposes individual unsignedInt 0/1 switches, not a reference string.
pub const V152_CONTRACT: Contract = Contract {
    id: fttr_core::cwmp_ids::HWTC_V152,
    references: Some(ReferenceEncoding::EndpointFlags {
        lan: &[
            unsigned(connection("X_HW_LANBIND.Lan1Enable")),
            unsigned(connection("X_HW_LANBIND.Lan2Enable")),
            unsigned(connection("X_HW_LANBIND.Lan3Enable")),
            unsigned(connection("X_HW_LANBIND.Lan4Enable")),
        ],
        wlan: &[
            unsigned(connection("X_HW_LANBIND.SSID1Enable")),
            unsigned(connection("X_HW_LANBIND.SSID2Enable")),
            unsigned(connection("X_HW_LANBIND.SSID3Enable")),
            unsigned(connection("X_HW_LANBIND.SSID4Enable")),
            unsigned(connection("X_HW_LANBIND.SSID5Enable")),
            unsigned(connection("X_HW_LANBIND.SSID6Enable")),
            unsigned(connection("X_HW_LANBIND.SSID7Enable")),
            unsigned(connection("X_HW_LANBIND.SSID8Enable")),
        ],
    }),
    wan: WanContract {
        binding: Some(unsigned(connection("X_HW_LANBIND.Lan1Enable"))),
        ..CONTRACT.wan
    },
    capability_groups: Capabilities {
        binding: Support::Supported,
        ..CONTRACT.capability_groups
    },
    ..CONTRACT
};

// K155-11 is a pure bridge FTTR sub-gateway with hardware-bridged SSIDs; no LAN/SSID binding switches.
pub const K155_CONTRACT: Contract = Contract {
    id: fttr_core::cwmp_ids::HWTC_K155,
    writes_verified: true,
    wlan: TR098_WLAN,
    capability_groups: Capabilities {
        wan: Support::Supported,
        wlan: Support::Supported,
        binding: Support::Unsupported,
    },
    ..hw::BASE
};

// K662d FTTR sub-gateway. Identity is corroborated by ME 257 equipment_id
// "K662d" and CWMP ProductClass "K662d"; the hex CPE SerialNumber matches the
// HWTC vendor-code rule in devices::matches_cwmp_adapter. Reuse the verified
// HWTC 2.4G/5G SSID instance map so the ACS can actually write WLAN, and keep
// binding unverified: no LAN/SSID binding evidence exists for this model.
pub const K662D_CONTRACT: Contract = Contract {
    id: fttr_core::cwmp_ids::HWTC_K662D,
    writes_verified: true,
    wlan: WlanContract {
        radio_slots: TR098_SLOTS,
        ..hw::BASE.wlan
    },
    capability_groups: Capabilities {
        wan: Support::Supported,
        wlan: Support::Supported,
        binding: Support::Unverified,
    },
    ..hw::BASE
};
