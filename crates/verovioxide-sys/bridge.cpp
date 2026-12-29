#include "bridge.h"
#include "entry.h"
#include "vrv/toolkit.h"
#include "vrv/resources.h"
#include <sstream>
#include <locale>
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
struct SafeToolkit final : vrv::Toolkit {
    SafeToolkit() : vrv::Toolkit(false) {}
    using vrv::Toolkit::LogRedirectStart;
    using vrv::Toolkit::LogRedirectStop;
protected:
    bool ShouldCaptureStdErr() const noexcept override { return false; }
};
struct Native::Impl { SafeToolkit toolkit; };
using verovioxide_binding::Entry;
Native::Native(bool resources, ::rust::Slice<const uint8_t> path)
    : impl(nullptr) {
    Entry entry;
    auto candidate = std::make_unique<Impl>();
    if (resources && !candidate->toolkit.SetResourcePath(str(path)))
        throw std::runtime_error("could not initialize mandatory font resources");
    impl = std::move(candidate);
}
Native::~Native() {
    Entry entry(true);
    impl.reset();
}
std::unique_ptr<Native> make_native(bool resources, ::rust::Slice<const uint8_t> path) {
    return std::make_unique<Native>(resources, path);
}
void set_log_level(int32_t level) { Entry entry; vrv::EnableLog(level); }
void set_log_buffer(bool enabled) { Entry entry; vrv::EnableLogToBuffer(enabled); }
void set_default_resource_path(::rust::Slice<const uint8_t> path) { Entry entry; vrv::SetDefaultResourcePath(str(path)); }
::rust::Vec<uint8_t> default_resource_path() { Entry entry; return bytes(vrv::Resources::GetDefaultPath()); }
#ifdef VEROVIOXIDE_TEST_HOOKS
// First-party exception injection for boundary tests.
void test_exception(int32_t kind) { Entry entry;
    switch (kind) {
    case 0: throw std::runtime_error("injected standard exception");
    case 1: throw 42;
    case 2: throw std::bad_alloc();
    default: throw std::invalid_argument("unknown test exception");
    }
}
// Test-only observation of the real private safe-host policy. Run in a child
// process because the control deliberately changes host stream and locale.
bool Native::test_host_policy(::rust::Slice<const uint8_t> data) {
    Entry entry;
    struct Comma : std::numpunct<char> {
        char do_decimal_point() const override { return ','; }
    };
    struct Host {
        std::streambuf *stream = std::cerr.rdbuf();
        std::locale locale = std::locale();
        ~Host() noexcept {
            try { std::cerr.rdbuf(stream); std::locale::global(locale); } catch (...) {}
        }
    } host;
    std::stringbuf first, second;
    std::cerr.rdbuf(&first);
    std::locale custom(std::locale::classic(), new Comma);
    std::locale::global(custom);
    impl->toolkit.LogRedirectStart();
    bool ok = std::cerr.rdbuf() == &first;
    std::cerr.rdbuf(&second); // a legitimate host change during the operation
    impl->toolkit.LogRedirectStop();
    ok = ok && std::cerr.rdbuf() == &second;
    ok = impl->toolkit.LoadData(str(data)) && ok;
    impl->toolkit.ConvertHumdrumToHumdrum("**kern\n4c\n*-\n");
    ok = ok && std::cerr.rdbuf() == &second && std::locale() == custom;
    // Check destruction with a separate safe-host instance as well.
    {
        SafeToolkit other;
        other.SetOptions("{\"setLocale\":false}");
    }
    return ok && std::cerr.rdbuf() == &second && std::locale() == custom;
}
bool test_host_policy(Native &native, ::rust::Slice<const uint8_t> data) {
    return native.test_host_policy(data);
}

