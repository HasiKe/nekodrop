// SPDX-License-Identifier: GPL-2.0-only
/* Exact physical-alignment AWE DMA pool (< 4 GiB / < 64 GiB) for WCN7850.
 * Unlike radiocommon::DmaPool (whose align cap is 4 KiB and therefore forces
 * blind +60 KiB over-allocation for 64 KiB-aligned segments), this pool scans
 * sorted PFNs directly for naturally aligned contiguous runs with zero waste
 * and supports returning tentative allocations on `target_mem_delayed` retries. */
#pragma once

#include "qca_bringup.h"
#include "qca_mem_plan.h"

#include <cstddef>
#include <cstdint>
#include <string>
#include <vector>

namespace qca {

struct AlignedPoolStats {
  bool backed_by_large_pages = false;
  size_t pages_locked = 0;
  size_t longest_run_pages = 0;
  size_t runs_512k_4k_aligned = 0;
  size_t runs_512k_64k_aligned = 0;
  size_t runs_512k_512k_aligned = 0;
  size_t runs_256k_64k_aligned = 0;
  size_t runs_64k_aligned = 0;
  size_t top_runs_pages[4] = {};
};

class AlignedDmaPool final : public IDmaHost, public IContigAllocator {
public:
  AlignedDmaPool() = default;
  ~AlignedDmaPool() override;
  AlignedDmaPool(const AlignedDmaPool &) = delete;
  AlignedDmaPool &operator=(const AlignedDmaPool &) = delete;

  static constexpr size_t kPageBytes = 4096u;

  bool init(size_t max_pages, size_t min_pages, uint64_t below, std::string &error);
  AlignedPoolStats stats() const;

  /* IDmaHost */
  bool alloc(size_t bytes, size_t align, uint64_t dma_limit, DmaRegion &out) override;
  void free(const DmaRegion &reg) override;
  void barrier() override;

  /* IContigAllocator (tracks allocations in a tentative transaction until commit) */
  bool alloc(size_t bytes, size_t align, uint64_t &pa_out) override;
  void release_all() override;
  void commit_allocations();

  /* Release all unused pages back to Windows once bring-up allocations are fixed. */
  void trim_unused();

private:
  struct Span {
    size_t start_idx = 0;
    size_t page_count = 0;
  };

  bool alloc_internal(size_t bytes, size_t align, uint64_t dma_limit, bool track_tentative,
                      DmaRegion &out);

  bool _is_large_blocks = false;
  std::vector<uintptr_t> _large_pfns;
  uint8_t *_view = nullptr;
  std::vector<uintptr_t> _frames;
  std::vector<uint8_t> _used;
  std::vector<Span> _tentative;
};

} // namespace qca
