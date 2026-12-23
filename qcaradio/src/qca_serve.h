// SPDX-License-Identifier: GPL-2.0-only
/* Stage 3b-3: \\.\pipe\winawdl-radio daemon loop backed by QcaMonSession
 * (live-verified AP + vif_offload + BCN_TMPL profile on WCN7850 17CB:1107). */
#pragma once

#include "qca_mon.h"
#include "radio_link.h"

#include <atomic>
#include <cstdint>
#include <string>

namespace qca {

struct PipeDaemonConfig {
  uint16_t channel = 149;
  uint16_t width_mhz = 80;
  std::string country;
  uint32_t run_seconds = 0; /* 0 = run until Ctrl+C / stop_flag */
  std::string pipe_name = RADIO_LINK_PIPE_NAME;
  bool quiet_tx = false;
  bool tx_params_data = false;  /* experimental 0x284 (crashes on sustained 1490B TX!) */
  bool sw_retry_data = true;    /* software retry on NO_ACK (status=3) */
  uint32_t mgmt_rate_mbps = 0;  /* WMI_VDEV_PARAM_MGMT_RATE (0 = fw default, 6..54 OFDM) */
  uint32_t data_inflight = 16;  /* max concurrent DataAwdl frames in WMI_MGMT_TX */
  bool dp_tx = false;           /* Stage 4: TCL_DATA + WBM2SW_TXCOMP (HT20 2SS peer) */
  bool dp_raw = false;          /* Stage 4 diag: TX_ENCAP_TYPE=0 (RAW) */
  bool dp_encrypt_open = false; /* Stage 4 diag: ENCRYPT_TYPE=7 (OPEN) in TX bank */
  bool dp_11a = false;          /* Stage 4 diag: MODE_11A 1SS peer (celldata=1) */
  bool dp_qos = false;          /* Stage 4 perf: promote RAW data frames to QoS (0x88) */
  bool dp_addba = false;        /* Stage 4 perf: send WMI_ADDBA_SEND_CMDID(tid=0, win=64) */
  bool dp_host_addba = false;   /* Stage 4 perf: send 802.11 ADDBA Request over WMI_MGMT_TX */
  bool dp_ba_mode = false;      /* Stage 4 perf: set WMI_VDEV_PARAM_BA_MODE=3 (256) */
  bool dp_vht80 = false;        /* Stage 4 perf: start AP + peer in MODE_11AC_VHT80 2SS */
  bool dp_wmm_aggr = false;     /* Stage 4 perf: WMM EDCA + AMPDU_PER_AC + CUSTOM_AGGR + post-UP BA_MODE */
  bool dp_rx_addba = false;     /* Stage 4 perf: answer peer ADDBA-REQ + update REO queue */
  bool vdev_ibss = false;       /* Stage 4 diag: use WMI_VDEV_TYPE_IBSS(3) instead of AP(1) */
  bool vdev_sta_tdls = false;   /* Stage 4 perf: WMI_VDEV_TYPE_STA(2) + WMI_PEER_TYPE_TDLS(2) */
  bool vdev_ndi = false;        /* Stage 4 perf: WMI_VDEV_TYPE_NDI(7) + WMI_PEER_TYPE_NAN_DATA(4) */
  std::string stop_file;        /* Graceful teardown trigger file polled in serve loop */
};

/* Blocks until stop_flag becomes true, run_seconds expires, or firmware crashes. */
bool run_pipe_daemon(PostReadyContext &ctx, const PipeDaemonConfig &cfg,
                     std::atomic<bool> &stop_flag, std::string &error, const LogFn &log = {});

} // namespace qca
