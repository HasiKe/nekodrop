// SPDX-License-Identifier: GPL-2.0-only
/* Stage 3b-3: \\.\pipe\winawdl-radio daemon loop backed by QcaMonSession
 * (live-verified AP + vif_offload + BCN_TMPL profile on WCN7850 17CB:1107). */
#pragma once

#include "qca_dptx.h"
#include "qca_mon.h"
#include "radio_link.h"

#include <array>
#include <atomic>
#include <cstdint>
#include <deque>
#include <functional>
#include <span>
#include <string>
#include <vector>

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

/* Testable state-machine & scheduling helpers used directly by run_pipe_daemon. */
enum class VdevRecoveryAction : uint8_t {
  None = 0,
  Recover = 1,
  FatalDeaf = 2,
};

struct VdevRecoveryState {
  static constexpr uint64_t kCooldownMs = 30000u;
  static constexpr uint64_t kDeafTransferMs = 8000u;
  static constexpr uint32_t kDeafNoAckStreak = 8u;
  static constexpr uint64_t kDeafAfterRecoverMs = 30000u;

  uint64_t last_rx_total = 0;
  uint64_t last_rx_ms = 0;
  uint64_t last_recover_ms = 0;
  bool has_recovered = false;
  uint32_t recover_without_rx = 0;
  bool pending_fw_fault = false;
  std::string pending_fw_reason;

  void reset(uint64_t now_ms);
  void note_rx(uint64_t rx_total, uint64_t now_ms, uint32_t &dp_noack_streak);
  void note_fw_fault(std::string reason);
  void clear_pending();
  void on_clean_rebuild(uint64_t now_ms, bool count_deaf_recover);
  VdevRecoveryAction evaluate(uint64_t now_ms, uint32_t dp_noack_streak, bool &is_fw_fault_out,
                              std::string &why_out) const;
};

struct PendingRxBaEntry {
  bool valid = false;
  std::array<uint8_t, 6> peer{};
  std::array<uint8_t, 6> bssid{};
  uint8_t token = 0;
  uint8_t tid = 0;
  uint16_t win = 64;
  uint16_t ssn = 0;
  bool amsdu = true;
  uint64_t ts_ms = 0;
  bool reo_done = false;
  bool wmi_done = false;
  uint64_t peer_gen = 0;
  uint64_t ba_seq = 0;
};

struct ServeQueuedTx {
  std::vector<uint8_t> frame;
  TxSendParams txp{};
  bool has_txp = false;
  uint64_t enqueued_ms = 0;
  uint16_t dp_busy_retries = 0;
  uint64_t deadline_ms = 0; /* 0 = no transmit deadline */
  std::array<uint8_t, 6> require_peer{};
  uint64_t require_peer_gen = 0;
  bool require_peer_ready = true; /* true: Ready + same gen; false: active (pre-Ready/Ready) + same gen */
  uint8_t require_ba_tid = 0;
  uint64_t require_ba_seq = 0; /* non-zero: must match active_rx_ba_seq(peer, tid) */
};

bool enqueue_rx_addba_request(QcaDpTxSession &dptx, std::span<PendingRxBaEntry> entries,
                              const Dot11AddbaReq &areq, uint64_t now_ms, const LogFn &log = {});

uint32_t process_pending_rx_ba(PostReadyContext &ctx, QcaDpTxSession &dptx,
                               std::span<PendingRxBaEntry> entries,
                               const std::array<uint8_t, 6> &self_mac, uint64_t now_ms,
                               const std::function<void(ServeQueuedTx)> &queue_mgmt_front,
                               const LogFn &log = {});

uint32_t drain_mgmt_tx_queue(PostReadyContext &ctx, QcaMonSession &mon, const QcaDpTxSession *dptx,
                             std::deque<ServeQueuedTx> &mgmt_tx_q, uint32_t max_send,
                             uint32_t &dropped_out, uint32_t &stale_dropped_out,
                             const LogFn &log = {});

struct ServePendingRetry {
  uint64_t due_ms = 0;
  uint64_t first_ms = 0;
  uint8_t retries = 0;
  uint16_t dp_busy_retries = 0;
  TxSendParams txp{};
  bool has_txp = false;
  std::vector<uint8_t> frame;
};

void reset_serve_queues_for_rebuild(std::span<PendingRxBaEntry> pending_rx_ba,
                                    std::deque<ServeQueuedTx> &mgmt_tx_q,
                                    std::deque<ServePendingRetry> &uc_retries,
                                    std::deque<ServeQueuedTx> &data_tx_q);

struct DpDrainCounters {
  uint32_t did_tx = 0;
  uint32_t retry_sent = 0;
  uint32_t data_sent = 0;
  uint32_t rejected = 0;
  uint32_t busy_dropped = 0;
  uint32_t busy_holds = 0;
  bool hold_retry = false;
  bool hold_data = false;
};

DpDrainCounters drain_dp_tx_queues(PostReadyContext &ctx, QcaDpTxSession &dptx,
                                   std::deque<ServePendingRetry> &uc_retries,
                                   std::deque<ServeQueuedTx> &data_tx_q, uint64_t now_ms,
                                   uint32_t max_burst = 128u, const LogFn &log = {});

enum class ServeWaitKind : uint8_t {
  None = 0,
  BriefYield = 1,
  TimedWait = 2,
};

struct ServeWaitDecision {
  ServeWaitKind kind = ServeWaitKind::None;
  uint32_t wait_ms = 0;
};

ServeWaitDecision decide_serve_wait(uint32_t poll_work, uint32_t tx_reqs, uint32_t did_tx,
                                    bool has_immediate_queue_work, bool has_pending_inflight,
                                    uint64_t next_retry_due_ms, uint64_t now_ms,
                                    uint32_t &idle_spins);

/* Blocks until stop_flag becomes true, run_seconds expires, or firmware crashes. */
bool run_pipe_daemon(PostReadyContext &ctx, const PipeDaemonConfig &cfg,
                     std::atomic<bool> &stop_flag, std::string &error, const LogFn &log = {});

} // namespace qca
