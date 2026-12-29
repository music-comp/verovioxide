#pragma once
#include <mutex>
#include <stdexcept>

namespace verovioxide_binding {
// One admission mechanism for all binding-owned C and CXX entries.
std::recursive_mutex &mutex();
bool &active();
class Entry {
    std::unique_lock<std::recursive_mutex> lock;
    bool previous;
public:
    explicit Entry(bool destruction = false) : lock(mutex()), previous(active()) {
        if (previous && !destruction) throw std::runtime_error("reentrant native access");
        active() = true;
    }
    ~Entry() noexcept { active() = previous; }
    Entry(const Entry &) = delete;
    Entry &operator=(const Entry &) = delete;
};
}
