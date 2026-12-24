// SPDX-License-Identifier: GPL-2.0-only
/* QMI_WLFW_REQUEST_MEM (0x35) -> QMI_WLFW_RESPOND_MEM (0x36) planner.
 * Implements both strict power-of-2 alignment (OpenBSD qwz) and 64 KiB alignment
 * with Linux ath12k's `target_mem_delayed` fallback (send empty 0x36 when a request
 * segment > 512 KiB cannot be satisfied, prompting WCN7850 hw2.0 firmware to retry
 * with <= 512 KiB segments). */
#pragma once

#include <cstddef>
#include <cstdint>
#include <span>
#include <string>
#include <vector>

extern "C" {
#include "wlfw_m2.h"
}

class DmaPool;

namespace qca {

enum class AlignPolicy {
  Align4K,   /* PAGE_SIZE (diagnostic comparison when <4 GiB is fragmented) */
  Align64K,  /* Linux ath12k qmi.c */
  AlignPow2, /* OpenBSD qwz(4): align base to power-of-2 >= segment size */
};

enum class MemPlanStatus {
  Ready,          /* All segments satisfied; encode `segments` into 0x36. */
  DelayedRetry,   /* Send empty 0x36 (count=0) and wait for a smaller 0x35 retry. */
  Failed,         /* Unrecoverable (budget exceeded, invalid input, or retry exhausted). */
};

struct MemPlanResult {
  MemPlanStatus status = MemPlanStatus::Failed;
  std::vector<WcnWlfwMemory> segments;
  size_t total_requested_bytes = 0;
  size_t total_allocated_bytes = 0;
  uint64_t dma_limit = 0;
  std::string note;
};

/* Minimal contiguous-buffer allocation contract for testing and DmaPool backing. */
class IContigAllocator {
public:
  virtual ~IContigAllocator() = default;
  virtual bool alloc(size_t bytes, size_t align, uint64_t &pa_out) = 0;
  virtual void release_all() = 0;
};

/* Backs WLFW memory requests with radiocommon's AWE DmaPool. */
class DmaPoolAllocator final : public IContigAllocator {
public:
  explicit DmaPoolAllocator(DmaPool &pool);
  bool alloc(size_t bytes, size_t align, uint64_t &pa_out) override;
  void release_all() override;

private:
  DmaPool &_pool;
};

/* Compute alignment required for a segment under the selected policy. */
size_t wlfw_segment_align(uint32_t size, AlignPolicy policy);

/* Plan and allocate WLFW memory segments for a decoded 0x35 request.
 * When `allow_delayed_retry` is true and a segment > 512 KiB fails to allocate
 * (and `is_retry` is false), releases partial allocations and returns DelayedRetry. */
MemPlanResult plan_wlfw_memory(std::span<const WcnWlfwMemory> reqs, IContigAllocator &allocator,
                               AlignPolicy policy, uint64_t dma_limit, bool allow_delayed_retry,
                               bool is_retry, bool skip_caldb = false);

/* Serialize a Ready or DelayedRetry plan into a QMI 0x36 body via wcn7850_core. */
size_t encode_wlfw_respond_body(const MemPlanResult &plan, uint8_t *out, size_t cap);

} // namespace qca
