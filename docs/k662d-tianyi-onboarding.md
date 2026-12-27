# K662d on Tianyi TYFZA1 (third-party OLT)

Only for devices you legally own, on your own LAN. Risk is yours.

## Build
--no-default-features \
--features platform-tianyi-tyfza1,all-devices,acs,acs-bridge,mqtt,mqtt-bridge
Use `RUSTFLAGS='-C target-feature=-crt-static -C link-arg=-dynamic'` with
`cargo zigbuild --target aarch64-unknown-linux-musl`. The gnu static build
segfaults. Verify a new binary in foreground with `timeout 8 ./fttrd` before
installing (the "optical hardware is owned by fttrd" exit=1 is expected).

## Runtime shape

- `omci_adapter=generic`, `provisioning_adapter=hwtc-k662d-hw`,
  `bootstrap_adapter=omci-acs`
- management network owns DHCP option 43 (`01:len:ACS-URL`, hex with `:`
  separators, URL <= 255 bytes); `plan_resources` treats 43 as owned
- `k662d_redirect` ACS bridge on `br-tr069`, ACS listener `/cwmp`
- `K662D_CONTRACT` resolves via `cwmp_ids::HWTC_K662D`; identity is checked
  with a narrow-mask GET on ME 257 (`equipment_id == "K662d"`) and ME 256
  VendorId `HWTC`. A wide-mask GET can legitimately return result 9 on HWTC
  ONUs; that must not be read as "absent".

Credentials, LAN addresses, lease MACs and CWMP passwords are deliberately
omitted here; configure them locally.

## Required ONU-side override (fixes the periodic red light)

K662d firmware checks the peer OLT type after entering O5. With a
third-party OLT it never gets the vendor-specific reply, so `/bin/omci`
runs `OMCI_PRO_FttrOltTypeCheckTimer`, times out and executes
`Close Optic and keep silent 5 min` -> reopen -> re-range. That produces a
~301 s online / ~299 s offline square wave and `left O5 (status=0x00bf0000)`
on the OLT. The optical link itself is healthy; the ONU switches to Wi-Fi
uplink backup during the silent window.

The gate is `FT_FTTR_EDGE_PON_CTL`: baseline
`/etc/wap/ft/amp/base_amp_ft.cfg` sets it to 0, while the customization
layer `/etc/wap/customize/common/fttredge_ft_ap.cfg` sets it to 1.
Override it back on the ONU:
append to /mnt/jffs2/hw_hardinfo_feature:
feature.name = "FT_FTTR_EDGE_PON_CTL" feature.enable="0" feature.attribute="1"
cfgreserve, then reboot the ONU
Verify with `grep -i 'FT_FTTR_EDGE_PON_CTL' /proc/wap_proc/feature`
(expect `0 1 5684`). Keep `hw_hardinfo_feature.bak` for rollback; do not
edit `/etc/wap/` (squashfs, read-only).

## Paths already disproved — do not retry

- FPGA `REG_GPON_DISC_PERIOD` (0x40005) 2 -> 1, `REG_GPON_CTRL`
- broadcasting `PloamFrame::serial_number_mask()` after deactivate
- `fttrctl optical off/on` TX pulse, logread watchdog
- nodrop patch in `poll_slot_with_cache` (keep `online_o5` on stale latch)
- generic-board boardinfo / SmartLink feature / `AutoSelectSlaveApUpPort`
- OMCI `OnuSurvivalTime` (write:false, power-loss holdover), ANI-G
  SF/SD thresholds, `ArcInterval`

`0x408FF` clears within 3 s of `left O5` and stays silent for 299 s with
no precursor; `0x40006` stays 3. Rust polls at 500 ms with a 10 s hold
clear — there is no 300 s timer on the OLT side.