#endif
bool Native::load_file(::rust::Slice<const uint8_t> value) { Entry entry; return impl->toolkit.LoadFile(str(value)); }
bool Native::load_data(::rust::Slice<const uint8_t> value) { Entry entry; return impl->toolkit.LoadData(str(value)); }
bool Native::load_zip_data_base64(::rust::Slice<const uint8_t> value) { Entry entry; return impl->toolkit.LoadZipDataBase64(str(value)); }
bool Native::load_zip_data_buffer(::rust::Slice<const uint8_t> value, int32_t length) {
    Entry entry;
    if (length < 0 || static_cast<size_t>(length) != value.size())
        throw std::invalid_argument("invalid ZIP buffer length");
    return impl->toolkit.LoadZipDataBuffer(value.data(), length);
}
bool Native::set_input_from(::rust::Slice<const uint8_t> value) { Entry entry; return impl->toolkit.SetInputFrom(str(value)); }
bool Native::set_output_to(::rust::Slice<const uint8_t> value) { Entry entry; return impl->toolkit.SetOutputTo(str(value)); }
::rust::Vec<uint8_t> Native::validate_pae(::rust::Slice<const uint8_t> a0) { Entry entry; return bytes(impl->toolkit.ValidatePAE(str(a0))); }
::rust::Vec<uint8_t> Native::validate_pae_file(::rust::Slice<const uint8_t> a0) { Entry entry; return bytes(impl->toolkit.ValidatePAEFile(str(a0))); }
bool Native::select(::rust::Slice<const uint8_t> a0) { Entry entry; return impl->toolkit.Select(str(a0)); }
void Native::redo_page_pitch_pos_layout() { Entry entry; impl->toolkit.RedoPagePitchPosLayout(); }
void Native::reset_xml_id_seed(int32_t a0) { Entry entry; impl->toolkit.ResetXmlIdSeed(a0); }
::rust::Vec<uint8_t> Native::get_option_usage_string() { Entry entry; return bytes(impl->toolkit.GetOptionUsageString()); }
::rust::Vec<uint8_t> Native::print_option_usage(::rust::Slice<const uint8_t> a0) { Entry entry; std::ostringstream output; impl->toolkit.PrintOptionUsage(str(a0), output); return bytes(output.str()); }
::rust::Vec<uint8_t> Native::render_to_svg(int32_t a0, bool a1) { Entry entry; return bytes(impl->toolkit.RenderToSVG(a0, a1)); }
int32_t Native::get_page_count() { Entry entry; return impl->toolkit.GetPageCount(); }
bool Native::set_options(::rust::Slice<const uint8_t> a0) { Entry entry; return impl->toolkit.SetOptions(str(a0)); }
::rust::Vec<uint8_t> Native::get_options() { Entry entry; return bytes(impl->toolkit.GetOptions()); }
::rust::Vec<uint8_t> Native::get_default_options() { Entry entry; return bytes(impl->toolkit.GetDefaultOptions()); }
::rust::Vec<uint8_t> Native::get_available_options() { Entry entry; return bytes(impl->toolkit.GetAvailableOptions()); }
void Native::reset_options() { Entry entry; impl->toolkit.ResetOptions(); }
::rust::Vec<uint8_t> Native::get_version() { Entry entry; return bytes(impl->toolkit.GetVersion()); }
::rust::Vec<uint8_t> Native::get_log() { Entry entry; return bytes(impl->toolkit.GetLog()); }
::rust::Vec<uint8_t> Native::get_mei(::rust::Slice<const uint8_t> a0) { Entry entry; return bytes(impl->toolkit.GetMEI(str(a0))); }
::rust::Vec<uint8_t> Native::get_humdrum() { Entry entry; return bytes(impl->toolkit.GetHumdrum()); }
::rust::Vec<uint8_t> Native::convert_humdrum_to_humdrum(::rust::Slice<const uint8_t> a0) { Entry entry; return bytes(impl->toolkit.ConvertHumdrumToHumdrum(str(a0))); }
::rust::Vec<uint8_t> Native::convert_humdrum_to_midi(::rust::Slice<const uint8_t> a0) { Entry entry; return bytes(impl->toolkit.ConvertHumdrumToMIDI(str(a0))); }
::rust::Vec<uint8_t> Native::convert_mei_to_humdrum(::rust::Slice<const uint8_t> a0) { Entry entry; return bytes(impl->toolkit.ConvertMEIToHumdrum(str(a0))); }
::rust::Vec<uint8_t> Native::render_data(::rust::Slice<const uint8_t> a0, ::rust::Slice<const uint8_t> a1) { Entry entry; return bytes(impl->toolkit.RenderData(str(a0), str(a1))); }
::rust::Vec<uint8_t> Native::render_to_midi() { Entry entry; return bytes(impl->toolkit.RenderToMIDI()); }
::rust::Vec<uint8_t> Native::render_to_pae() { Entry entry; return bytes(impl->toolkit.RenderToPAE()); }
::rust::Vec<uint8_t> Native::render_to_timemap(::rust::Slice<const uint8_t> a0) { Entry entry; return bytes(impl->toolkit.RenderToTimemap(str(a0))); }
::rust::Vec<uint8_t> Native::render_to_expansion_map() { Entry entry; return bytes(impl->toolkit.RenderToExpansionMap()); }
int32_t Native::get_scale() { Entry entry; return impl->toolkit.GetScale(); }
bool Native::set_scale(int32_t a0) { Entry entry; return impl->toolkit.SetScale(a0); }
::rust::Vec<uint8_t> Native::get_id() { Entry entry; return bytes(impl->toolkit.GetID()); }
::rust::Vec<uint8_t> Native::get_resource_path() { Entry entry; return bytes(impl->toolkit.GetResourcePath()); }
bool Native::set_resource_path(::rust::Slice<const uint8_t> a0) { Entry entry; return impl->toolkit.SetResourcePath(str(a0)); }
int32_t Native::get_page_with_element(::rust::Slice<const uint8_t> a0) { Entry entry; return impl->toolkit.GetPageWithElement(str(a0)); }
::rust::Vec<uint8_t> Native::get_element_attr(::rust::Slice<const uint8_t> a0) { Entry entry; return bytes(impl->toolkit.GetElementAttr(str(a0))); }
::rust::Vec<uint8_t> Native::get_elements_at_time(int32_t a0) { Entry entry; return bytes(impl->toolkit.GetElementsAtTime(a0)); }
int32_t Native::get_time_for_element(::rust::Slice<const uint8_t> a0) { Entry entry; return impl->toolkit.GetTimeForElement(str(a0)); }
::rust::Vec<uint8_t> Native::get_expansion_ids_for_element(::rust::Slice<const uint8_t> a0) { Entry entry; return bytes(impl->toolkit.GetExpansionIdsForElement(str(a0))); }
::rust::Vec<uint8_t> Native::get_midi_values_for_element(::rust::Slice<const uint8_t> a0) { Entry entry; return bytes(impl->toolkit.GetMIDIValuesForElement(str(a0))); }
::rust::Vec<uint8_t> Native::get_notated_id_for_element(::rust::Slice<const uint8_t> a0) { Entry entry; return bytes(impl->toolkit.GetNotatedIdForElement(str(a0))); }
::rust::Vec<uint8_t> Native::get_times_for_element(::rust::Slice<const uint8_t> a0) { Entry entry; return bytes(impl->toolkit.GetTimesForElement(str(a0))); }
::rust::Vec<uint8_t> Native::get_descriptive_features(::rust::Slice<const uint8_t> a0) { Entry entry; return bytes(impl->toolkit.GetDescriptiveFeatures(str(a0))); }
void Native::redo_layout(::rust::Slice<const uint8_t> a0) { Entry entry; impl->toolkit.RedoLayout(str(a0)); }
bool Native::edit(::rust::Slice<const uint8_t> a0) { Entry entry; return impl->toolkit.Edit(str(a0)); }
::rust::Vec<uint8_t> Native::edit_response() { Entry entry; return bytes(impl->toolkit.EditResponse()); }
::rust::Vec<uint8_t> Native::edit_status() { Entry entry; return bytes(impl->toolkit.EditStatus()); }
::rust::Vec<uint8_t> Native::export_to_music_xml() { Entry entry; return bytes(impl->toolkit.ExportToMusicXML()); }
::rust::Vec<uint8_t> Native::render_to_midi_json() { Entry entry; return bytes(impl->toolkit.RenderToMIDIJson()); }
::rust::Vec<uint8_t> Native::register_text_font(::rust::Slice<const uint8_t> a0, int32_t a1, ::rust::Slice<const uint8_t> a2) { Entry entry; return bytes(impl->toolkit.RegisterTextFont(a0.data(), a1, str(a2))); }
::rust::Vec<uint8_t> Native::register_music_font(::rust::Slice<const uint8_t> a0, int32_t a1, ::rust::Slice<const uint8_t> a2, ::rust::Slice<const uint8_t> a3) { Entry entry; return bytes(impl->toolkit.RegisterMusicFont(a0.data(), a1, str(a2), str(a3))); }
::rust::Vec<uint8_t> Native::register_text_font_base64(::rust::Slice<const uint8_t> a0, ::rust::Slice<const uint8_t> a1) { Entry entry; return bytes(impl->toolkit.RegisterTextFontBase64(str(a0), str(a1))); }
::rust::Vec<uint8_t> Native::register_music_font_base64(::rust::Slice<const uint8_t> a0, ::rust::Slice<const uint8_t> a1, ::rust::Slice<const uint8_t> a2) { Entry entry; return bytes(impl->toolkit.RegisterMusicFontBase64(str(a0), str(a1), str(a2))); }
::rust::Vec<uint8_t> Native::register_text_font_file(::rust::Slice<const uint8_t> a0, ::rust::Slice<const uint8_t> a1) { Entry entry; return bytes(impl->toolkit.RegisterTextFontFile(str(a0), str(a1))); }
::rust::Vec<uint8_t> Native::register_music_font_file(::rust::Slice<const uint8_t> a0, ::rust::Slice<const uint8_t> a1, ::rust::Slice<const uint8_t> a2) { Entry entry; return bytes(impl->toolkit.RegisterMusicFontFile(str(a0), str(a1), str(a2))); }
} // namespace verovioxide_bridge
