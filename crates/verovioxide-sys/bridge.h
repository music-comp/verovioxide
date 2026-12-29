#pragma once
#include "rust/cxx.h"
#include <cstdint>
#include <memory>
#include <exception>
#include <new>

// CXX's default catches std::exception only. Include non-standard exceptions.
namespace rust { namespace behavior {
template <typename Try, typename Fail>
static void trycatch(Try &&func, Fail &&fail) noexcept try {
    func();
} catch (const std::exception &e) {
    fail(e.what());
} catch (...) {
    fail("unknown C++ exception");
}
}}

namespace verovioxide_bridge {
class Native {
    struct Impl;
    std::unique_ptr<Impl> impl;
public:
    Native(bool with_resources, ::rust::Slice<const uint8_t> path);
    ~Native();
#ifdef VEROVIOXIDE_TEST_HOOKS
    bool test_host_policy(::rust::Slice<const uint8_t> data);
#endif
    bool load_file(::rust::Slice<const uint8_t> a0);
    bool load_data(::rust::Slice<const uint8_t> a0);
    bool load_zip_data_base64(::rust::Slice<const uint8_t> a0);
    bool load_zip_data_buffer(::rust::Slice<const uint8_t> a0, int32_t a1);
    bool set_input_from(::rust::Slice<const uint8_t> a0);
    bool set_output_to(::rust::Slice<const uint8_t> a0);
    ::rust::Vec<uint8_t> validate_pae(::rust::Slice<const uint8_t> a0);
    ::rust::Vec<uint8_t> validate_pae_file(::rust::Slice<const uint8_t> a0);
    bool select(::rust::Slice<const uint8_t> a0);
    void redo_page_pitch_pos_layout();
    void reset_xml_id_seed(int32_t a0);
    ::rust::Vec<uint8_t> get_option_usage_string();
    ::rust::Vec<uint8_t> print_option_usage(::rust::Slice<const uint8_t> a0);
    ::rust::Vec<uint8_t> render_to_svg(int32_t a0, bool a1);
    int32_t get_page_count();
    bool set_options(::rust::Slice<const uint8_t> a0);
    ::rust::Vec<uint8_t> get_options();
    ::rust::Vec<uint8_t> get_default_options();
    ::rust::Vec<uint8_t> get_available_options();
    void reset_options();
    ::rust::Vec<uint8_t> get_version();
    ::rust::Vec<uint8_t> get_log();
    ::rust::Vec<uint8_t> get_mei(::rust::Slice<const uint8_t> a0);
    ::rust::Vec<uint8_t> get_humdrum();
    ::rust::Vec<uint8_t> convert_humdrum_to_humdrum(::rust::Slice<const uint8_t> a0);
    ::rust::Vec<uint8_t> convert_humdrum_to_midi(::rust::Slice<const uint8_t> a0);
    ::rust::Vec<uint8_t> convert_mei_to_humdrum(::rust::Slice<const uint8_t> a0);
    ::rust::Vec<uint8_t> render_data(::rust::Slice<const uint8_t> a0, ::rust::Slice<const uint8_t> a1);
    ::rust::Vec<uint8_t> render_to_midi();
    ::rust::Vec<uint8_t> render_to_pae();
    ::rust::Vec<uint8_t> render_to_timemap(::rust::Slice<const uint8_t> a0);
    ::rust::Vec<uint8_t> render_to_expansion_map();
    int32_t get_scale();
    bool set_scale(int32_t a0);
    ::rust::Vec<uint8_t> get_id();
    ::rust::Vec<uint8_t> get_resource_path();
    bool set_resource_path(::rust::Slice<const uint8_t> a0);
    int32_t get_page_with_element(::rust::Slice<const uint8_t> a0);
    ::rust::Vec<uint8_t> get_element_attr(::rust::Slice<const uint8_t> a0);
    ::rust::Vec<uint8_t> get_elements_at_time(int32_t a0);
    int32_t get_time_for_element(::rust::Slice<const uint8_t> a0);
    ::rust::Vec<uint8_t> get_expansion_ids_for_element(::rust::Slice<const uint8_t> a0);
    ::rust::Vec<uint8_t> get_midi_values_for_element(::rust::Slice<const uint8_t> a0);
    ::rust::Vec<uint8_t> get_notated_id_for_element(::rust::Slice<const uint8_t> a0);
    ::rust::Vec<uint8_t> get_times_for_element(::rust::Slice<const uint8_t> a0);
    ::rust::Vec<uint8_t> get_descriptive_features(::rust::Slice<const uint8_t> a0);
    void redo_layout(::rust::Slice<const uint8_t> a0);
    bool edit(::rust::Slice<const uint8_t> a0);
    ::rust::Vec<uint8_t> edit_response();
    ::rust::Vec<uint8_t> edit_status();
    ::rust::Vec<uint8_t> export_to_music_xml();
    ::rust::Vec<uint8_t> render_to_midi_json();
    ::rust::Vec<uint8_t> register_text_font(::rust::Slice<const uint8_t> a0, int32_t a1, ::rust::Slice<const uint8_t> a2);
    ::rust::Vec<uint8_t> register_music_font(::rust::Slice<const uint8_t> a0, int32_t a1, ::rust::Slice<const uint8_t> a2, ::rust::Slice<const uint8_t> a3);
    ::rust::Vec<uint8_t> register_text_font_base64(::rust::Slice<const uint8_t> a0, ::rust::Slice<const uint8_t> a1);
    ::rust::Vec<uint8_t> register_music_font_base64(::rust::Slice<const uint8_t> a0, ::rust::Slice<const uint8_t> a1, ::rust::Slice<const uint8_t> a2);
    ::rust::Vec<uint8_t> register_text_font_file(::rust::Slice<const uint8_t> a0, ::rust::Slice<const uint8_t> a1);
    ::rust::Vec<uint8_t> register_music_font_file(::rust::Slice<const uint8_t> a0, ::rust::Slice<const uint8_t> a1, ::rust::Slice<const uint8_t> a2);
};
std::unique_ptr<Native> make_native(bool, ::rust::Slice<const uint8_t>);
void set_log_level(int32_t);
void set_log_buffer(bool);
void set_default_resource_path(::rust::Slice<const uint8_t>);
::rust::Vec<uint8_t> default_resource_path();
#ifdef VEROVIOXIDE_TEST_HOOKS
void test_exception(int32_t);
bool test_host_policy(Native &, ::rust::Slice<const uint8_t>);
#endif
} // namespace verovioxide_bridge
