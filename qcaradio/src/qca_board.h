// SPDX-License-Identifier: GPL-2.0-only
/* Qualcomm WCN7850 firmware bundle loader and QCA-ATH12K-BOARD parser.
 * Container format matches Linux ath12k_core_fetch_board_data_api_n() and
 * QcProbe-Win10-WCN785 (commit 1841fbea, BSD-3-Clause-Clear). */
#pragma once

#include <cstdint>
#include <span>
#include <string>
#include <vector>

namespace qca {

struct FirmwareBundle {
  std::vector<uint8_t> amss;    /* Full amss.bin (first 512 KiB = SBL) */
  std::vector<uint8_t> m3;      /* m3.bin */
  std::vector<uint8_t> board2;  /* board-2.bin (QCA-ATH12K-BOARD container) */
};

struct BoardEntry {
  std::string matched_name;
  std::span<const uint8_t> data;
  bool is_elf = false;
  bool used_fallback = false;
};

/* Load amss.bin, m3.bin, and board-2.bin from `fw_dir` and validate headers. */
bool load_firmware_bundle(const std::string &fw_dir, FirmwareBundle &out, std::string &error);

/* Search a QCA-ATH12K-BOARD container (ie_match: 0 = board data, 1 = regdb). */
bool find_board_entry(std::span<const uint8_t> board2, uint32_t ie_match,
                      const std::string &exact_name, std::span<const uint8_t> &data_out);

/* Build standard PCI board name used by ath12k/QcProbe. */
std::string format_board_name(uint16_t subven, uint16_t subdev, uint32_t chip_id,
                              uint32_t board_id);

/* Locate regdb (exact name -> "bus=pci") inside board-2.bin. */
bool select_regdb(std::span<const uint8_t> board2, uint16_t subven, uint16_t subdev,
                  uint32_t chip_id, uint32_t board_id, BoardEntry &out);

/* Verified WCN7850 board: PCI\VEN_17CB&DEV_1107&SUBSYS_E0F7105B (MSI MS-7E59 / NCM865).
 * Exact BDF entry in linux-firmware ath12k/WCN7850/hw2.0/board-2.bin:
 *   bus=pci,vendor=17cb,device=1107,subsystem-vendor=105b,subsystem-device=e0f7,qmi-chip-id=2,qmi-board-id=255 */
constexpr uint16_t kVerifiedSubven = 0x105Bu;
constexpr uint16_t kVerifiedSubdev = 0xE0F7u;
constexpr const char *kVerifiedBdfName =
    "bus=pci,vendor=17cb,device=1107,subsystem-vendor=105b,subsystem-device=e0f7,"
    "qmi-chip-id=2,qmi-board-id=255";

constexpr bool is_verified_board(uint16_t subven, uint16_t subdev) {
  return subven == kVerifiedSubven && subdev == kVerifiedSubdev;
}

/* Locate exact OEM BDF inside board-2.bin (exact name or exact + ",variant=").
 * Refuses silent fallback to generic reference boards or mismatched board IDs. */
bool select_bdf(std::span<const uint8_t> board2, uint16_t subven, uint16_t subdev,
                uint32_t chip_id, uint32_t board_id, BoardEntry &out);

} // namespace qca
