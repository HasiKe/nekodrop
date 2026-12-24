// SPDX-License-Identifier: GPL-2.0-only
#include "qca_aligned_dma.h"

#include "dma.h"

#ifndef WIN32_LEAN_AND_MEAN
#define WIN32_LEAN_AND_MEAN
#endif
#ifndef NOMINMAX
#define NOMINMAX
#endif
#include <windows.h>

#include <algorithm>
#include <atomic>
#include <cstring>

namespace qca {

AlignedDmaPool::~AlignedDmaPool() {
  if (_view) {
    MapUserPhysicalPages(_view, _frames.size(), nullptr);
    VirtualFree(_view, 0, MEM_RELEASE);
  }
  if (_is_large_blocks) {
    std::vector<ULONG_PTR> held;
    held.reserve(_large_pfns.size());
    for (uintptr_t f : _large_pfns) {
      if (f) held.push_back(f);
    }
    if (!held.empty()) {
      ULONG_PTR n = held.size();
      FreeUserPhysicalPages(GetCurrentProcess(), &n, held.data());
    }
    return;
  }
  std::vector<ULONG_PTR> held;
  held.reserve(_frames.size());
  for (uintptr_t f : _frames) {
    if (f) held.push_back(f);
  }
  if (!held.empty()) {
    ULONG_PTR n = held.size();
    FreeUserPhysicalPages(GetCurrentProcess(), &n, held.data());
  }
}

bool AlignedDmaPool::init(size_t max_pages, size_t min_pages, uint64_t below, std::string &error) {
  if (!enable_lock_memory_privilege()) {
    error = "SeLockMemoryPrivilege is not available: run as SYSTEM, or elevated with "
            "'Lock pages in memory' granted";
    return false;
  }

  constexpr size_t kLargeBytes = 2u * 1024u * 1024u;
  constexpr size_t kPagesPerLarge = kLargeBytes / kPageBytes; /* 512 */
  constexpr uint64_t kLargeReserveBytes = 512ULL << 20;
  const ULONG_PTR limit_pfn = below ? static_cast<ULONG_PTR>(below / kPageBytes) : UINTPTR_MAX;

  /* Preferred Windows 11 path: AllocateUserPhysicalPages2 with MEM_EXTENDED_PARAMETER_NONPAGED_LARGE
   * returns physically contiguous, 2 MiB-aligned blocks even when 4 KiB PFN lists are heavily
   * fragmented. Each 2 MiB block expands to 512 consecutive 4 KiB PFNs for MapUserPhysicalPages,
   * while FreeUserPhysicalPages frees by the original 2 MiB base PFN array. */
  using Alloc2Fn = BOOL(WINAPI *)(HANDLE, PULONG_PTR, PULONG_PTR, PMEM_EXTENDED_PARAMETER, ULONG);
  auto alloc2 = reinterpret_cast<Alloc2Fn>(
      GetModuleHandleW(L"kernelbase.dll")
          ? GetProcAddress(GetModuleHandleW(L"kernelbase.dll"), "AllocateUserPhysicalPages2")
          : nullptr);
  if (alloc2 && GetLargePageMinimum() == kLargeBytes && max_pages >= kPagesPerLarge) {
    const size_t want_blocks = (std::min)(size_t{64}, max_pages / kPagesPerLarge);
    const size_t min_blocks = (std::max)(size_t{12}, (min_pages + kPagesPerLarge - 1u) / kPagesPerLarge);
    constexpr size_t kBatchBlocks = 512u; /* 1 GiB per call */
    MEM_EXTENDED_PARAMETER param{};
    param.Type = MemExtendedParameterAttributeFlags;
    param.ULong64 = MEM_EXTENDED_PARAMETER_NONPAGED_LARGE;

    std::vector<ULONG_PTR> low_blk, high_blk, batch_blk(kBatchBlocks, 0);
    low_blk.reserve(want_blocks);
    for (int pass = 0; pass < 40 && low_blk.size() < want_blocks; ++pass) {
      const uint64_t avail = DmaPool::available_bytes();
      if (avail != 0 && avail <= kLargeReserveBytes) break;
      ULONG_PTR ask = kBatchBlocks;
      if (avail != 0) {
        const size_t budget = static_cast<size_t>((avail - kLargeReserveBytes) / kLargeBytes);
        if (budget == 0) break;
        ask = (std::min)(ask, budget);
      }
      if (!alloc2(GetCurrentProcess(), &ask, batch_blk.data(), &param, 1) || ask == 0) break;
      for (ULONG_PTR j = 0; j < ask; ++j) {
        if (batch_blk[j] < limit_pfn && (batch_blk[j] + kPagesPerLarge) <= limit_pfn &&
            low_blk.size() < want_blocks) {
          low_blk.push_back(batch_blk[j]);
        } else {
          high_blk.push_back(batch_blk[j]);
        }
      }
    }
    if (!high_blk.empty()) {
      ULONG_PTR n = high_blk.size();
      FreeUserPhysicalPages(GetCurrentProcess(), &n, high_blk.data());
      high_blk.clear();
    }
    if (low_blk.size() >= min_blocks || (low_blk.size() * kPagesPerLarge >= min_pages && !low_blk.empty() && low_blk.size() >= 12u)) {
      std::sort(low_blk.begin(), low_blk.end());
      _large_pfns.assign(low_blk.begin(), low_blk.end());
      _is_large_blocks = true;
      _frames.reserve(_large_pfns.size() * kPagesPerLarge);
      for (uintptr_t base : _large_pfns) {
        for (size_t k = 0; k < kPagesPerLarge; ++k) _frames.push_back(base + k);
      }
      _used.assign(_frames.size(), 0u);
      _view = static_cast<uint8_t *>(
          VirtualAlloc(nullptr, _frames.size() * kPageBytes, MEM_RESERVE | MEM_PHYSICAL,
                       PAGE_READWRITE));
      if (!_view || !MapUserPhysicalPages(_view, _frames.size(), _frames.data())) {
        error = "mapping 2 MiB-backed AlignedDmaPool failed (" + std::to_string(GetLastError()) + ")";
        return false;
      }
      return true;
    }
    if (!low_blk.empty()) {
      ULONG_PTR n = low_blk.size();
      FreeUserPhysicalPages(GetCurrentProcess(), &n, low_blk.data());
      low_blk.clear();
    }
  }

  constexpr size_t kMaxBatch = 65536u; /* 256 MiB */
  constexpr size_t kMinBatch = 1024u;  /* 4 MiB */
  constexpr uint64_t kOsReserveBytes = 256ULL << 20;

  std::vector<ULONG_PTR> low;
  std::vector<ULONG_PTR> high;
  low.reserve((std::min)(max_pages, size_t{524288u}));

  std::vector<ULONG_PTR> batch(kMaxBatch);
  for (int attempt = 0; attempt < 3 && low.size() < min_pages; ++attempt) {
    if (attempt > 0) Sleep(150);
    size_t ask = kMaxBatch;
    while (low.size() < max_pages) {
      const uint64_t avail = DmaPool::available_bytes();
      if (avail != 0 && avail <= kOsReserveBytes) break;
      if (avail != 0) {
        const size_t budget = static_cast<size_t>((avail - kOsReserveBytes) / kPageBytes);
        if (budget == 0) break;
        if (ask > budget) ask = (std::max)(kMinBatch, budget);
      }
      ULONG_PTR got = ask;
      if (!AllocateUserPhysicalPages(GetCurrentProcess(), &got, batch.data()) || !got) {
        if (ask > kMinBatch) {
          ask /= 2;
          continue;
        }
        break;
      }
      for (ULONG_PTR j = 0; j < got; ++j) {
        if (batch[j] < limit_pfn && low.size() < max_pages) {
          low.push_back(batch[j]);
        } else {
          high.push_back(batch[j]);
        }
      }
    }
    if (!high.empty()) {
      ULONG_PTR n = high.size();
      FreeUserPhysicalPages(GetCurrentProcess(), &n, high.data());
      high.clear();
    }
  }

  if (low.size() < min_pages) {
    error = "only " + std::to_string(low.size()) + " lockable 4 KiB pages below limit (" +
            std::to_string(min_pages) + " needed)";
    if (!low.empty()) {
      ULONG_PTR n = low.size();
      FreeUserPhysicalPages(GetCurrentProcess(), &n, low.data());
    }
    return false;
  }

  std::sort(low.begin(), low.end());
  _frames.assign(low.begin(), low.end());
  _used.assign(_frames.size(), 0u);
  _view = static_cast<uint8_t *>(
      VirtualAlloc(nullptr, _frames.size() * kPageBytes, MEM_RESERVE | MEM_PHYSICAL, PAGE_READWRITE));
  if (!_view || !MapUserPhysicalPages(_view, _frames.size(), _frames.data())) {
    error = "mapping AlignedDmaPool failed (" + std::to_string(GetLastError()) + ")";
    return false;
  }
  return true;
}

AlignedPoolStats AlignedDmaPool::stats() const {
  AlignedPoolStats s;
  s.backed_by_large_pages = _is_large_blocks;
  s.pages_locked = _frames.size();
  size_t i = 0;
  while (i < _frames.size()) {
    if (_used[i] || !_frames[i]) {
      ++i;
      continue;
    }
    size_t j = i + 1;
    while (j < _frames.size() && !_used[j] && _frames[j] == _frames[j - 1] + 1u) ++j;
    const size_t run = j - i;
    s.longest_run_pages = (std::max)(s.longest_run_pages, run);
    for (int t = 0; t < 4; ++t) {
      if (run > s.top_runs_pages[t]) {
        for (int m = 3; m > t; --m) s.top_runs_pages[m] = s.top_runs_pages[m - 1];
        s.top_runs_pages[t] = run;
        break;
      }
    }
    /* Count non-overlapping aligned chunks of each size inside this contiguous run. */
    auto count_aligned = [&](size_t need, size_t align_pages) -> size_t {
      size_t cnt = 0;
      size_t k = i;
      while (k + need <= j) {
        if ((_frames[k] & (align_pages - 1u)) == 0u) {
          ++cnt;
          k += need;
        } else {
          ++k;
        }
      }
      return cnt;
    };
    s.runs_512k_4k_aligned += run / 128u;
    s.runs_512k_64k_aligned += count_aligned(128u, 16u);
    s.runs_512k_512k_aligned += count_aligned(128u, 128u);
    s.runs_256k_64k_aligned += count_aligned(64u, 16u);
    s.runs_64k_aligned += count_aligned(16u, 16u);
    i = j;
  }
  return s;
}

bool AlignedDmaPool::alloc_internal(size_t bytes, size_t align, uint64_t dma_limit,
                                    bool track_tentative, DmaRegion &out) {
  if (!_view || !bytes || !align || (align & (align - 1u)) != 0u) return false;
  const size_t need_pages = (bytes + kPageBytes - 1u) / kPageBytes;
  const size_t align_pages = (std::max)(size_t{1}, align / kPageBytes);
  const uintptr_t limit_pfn = dma_limit ? static_cast<uintptr_t>(dma_limit / kPageBytes) : UINTPTR_MAX;

  /* Best-fit scan: pick the smallest contiguous run that holds an aligned `need_pages`
   * span, avoiding slicing big 512 KiB runs for tiny 1–6 page allocations. */
  size_t best_start = SIZE_MAX;
  size_t best_run_len = SIZE_MAX;

  size_t i = 0;
  while (i < _frames.size()) {
    if (_used[i] || !_frames[i]) {
      ++i;
      continue;
    }
    size_t j = i + 1;
    while (j < _frames.size() && !_used[j] && _frames[j] == _frames[j - 1] + 1u) ++j;
    const size_t run_len = j - i;
    if (run_len >= need_pages) {
      size_t k = i;
      while (k + need_pages <= j) {
        const uintptr_t pfn = _frames[k];
        if ((pfn & (align_pages - 1u)) != 0u) {
          const size_t skip = align_pages - (pfn & (align_pages - 1u));
          k += skip;
          continue;
        }
        if (pfn + need_pages <= limit_pfn) {
          if (run_len < best_run_len) {
            best_start = k;
            best_run_len = run_len;
          }
          break;
        }
        break;
      }
    }
    i = j;
  }

  if (best_start == SIZE_MAX) return false;
  for (size_t m = 0; m < need_pages; ++m) _used[best_start + m] = 1u;
  if (track_tentative) _tentative.push_back({best_start, need_pages});

  out.cpu = _view + best_start * kPageBytes;
  out.pa = static_cast<uint64_t>(_frames[best_start]) * kPageBytes;
  out.bytes = bytes;
  std::memset(out.cpu, 0, need_pages * kPageBytes);
  return true;
}

bool AlignedDmaPool::alloc(size_t bytes, size_t align, uint64_t dma_limit, DmaRegion &out) {
  return alloc_internal(bytes, align, dma_limit, false, out);
}

void AlignedDmaPool::free(const DmaRegion &reg) {
  if (!_view || !reg.cpu || !reg.bytes) return;
  if (reg.cpu < _view) return;
  const size_t byte_off = static_cast<size_t>(reg.cpu - _view);
  if ((byte_off % kPageBytes) != 0u) return;
  const size_t start_idx = byte_off / kPageBytes;
  const size_t page_count = (reg.bytes + kPageBytes - 1u) / kPageBytes;
  if (start_idx + page_count > _used.size()) return;
  for (size_t m = 0; m < page_count; ++m) _used[start_idx + m] = 0u;
  _tentative.erase(
      std::remove_if(_tentative.begin(), _tentative.end(),
                     [&](const Span &sp) {
                       return sp.start_idx == start_idx && sp.page_count == page_count;
                     }),
      _tentative.end());
}

bool AlignedDmaPool::alloc(size_t bytes, size_t align, uint64_t &pa_out) {
  DmaRegion reg{};
  if (!alloc_internal(bytes, align, 1ULL << 32, true, reg)) return false;
  pa_out = reg.pa;
  return true;
}

void AlignedDmaPool::barrier() { std::atomic_thread_fence(std::memory_order_seq_cst); }

void AlignedDmaPool::release_all() {
  for (const Span &sp : _tentative) {
    for (size_t m = 0; m < sp.page_count; ++m) {
      if (sp.start_idx + m < _used.size()) _used[sp.start_idx + m] = 0u;
    }
  }
  _tentative.clear();
}

void AlignedDmaPool::commit_allocations() { _tentative.clear(); }

void AlignedDmaPool::trim_unused() {
  if (_is_large_blocks) {
    constexpr size_t kPagesPerLarge = 512u;
    std::vector<ULONG_PTR> unused_blk;
    for (size_t b = 0; b < _large_pfns.size(); ++b) {
      if (!_large_pfns[b]) continue;
      const size_t base = b * kPagesPerLarge;
      bool any_used = false;
      for (size_t k = 0; k < kPagesPerLarge; ++k) {
        if (_used[base + k]) {
          any_used = true;
          break;
        }
      }
      if (any_used) continue;
      MapUserPhysicalPages(_view + base * kPageBytes, kPagesPerLarge, nullptr);
      for (size_t k = 0; k < kPagesPerLarge; ++k) _frames[base + k] = 0;
      unused_blk.push_back(_large_pfns[b]);
      _large_pfns[b] = 0;
    }
    if (!unused_blk.empty()) {
      ULONG_PTR n = unused_blk.size();
      FreeUserPhysicalPages(GetCurrentProcess(), &n, unused_blk.data());
    }
    return;
  }
  std::vector<ULONG_PTR> unused;
  for (size_t i = 0; i < _frames.size(); ++i) {
    if (_used[i] || !_frames[i]) continue;
    MapUserPhysicalPages(_view + i * kPageBytes, 1, nullptr);
    unused.push_back(_frames[i]);
    _frames[i] = 0;
  }
  if (!unused.empty()) {
    ULONG_PTR n = unused.size();
    FreeUserPhysicalPages(GetCurrentProcess(), &n, unused.data());
  }
}

} // namespace qca
