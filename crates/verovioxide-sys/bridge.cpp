#include "bridge.h"
#include "vrv/toolkit.h"
#include "vrv/resources.h"
#include <sstream>
#include <iostream>
#include <exception>
#include <stdexcept>
#include <string>
#include <utility>

namespace verovioxide_bridge {
static std::string str(::rust::Slice<const uint8_t> bytes) {
    return std::string(reinterpret_cast<const char *>(bytes.data()), bytes.size());
}
static ::rust::Vec<uint8_t> bytes(const std::string &s) {
    ::rust::Vec<uint8_t> result;
    result.reserve(s.size());
    for (unsigned char c : s) result.push_back(c);
    return result;
}
// Stock log redirection changes std::cerr's stream buffer. If a toolkit
// operation throws before its matching LogRedirectStop, restore the buffer
// before the poisoned toolkit can be destroyed. Native state remains poisoned.
struct StreamGuard {
    std::streambuf *original = std::cerr.rdbuf();
    int exceptions = std::uncaught_exceptions();
    ~StreamGuard() noexcept {
        if (std::uncaught_exceptions() > exceptions && std::cerr.rdbuf() != original) {
            try { std::cerr.rdbuf(original); } catch (...) {}
        }
    }
};
struct Native::Impl { vrv::Toolkit toolkit{false}; };
Native::Native(bool resources, ::rust::Slice<const uint8_t> path)
    : impl(std::make_unique<Impl>()) {
    if (resources && !impl->toolkit.SetResourcePath(str(path)))
        throw std::runtime_error("could not initialize mandatory font resources");
}
Native::~Native() = default;
std::unique_ptr<Native> make_native(bool resources, ::rust::Slice<const uint8_t> path) {
    return std::make_unique<Native>(resources, path);
}
void set_log_level(int32_t level) { vrv::EnableLog(level); }
void set_log_buffer(bool enabled) { vrv::EnableLogToBuffer(enabled); }
void set_default_resource_path(::rust::Slice<const uint8_t> path) { vrv::SetDefaultResourcePath(str(path)); }
::rust::Vec<uint8_t> default_resource_path() { return bytes(vrv::Resources::GetDefaultPath()); }
// First-party exception injection for boundary tests.
void test_exception(int32_t kind) {
    switch (kind) {
    case 0: throw std::runtime_error("injected standard exception");
    case 1: throw 42;
    case 2: throw std::bad_alloc();
    default: throw std::invalid_argument("unknown test exception");
    }
}
bool Native::load_file(::rust::Slice<const uint8_t> value) { StreamGuard guard; return impl->toolkit.LoadFile(str(value)); }
bool Native::load_data(::rust::Slice<const uint8_t> value) { StreamGuard guard; return impl->toolkit.LoadData(str(value)); }
bool Native::load_zip_data_base64(::rust::Slice<const uint8_t> value) { StreamGuard guard; return impl->toolkit.LoadZipDataBase64(str(value)); }
bool Native::load_zip_data_buffer(::rust::Slice<const uint8_t> value, int32_t length) {
    StreamGuard guard;
    if (length < 0 || static_cast<size_t>(length) != value.size())
        throw std::invalid_argument("invalid ZIP buffer length");
    return impl->toolkit.LoadZipDataBuffer(value.data(), length);
}
bool Native::set_input_from(::rust::Slice<const uint8_t> value) { StreamGuard guard; return impl->toolkit.SetInputFrom(str(value)); }
bool Native::set_output_to(::rust::Slice<const uint8_t> value) { StreamGuard guard; return impl->toolkit.SetOutputTo(str(value)); }
::rust::Vec<uint8_t> Native::validate_pae(::rust::Slice<const uint8_t> a0) { StreamGuard stream_guard; return bytes(impl->toolkit.ValidatePAE(str(a0))); }
::rust::Vec<uint8_t> Native::validate_pae_file(::rust::Slice<const uint8_t> a0) { StreamGuard stream_guard; return bytes(impl->toolkit.ValidatePAEFile(str(a0))); }
bool Native::select(::rust::Slice<const uint8_t> a0) { StreamGuard stream_guard; return impl->toolkit.Select(str(a0)); }
void Native::redo_page_pitch_pos_layout() { StreamGuard stream_guard; impl->toolkit.RedoPagePitchPosLayout(); }
void Native::reset_xml_id_seed(int32_t a0) { StreamGuard stream_guard; impl->toolkit.ResetXmlIdSeed(a0); }
::rust::Vec<uint8_t> Native::get_option_usage_string() { StreamGuard stream_guard; return bytes(impl->toolkit.GetOptionUsageString()); }
::rust::Vec<uint8_t> Native::print_option_usage(::rust::Slice<const uint8_t> a0) { StreamGuard stream_guard; std::ostringstream output; impl->toolkit.PrintOptionUsage(str(a0), output); return bytes(output.str()); }
::rust::Vec<uint8_t> Native::render_to_svg(int32_t a0, bool a1) { StreamGuard stream_guard; return bytes(impl->toolkit.RenderToSVG(a0, a1)); }
int32_t Native::get_page_count() { StreamGuard stream_guard; return impl->toolkit.GetPageCount(); }
bool Native::set_options(::rust::Slice<const uint8_t> a0) { StreamGuard stream_guard; return impl->toolkit.SetOptions(str(a0)); }
::rust::Vec<uint8_t> Native::get_options() { StreamGuard stream_guard; return bytes(impl->toolkit.GetOptions()); }
::rust::Vec<uint8_t> Native::get_default_options() { StreamGuard stream_guard; return bytes(impl->toolkit.GetDefaultOptions()); }
::rust::Vec<uint8_t> Native::get_available_options() { StreamGuard stream_guard; return bytes(impl->toolkit.GetAvailableOptions()); }
void Native::reset_options() { StreamGuard stream_guard; impl->toolkit.ResetOptions(); }
::rust::Vec<uint8_t> Native::get_version() { StreamGuard stream_guard; return bytes(impl->toolkit.GetVersion()); }
::rust::Vec<uint8_t> Native::get_log() { StreamGuard stream_guard; return bytes(impl->toolkit.GetLog()); }
::rust::Vec<uint8_t> Native::get_mei(::rust::Slice<const uint8_t> a0) { StreamGuard stream_guard; return bytes(impl->toolkit.GetMEI(str(a0))); }
::rust::Vec<uint8_t> Native::get_humdrum() { StreamGuard stream_guard; return bytes(impl->toolkit.GetHumdrum()); }
::rust::Vec<uint8_t> Native::convert_humdrum_to_humdrum(::rust::Slice<const uint8_t> a0) { StreamGuard stream_guard; return bytes(impl->toolkit.ConvertHumdrumToHumdrum(str(a0))); }
::rust::Vec<uint8_t> Native::convert_humdrum_to_midi(::rust::Slice<const uint8_t> a0) { StreamGuard stream_guard; return bytes(impl->toolkit.ConvertHumdrumToMIDI(str(a0))); }
::rust::Vec<uint8_t> Native::convert_mei_to_humdrum(::rust::Slice<const uint8_t> a0) { StreamGuard stream_guard; return bytes(impl->toolkit.ConvertMEIToHumdrum(str(a0))); }
::rust::Vec<uint8_t> Native::render_data(::rust::Slice<const uint8_t> a0, ::rust::Slice<const uint8_t> a1) { StreamGuard stream_guard; return bytes(impl->toolkit.RenderData(str(a0), str(a1))); }
::rust::Vec<uint8_t> Native::render_to_midi() { StreamGuard stream_guard; return bytes(impl->toolkit.RenderToMIDI()); }
::rust::Vec<uint8_t> Native::render_to_pae() { StreamGuard stream_guard; return bytes(impl->toolkit.RenderToPAE()); }
::rust::Vec<uint8_t> Native::render_to_timemap(::rust::Slice<const uint8_t> a0) { StreamGuard stream_guard; return bytes(impl->toolkit.RenderToTimemap(str(a0))); }
::rust::Vec<uint8_t> Native::render_to_expansion_map() { StreamGuard stream_guard; return bytes(impl->toolkit.RenderToExpansionMap()); }
int32_t Native::get_scale() { StreamGuard stream_guard; return impl->toolkit.GetScale(); }
bool Native::set_scale(int32_t a0) { StreamGuard stream_guard; return impl->toolkit.SetScale(a0); }
::rust::Vec<uint8_t> Native::get_id() { StreamGuard stream_guard; return bytes(impl->toolkit.GetID()); }
::rust::Vec<uint8_t> Native::get_resource_path() { StreamGuard stream_guard; return bytes(impl->toolkit.GetResourcePath()); }
bool Native::set_resource_path(::rust::Slice<const uint8_t> a0) { StreamGuard stream_guard; return impl->toolkit.SetResourcePath(str(a0)); }
int32_t Native::get_page_with_element(::rust::Slice<const uint8_t> a0) { StreamGuard stream_guard; return impl->toolkit.GetPageWithElement(str(a0)); }
::rust::Vec<uint8_t> Native::get_element_attr(::rust::Slice<const uint8_t> a0) { StreamGuard stream_guard; return bytes(impl->toolkit.GetElementAttr(str(a0))); }
::rust::Vec<uint8_t> Native::get_elements_at_time(int32_t a0) { StreamGuard stream_guard; return bytes(impl->toolkit.GetElementsAtTime(a0)); }
int32_t Native::get_time_for_element(::rust::Slice<const uint8_t> a0) { StreamGuard stream_guard; return impl->toolkit.GetTimeForElement(str(a0)); }
::rust::Vec<uint8_t> Native::get_expansion_ids_for_element(::rust::Slice<const uint8_t> a0) { StreamGuard stream_guard; return bytes(impl->toolkit.GetExpansionIdsForElement(str(a0))); }
::rust::Vec<uint8_t> Native::get_midi_values_for_element(::rust::Slice<const uint8_t> a0) { StreamGuard stream_guard; return bytes(impl->toolkit.GetMIDIValuesForElement(str(a0))); }
::rust::Vec<uint8_t> Native::get_notated_id_for_element(::rust::Slice<const uint8_t> a0) { StreamGuard stream_guard; return bytes(impl->toolkit.GetNotatedIdForElement(str(a0))); }
::rust::Vec<uint8_t> Native::get_times_for_element(::rust::Slice<const uint8_t> a0) { StreamGuard stream_guard; return bytes(impl->toolkit.GetTimesForElement(str(a0))); }
::rust::Vec<uint8_t> Native::get_descriptive_features(::rust::Slice<const uint8_t> a0) { StreamGuard stream_guard; return bytes(impl->toolkit.GetDescriptiveFeatures(str(a0))); }
void Native::redo_layout(::rust::Slice<const uint8_t> a0) { StreamGuard stream_guard; impl->toolkit.RedoLayout(str(a0)); }
bool Native::edit(::rust::Slice<const uint8_t> a0) { StreamGuard stream_guard; return impl->toolkit.Edit(str(a0)); }
::rust::Vec<uint8_t> Native::edit_response() { StreamGuard stream_guard; return bytes(impl->toolkit.EditResponse()); }
::rust::Vec<uint8_t> Native::edit_status() { StreamGuard stream_guard; return bytes(impl->toolkit.EditStatus()); }
::rust::Vec<uint8_t> Native::export_to_music_xml() { StreamGuard stream_guard; return bytes(impl->toolkit.ExportToMusicXML()); }
::rust::Vec<uint8_t> Native::render_to_midi_json() { StreamGuard stream_guard; return bytes(impl->toolkit.RenderToMIDIJson()); }
::rust::Vec<uint8_t> Native::register_text_font(::rust::Slice<const uint8_t> a0, int32_t a1, ::rust::Slice<const uint8_t> a2) { StreamGuard stream_guard; return bytes(impl->toolkit.RegisterTextFont(a0.data(), a1, str(a2))); }
::rust::Vec<uint8_t> Native::register_music_font(::rust::Slice<const uint8_t> a0, int32_t a1, ::rust::Slice<const uint8_t> a2, ::rust::Slice<const uint8_t> a3) { StreamGuard stream_guard; return bytes(impl->toolkit.RegisterMusicFont(a0.data(), a1, str(a2), str(a3))); }
::rust::Vec<uint8_t> Native::register_text_font_base64(::rust::Slice<const uint8_t> a0, ::rust::Slice<const uint8_t> a1) { StreamGuard stream_guard; return bytes(impl->toolkit.RegisterTextFontBase64(str(a0), str(a1))); }
::rust::Vec<uint8_t> Native::register_music_font_base64(::rust::Slice<const uint8_t> a0, ::rust::Slice<const uint8_t> a1, ::rust::Slice<const uint8_t> a2) { StreamGuard stream_guard; return bytes(impl->toolkit.RegisterMusicFontBase64(str(a0), str(a1), str(a2))); }
::rust::Vec<uint8_t> Native::register_text_font_file(::rust::Slice<const uint8_t> a0, ::rust::Slice<const uint8_t> a1) { StreamGuard stream_guard; return bytes(impl->toolkit.RegisterTextFontFile(str(a0), str(a1))); }
::rust::Vec<uint8_t> Native::register_music_font_file(::rust::Slice<const uint8_t> a0, ::rust::Slice<const uint8_t> a1, ::rust::Slice<const uint8_t> a2) { StreamGuard stream_guard; return bytes(impl->toolkit.RegisterMusicFontFile(str(a0), str(a1), str(a2))); }
} // namespace verovioxide_bridge
