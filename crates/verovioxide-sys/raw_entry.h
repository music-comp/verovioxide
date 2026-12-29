#pragma once
#include "entry.h"
#include <exception>
#include <iostream>

namespace verovioxide_binding {
void record(const char *) noexcept;
template<class T, class F> T call(F &&fn, void *toolkit = nullptr) noexcept {
    try {
        Entry entry;
        auto *original = std::cerr.rdbuf();
        try { return fn(); }
        catch (const std::exception &e) { record(e.what()); }
        catch (...) { record("unknown C++ exception"); }
        if (toolkit) {
            // A failed raw call poisons its handle. Restore the original
            // stream before the caller disposes of the toolkit-owned buffer.
            if (std::cerr.rdbuf() != original) {
                try { std::cerr.rdbuf(original); } catch (...) {}
            }
        }
    } catch (const std::exception &e) { record(e.what()); }
      catch (...) { record("unknown C++ exception"); }
    return T{};
}
template<class F> void call_void(F &&fn, void *toolkit = nullptr) noexcept {
    call<int>([&] { fn(); return 0; }, toolkit);
}
}
