// SPDX-License-Identifier: GPL-2.0-only
#undef NDEBUG
#include <cassert>
#include <cstdio>
#include <cstdint>
#include <string>
#include <vector>

#include "dma_runs.h"
#include "proxy.h"
#include "radiocommon/radio_json.h"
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

} // namespace

int main() {
  test_reorder_session_state();
  test_wifi_scan_policy();
  test_radio_json_events();
  test_radio_json_commands();
  test_dma_runs_allocator();
  test_proxy_instance_selection();
  std::printf("PASS: radiocommon_selftest (RxReorder + NPP-Radio v1 JSON events/commands + DmaRuns + Wi-Fi scan policy + RegProxy instance selection)\n");
  return 0;
}
