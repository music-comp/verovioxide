// Compiled only for explicitly selected binding tests.
#include "raw_entry.h"
#include <sstream>
#include <new>

static void fault(int kind) {
    std::stringbuf temporary;
    std::cerr.rdbuf(&temporary);
    if (kind == 0) throw std::runtime_error("injected standard exception");
    if (kind == 1) throw 42;
    throw std::bad_alloc();
}
extern "C" bool verovioxide_raw_test_exception(void *toolkit, int kind, int category) noexcept {
    using namespace verovioxide_binding;
    auto *original = std::cerr.rdbuf();
    bool fallback = false;
    switch (category) {
    case 0: fallback = !call<bool>([&] { fault(kind); return true; }, toolkit); break;
    case 1: fallback = call<int>([&] { fault(kind); return 1; }, toolkit) == 0; break;
    case 2: fallback = call<double>([&] { fault(kind); return 1.; }, toolkit) == 0.; break;
    case 3: fallback = call<const char *>([&] { fault(kind); return ""; }, toolkit) == nullptr; break;
    case 4: call_void([&] { fault(kind); }, toolkit); fallback = true; break;
    default: return false;
    }
    return fallback && std::cerr.rdbuf() == original;
}
