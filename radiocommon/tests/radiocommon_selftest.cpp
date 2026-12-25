// SPDX-License-Identifier: GPL-2.0-only
#undef NDEBUG
#include <cassert>
#include <cstddef>
#include <cstdio>
#include <cstdint>
#include <cstring>
#include <string>
#include <vector>

#include "dma_runs.h"
#include "proxy.h"
#include "radiocommon/radio_json.h"
#include "rx_ba_reorder.h"
#include "rx_reorder.h"
#include "wifi_scan_policy.h"

namespace {

void test_reorder_session_state() {
  unsigned delivered = 0;
  RxReorder r([&](const RxFrame &) { ++delivered; });
  uint16_t head = 0, window = 0;
  assert(!r.session_state(RxReorder::kMaxBaid, head, window));
  r.open(3, 0xfffe, 32);
  assert(r.session_state(3, head, window) && head == 4094 && window == 32);
  uint8_t bytes[26] = {0x88};
  RxFrame f{};
  f.data = bytes;
  f.len = sizeof(bytes);
  for (unsigned sn = 4094; sn <= 4095; ++sn) {
    const unsigned next = (sn + 1) & 0xfff;
    assert(r.frame(f, (3u << 24) | (sn << 12) | next, false, true, sn));
    assert(r.session_state(3, head, window) && head == next && window == 32);
  }
  r.release(3, 12);
  assert(r.session_state(3, head, window) && head == 12 && window == 32);
  r.close(3);
  assert(!r.session_state(3, head, window));

  r.open(3, 4094, 32);
  delivered = 0;
  assert(r.frame(f, (3u << 24) | (2u << 12) | 4094, false, true, 1));
  assert(r.frame(f, (3u << 24) | (4095u << 12) | 4094, false, true, 2));
  assert(r.session_state(3, head, window) && head == 3 && window == 32);
  assert(delivered == 0);
  r.close(3);
  assert(delivered == 2);
}

void test_radio_json_events() {
  using namespace radiocommon::npp;

  assert(event_ready(149, "AA:BB:CC:DD:EE:FF") ==
         "{\"npp\":1,\"event\":\"ready\",\"channel\":149,\"mac\":\"AA:BB:CC:DD:EE:FF\"}");
  assert(event_client(true, true) ==
         "{\"npp\":1,\"event\":\"client\",\"attached\":true,\"shm\":true}");
  assert(event_stats(10, 4, 2, 100, 95, 3) ==
         "{\"npp\":1,\"event\":\"stats\",\"rx\":10,\"awdl\":4,\"to_us\":2,\"tx_submitted\":100,\"tx_done\":95,\"tx_failed\":3}");

  const uint8_t seq[] = {44, 149, 6};
  assert(event_peer(149, "US", seq) ==
         "{\"npp\":1,\"event\":\"peer\",\"channel\":149,\"country\":\"US\",\"sequence\":[44,149,6]}");
  assert(event_channel(44, false) ==
         "{\"npp\":1,\"event\":\"channel\",\"channel\":44,\"state\":\"passive\"}");
  assert(event_wifi("unsupported", "tkip-group") ==
         "{\"npp\":1,\"event\":\"wifi\",\"state\":\"unsupported\",\"reason\":\"tkip-group\"}");
  assert(event_wifi_yield(true) ==
         "{\"npp\":1,\"event\":\"wifi_yield\",\"on\":true}");
  assert(event_bss("00:11:22:33:44:55", 36, -50, "wpa2", "Cafe \"WiFi\"\\5G") ==
         "{\"npp\":1,\"event\":\"bss\",\"bssid\":\"00:11:22:33:44:55\",\"channel\":36,\"dbm\":-50,\"security\":\"wpa2\",\"ssid\":\"Cafe \\\"WiFi\\\"\\\\5G\"}");
  assert(event_scan("done", 7) ==
         "{\"npp\":1,\"event\":\"scan\",\"state\":\"done\",\"count\":7}");
  assert(event_fault("off_bus", "read 0xffffffff") ==
         "{\"npp\":1,\"event\":\"fault\",\"kind\":\"off_bus\",\"detail\":\"read 0xffffffff\"}");
}

void test_radio_json_commands() {
  using namespace radiocommon::npp;

  assert(parse_command("quit").kind == CommandKind::Quit);
  assert(parse_command("  quit\r\n").kind == CommandKind::Quit);
  assert(parse_command("{\"cmd\":\"quit\"}").kind == CommandKind::Quit);
  assert(parse_command("rejoin").kind == CommandKind::Rejoin);
  assert(parse_command("{\"cmd\":\"rejoin\"}").kind == CommandKind::Rejoin);
  assert(parse_command("panel-open").kind == CommandKind::PanelOpen);
  assert(parse_command("panel-closed").kind == CommandKind::PanelClosed);
  assert(parse_command("{\"cmd\":\"panel\",\"open\":true}").kind == CommandKind::PanelOpen);
  assert(parse_command("{\"cmd\":\"panel\",\"open\":false}").kind == CommandKind::PanelClosed);

  const auto s1 = parse_command("scan 48656c6c6f");
  assert(s1.kind == CommandKind::Scan && s1.arg == "48656c6c6f");
  const auto s2 = parse_command("scan-bg");
  assert(s2.kind == CommandKind::ScanBg && s2.arg.empty());
  const auto s3 = parse_command("{\"cmd\":\"scan\",\"bg\":true,\"ssid\":\"Home5G\"}");
  assert(s3.kind == CommandKind::ScanBg && s3.arg == "Home5G");
  assert(parse_command("{\"cmd\":\"unknown\"}").kind == CommandKind::None);
}

void test_dma_runs_allocator() {
  // Frames: [10..11] (len 2), [20..27] (len 8), [40] (len 1), [50..53] (len 4)
  std::vector<uintptr_t> frames = {10, 11, 20, 21, 22, 23, 24, 25, 26, 27, 40, 50, 51, 52, 53};
  DmaRuns runs;
  runs.reset(frames);
  assert(runs.longest() == 8);
  assert(runs.count_runs(4) == 3); // 8/4 + 4/4
  assert(runs.can_reserve({8, 4, 2}));
  assert(!runs.can_reserve({8, 4, 4}));

  auto res = runs.reserve({8, 4});
  assert(res.has_value());
  // Single page allocation should pick the isolated page (40) rather than splitting the 2-page run!
  auto p1 = runs.take(1);
  assert(p1.has_value() && frames[*p1] == 40);
  auto r2 = runs.take(2);
  assert(r2.has_value() && frames[*r2] == 10);
  assert(!runs.take(1).has_value());
}

void test_wifi_scan_policy() {
  const uint8_t home[] = {'H', 'o', 'm', 'e'}, zeros[4] = {};
  std::string name;
  wifi_scan::note_ssid(name, zeros, 0);
  assert(name.empty());
  wifi_scan::note_ssid(name, home, 4); /* the answer to the probe */
  wifi_scan::note_ssid(name, home, 0); /* the hidden network's next beacons */
  wifi_scan::note_ssid(name, zeros, 4);
  assert(name == "Home");

  using wifi_scan::must_wait;
  assert(must_wait(true, false, 0, 0));
  assert(must_wait(true, false, 0, 9999999));
  assert(!must_wait(true, false, 0, 10000000));
  assert(must_wait(false, true, 1000000, 5000000));
  assert(!must_wait(false, true, 3000000, 5000000));
  assert(!must_wait(false, false, 0, 0)); /* no network to join, or the join failed */
}

void test_proxy_instance_selection() {
  const std::string inst_a = R"(PCI\VEN_17CB&DEV_1107&SUBSYS_E0F7105B&REV_01\4&1111&0&00E0)";
  const std::string inst_b = R"(PCI\VEN_17CB&DEV_1107&SUBSYS_E0F7105B&REV_01\4&2222&0&00E1)";
  const std::string inst_missing = R"(PCI\VEN_17CB&DEV_1107&SUBSYS_E0F7105B&REV_01\4&9999&0&00E2)";
  const ProxyCandidate cand_a{inst_a, R"(\\?\pci#a)", 0x17CBu, 0x1107u, 0xE0F7105Bu};
  const ProxyCandidate cand_b{inst_b, R"(\\?\pci#b)", 0x17CBu, 0x1107u, 0xE0F7105Bu};

  size_t idx = 999u;
  std::string err;

  // Normal and reversed enumeration order with explicit instance binding.
  const std::vector<ProxyCandidate> normal = {cand_a, cand_b};
  const std::vector<ProxyCandidate> reversed = {cand_b, cand_a};
  assert(select_proxy_candidate(normal, 0x17CBu, 0x1107u, inst_b, idx, err));
  assert(idx == 1u && normal[idx].instance_id == inst_b);
  assert(select_proxy_candidate(reversed, 0x17CBu, 0x1107u, inst_b, idx, err));
  assert(idx == 0u && reversed[idx].instance_id == inst_b);
  // Case-insensitive exact instance match.
  assert(select_proxy_candidate(
      reversed, 0x17CBu, 0x1107u, R"(pci\ven_17cb&dev_1107&subsys_e0f7105b&rev_01\4&1111&0&00e0)",
      idx, err));
  assert(idx == 1u && reversed[idx].instance_id == inst_a);

  // Ambiguity without an explicit instance ID must fail closed.
  assert(!select_proxy_candidate(normal, 0x17CBu, 0x1107u, "", idx, err));
  assert(err.find("multiple") != std::string::npos);

  // Missing or unplugged target must fail closed with zero fallback to the sibling adapter.
  assert(!select_proxy_candidate(normal, 0x17CBu, 0x1107u, inst_missing, idx, err));
  assert(err.find("not found") != std::string::npos);
  const std::vector<ProxyCandidate> only_a = {cand_a};
  assert(!select_proxy_candidate(only_a, 0x17CBu, 0x1107u, inst_b, idx, err));
  assert(err.find("not found") != std::string::npos);

  // Single matching adapter without explicit instance still works.
  assert(select_proxy_candidate(only_a, 0x17CBu, 0x1107u, "", idx, err));
  assert(idx == 0u);
}

std::vector<uint8_t> make_qos_frame(uint8_t fc0, const uint8_t peer[6], uint16_t seq, uint8_t tid) {
  std::vector<uint8_t> f(32, 0u);
  f[0] = fc0;
  std::memcpy(f.data() + 10, peer, 6);
  const uint16_t sc = static_cast<uint16_t>((seq & 0x0fffu) << 4);
  f[22] = static_cast<uint8_t>(sc & 0xffu);
  f[23] = static_cast<uint8_t>(sc >> 8);
  f[24] = static_cast<uint8_t>(tid & 0x0fu);
  return f;
}

uint16_t qos_seq(const uint8_t *f) {
  return static_cast<uint16_t>((static_cast<uint16_t>(f[22] | (f[23] << 8)) >> 4) & 0x0fffu);
}

void test_rx_ba_reorder_window_shift_and_invariants() {
  const uint8_t peer[6] = {0x02, 0x11, 0x22, 0x33, 0x44, 0x55};
  mtk::RxBaReorder r;
  std::vector<uint16_t> out;
  auto emit = [&](const uint8_t *d, size_t n, uint8_t, int8_t) {
    assert(n >= 26);
    out.push_back(qos_seq(d));
  };

  /* 1. Multi-GB stall reproducer: missing seq 0, buffer seq 1..63, then receive seq 64.
   *    advance_to(1) + drain_in_order() must immediately emit 1..64 with zero orphans,
   *    zero timeouts, and zero buffered underflow on subsequent wraps. */
  r.on_addba(peer, 0, 0, 64, 1000000ULL, emit);
  for (uint16_t s = 1; s <= 63; ++s) {
    auto f = make_qos_frame(0x88u, peer, s, 0);
    assert(r.process(f.data(), f.size(), 149, -45, 1000000ULL + s * 10ULL, emit));
  }
  assert(out.empty());
  auto f64 = make_qos_frame(0x88u, peer, 64, 0);
  assert(r.process(f64.data(), f64.size(), 149, -45, 1001000ULL, emit));
  assert(out.size() == 64);
  for (size_t i = 0; i < 64; ++i) assert(out[i] == static_cast<uint16_t>(i + 1));
  /* Follow-up flush_expired must NOT fire a spurious timeout or leave stale slots. */
  r.flush_expired(1200000ULL, emit);
  assert(r.timeouts() == 0);
  out.clear();
  /* Next wrap around seq 65..130 must stay completely in-order. */
  for (uint16_t s = 65; s <= 130; ++s) {
    auto f = make_qos_frame(0x88u, peer, s, 0);
    assert(r.process(f.data(), f.size(), 149, -45, 1200000ULL + s * 10ULL, emit));
  }
  assert(out.size() == 66);
  for (size_t i = 0; i < 66; ++i) assert(out[i] == static_cast<uint16_t>(65 + i));
  assert(r.timeouts() == 0 && r.resyncs() == 0);

  /* 2. QoS Null (fc0=0xc8) must NOT be consumed or advance/resync the BA window. */
  out.clear();
  auto qnull = make_qos_frame(0xc8u, peer, 3000, 0);
  assert(!r.process(qnull.data(), qnull.size(), 149, -45, 1300000ULL, emit));
  assert(out.empty() && r.resyncs() == 0);
  auto f131 = make_qos_frame(0x88u, peer, 131, 0);
  assert(r.process(f131.data(), f131.size(), 149, -45, 1300100ULL, emit));
  assert(out.size() == 1 && out[0] == 131 && r.resyncs() == 0);

  /* 3a. Late arrival strictly beyond win_size (33 behind head 133 with win 32)
   *     must be delivered once without rewinding the active window. */
  mtk::RxBaReorder rl;
  rl.set_deliver_late(true);
  out.clear();
  rl.on_addba(peer, 0, 100, 32, 2000000ULL, emit);
  /* Receiving 101..132 advances window past 100 (head=133). */
  for (uint16_t s = 101; s <= 132; ++s) {
    auto f = make_qos_frame(0x88u, peer, s, 0);
    assert(rl.process(f.data(), f.size(), 149, -45, 2000000ULL + s * 10ULL, emit));
  }
  assert(out.size() == 32 && rl.resyncs() == 0);
  out.clear();
  auto f100_too_late = make_qos_frame(0x88u, peer, 100, 0);
  assert(rl.process(f100_too_late.data(), f100_too_late.size(), 149, -45, 2010000ULL, emit));
  assert(rl.late() == 1 && rl.resyncs() == 0 && out.size() == 1);
  assert(rl.process(f100_too_late.data(), f100_too_late.size(), 149, -45, 2010100ULL, emit));
  assert(rl.duplicates() == 1 && rl.resyncs() == 0 && out.size() == 1);

  /* 3b. Late delivery within win_size (seq 200 skipped via timeout, arriving 16
   *     behind head 216 <= win 32) plus retransmitted duplicate: delivered once,
   *     duplicate dropped without triggering a false backward resync. */
  mtk::RxBaReorder rl2;
  rl2.set_deliver_late(true);
  out.clear();
  rl2.on_addba(peer, 0, 200, 32, 3000000ULL, emit);
  auto f201 = make_qos_frame(0x88u, peer, 201, 0);
  assert(rl2.process(f201.data(), f201.size(), 149, -45, 3000100ULL, emit));
  rl2.flush_expired(3050000ULL, emit); /* skips 200, emits 201, head=202 */
  assert(out.size() == 1 && out[0] == 201 && rl2.timeouts() == 1);
  for (uint16_t s = 202; s <= 215; ++s) {
    auto f = make_qos_frame(0x88u, peer, s, 0);
    assert(rl2.process(f.data(), f.size(), 149, -45, 3050000ULL + s * 10ULL, emit));
  }
  out.clear();
  auto f200_late = make_qos_frame(0x88u, peer, 200, 0);
  /* First arrival of late seq 200 (16 behind head 216 <= win 32): delivered once. */
  assert(rl2.process(f200_late.data(), f200_late.size(), 149, -45, 3060000ULL, emit));
  assert(out.size() == 1 && out[0] == 200 && rl2.late() == 1 && rl2.resyncs() == 0);
  /* Retransmitted duplicate of late seq 200: dropped as duplicate, ZERO false resync. */
  out.clear();
  assert(rl2.process(f200_late.data(), f200_late.size(), 149, -45, 3060100ULL, emit));
  assert(out.empty() && rl2.duplicates() == 1 && rl2.resyncs() == 0);

  /* 4. Deterministic 5,000-frame fuzz across 4096 wraparound (loss, reorder, dup,
   *    window overflow, QoS Null, periodic flush_expired) must never stall or drop
   *    delivered non-lost frames due to state corruption. */
  mtk::RxBaReorder rf;
  rf.set_deliver_late(true);
  uint64_t t_us = 5000000ULL;
  uint32_t rng = 0x13579bdfu;
  auto next_rng = [&]() -> uint32_t {
    rng ^= rng << 13;
    rng ^= rng >> 17;
    rng ^= rng << 5;
    return rng;
  };
  out.clear();
  rf.on_addba(peer, 0, 4050, 64, t_us, emit);
  uint16_t tx_seq = 4050;
  std::vector<uint16_t> in_flight;
  uint64_t emitted_total = 0;
  uint64_t delivered_inputs = 0;
  std::array<uint8_t, 4096> emitted_epoch{};
  uint8_t cur_epoch = 1;
  for (int step = 0; step < 5000; ++step) {
    if (step > 0 && (step % 2048) == 0) ++cur_epoch;
    t_us += 500ULL + (next_rng() % 2000ULL);
    const uint16_t seq = tx_seq;
    tx_seq = static_cast<uint16_t>((tx_seq + 1u) & 0x0fffu);
    const uint32_t rval = next_rng() % 100u;
    if (rval < 5u) {
      /* 5% frame loss */
    } else if (rval < 30u && in_flight.size() < 80u) {
      in_flight.push_back(seq);
      ++delivered_inputs;
    } else {
      ++delivered_inputs;
      auto f = make_qos_frame(0x88u, peer, seq, 0);
      assert(rf.process(f.data(), f.size(), 149, -45, t_us, emit));
      if ((next_rng() % 10u) == 0u) {
        /* 10% duplicate */
        assert(rf.process(f.data(), f.size(), 149, -45, t_us + 5ULL, emit));
      }
    }
    if ((step % 17) == 0) {
      auto qn = make_qos_frame(0xc8u, peer, static_cast<uint16_t>(next_rng() & 0x0fffu), 0);
      assert(!rf.process(qn.data(), qn.size(), 149, -45, t_us + 10ULL, emit));
    }
    while (!in_flight.empty() && ((next_rng() % 3u) == 0u || in_flight.size() >= 70u)) {
      const size_t pick = next_rng() % in_flight.size();
      const uint16_t dseq = in_flight[pick];
      in_flight.erase(in_flight.begin() + static_cast<std::ptrdiff_t>(pick));
      auto f = make_qos_frame(0x88u, peer, dseq, 0);
      assert(rf.process(f.data(), f.size(), 149, -45, t_us + 20ULL, emit));
    }
    if ((step % 25) == 0) {
      rf.flush_expired(t_us + 50000ULL, emit);
      t_us += 50000ULL;
    }
    for (uint16_t eseq : out) {
      /* No sequence number may be emitted twice within the same half-space epoch. */
      assert(emitted_epoch[eseq] != cur_epoch);
      emitted_epoch[eseq] = cur_epoch;
    }
    emitted_total += out.size();
    out.clear();
  }
  for (uint16_t dseq : in_flight) {
    auto f = make_qos_frame(0x88u, peer, dseq, 0);
    assert(rf.process(f.data(), f.size(), 149, -45, t_us + 100ULL, emit));
  }
  rf.flush_expired(t_us + 100000ULL, emit);
  for (uint16_t eseq : out) {
    assert(emitted_epoch[eseq] != cur_epoch);
    emitted_epoch[eseq] = cur_epoch;
  }
  emitted_total += out.size();
  assert(emitted_total >= 4500u && emitted_total <= delivered_inputs);
  assert(rf.resyncs() == 0);
}

} // namespace

int main() {
  test_reorder_session_state();
  test_rx_ba_reorder_window_shift_and_invariants();
  test_wifi_scan_policy();
  test_radio_json_events();
  test_radio_json_commands();
  test_dma_runs_allocator();
  test_proxy_instance_selection();
  std::printf("PASS: radiocommon_selftest (RxReorder + RxBaReorder + NPP-Radio v1 JSON events/commands + DmaRuns + Wi-Fi scan policy + RegProxy instance selection)\n");
  return 0;
}
