// Binding-owned C exports. The upstream C exports remain unchanged.
#include "entry.h"
#include "c_wrapper.h"
#include <exception>
#include <iostream>
#include <sstream>
#include <new>
#include <cstring>

namespace verovioxide_binding {
std::recursive_mutex &mutex() { static std::recursive_mutex value; return value; }
bool &active() { static thread_local bool value = false; return value; }
static thread_local char pending[256] = {};
static thread_local char taken[256] = {};
static void record(const char *message) noexcept {
    if (pending[0]) return;
    size_t i = 0;
    if (message) for (; i + 1 < sizeof(pending) && message[i]; ++i) pending[i] = message[i];
    if (!i) pending[i++] = '?';
    pending[i] = 0;
}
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
extern "C" const char *verovioxide_raw_error(void) noexcept {
    return verovioxide_binding::pending[0] ? verovioxide_binding::pending : nullptr;
}
extern "C" const char *verovioxide_raw_take_error(void) noexcept {
    using namespace verovioxide_binding;
    std::memcpy(taken, pending, sizeof(taken));
    pending[0] = 0;
    return taken[0] ? taken : nullptr;
}
extern "C" void verovioxide_raw_clear_error(void) noexcept { verovioxide_binding::pending[0] = 0; }
extern "C" const char *vrvToolkit_editInfo(void *toolkit) { return vrvToolkit_editResponse(toolkit); }

extern "C" void verovioxide_guarded_enableLog(bool value) noexcept {
    verovioxide_binding::call_void([&] { enableLog(value); }, nullptr);
}

extern "C" void verovioxide_guarded_enableLogToBuffer(bool value) noexcept {
    verovioxide_binding::call_void([&] { enableLogToBuffer(value); }, nullptr);
}

extern "C" void * verovioxide_guarded_vrvToolkit_constructor() noexcept {
    return verovioxide_binding::call<void *>([&] { return vrvToolkit_constructor(); }, nullptr);
}

extern "C" void * verovioxide_guarded_vrvToolkit_constructorResourcePath(const char *resourcePath) noexcept {
    return verovioxide_binding::call<void *>([&] { return vrvToolkit_constructorResourcePath(resourcePath); }, nullptr);
}

extern "C" void * verovioxide_guarded_vrvToolkit_constructorNoResource() noexcept {
    return verovioxide_binding::call<void *>([&] { return vrvToolkit_constructorNoResource(); }, nullptr);
}

extern "C" void verovioxide_guarded_vrvToolkit_destructor(void *tkPtr) noexcept {
    verovioxide_binding::call_void([&] { vrvToolkit_destructor(tkPtr); }, nullptr);
}

extern "C" bool verovioxide_guarded_vrvToolkit_edit(void *tkPtr, const char *editorAction) noexcept {
    return verovioxide_binding::call<bool>([&] { return vrvToolkit_edit(tkPtr, editorAction); }, tkPtr);
}

extern "C" const char * verovioxide_guarded_vrvToolkit_editResponse(void *tkPtr) noexcept {
    return verovioxide_binding::call<const char *>([&] { return vrvToolkit_editResponse(tkPtr); }, tkPtr);
}

extern "C" const char * verovioxide_guarded_vrvToolkit_editStatus(void *tkPtr) noexcept {
    return verovioxide_binding::call<const char *>([&] { return vrvToolkit_editStatus(tkPtr); }, tkPtr);
}

extern "C" const char * verovioxide_guarded_vrvToolkit_exportToMusicXML(void *tkPtr) noexcept {
    return verovioxide_binding::call<const char *>([&] { return vrvToolkit_exportToMusicXML(tkPtr); }, tkPtr);
}

extern "C" bool verovioxide_guarded_vrvToolkit_exportToMusicXMLFile(void *tkPtr, const char *filename) noexcept {
    return verovioxide_binding::call<bool>([&] { return vrvToolkit_exportToMusicXMLFile(tkPtr, filename); }, tkPtr);
}

extern "C" const char * verovioxide_guarded_vrvToolkit_getAvailableOptions(void *tkPtr) noexcept {
    return verovioxide_binding::call<const char *>([&] { return vrvToolkit_getAvailableOptions(tkPtr); }, tkPtr);
}

extern "C" const char * verovioxide_guarded_vrvToolkit_getDefaultOptions(void *tkPtr) noexcept {
    return verovioxide_binding::call<const char *>([&] { return vrvToolkit_getDefaultOptions(tkPtr); }, tkPtr);
}

extern "C" const char * verovioxide_guarded_vrvToolkit_getDescriptiveFeatures(void *tkPtr, const char *options) noexcept {
    return verovioxide_binding::call<const char *>([&] { return vrvToolkit_getDescriptiveFeatures(tkPtr, options); }, tkPtr);
}

extern "C" const char * verovioxide_guarded_vrvToolkit_getElementAttr(void *tkPtr, const char *xmlId) noexcept {
    return verovioxide_binding::call<const char *>([&] { return vrvToolkit_getElementAttr(tkPtr, xmlId); }, tkPtr);
}

extern "C" const char * verovioxide_guarded_vrvToolkit_getElementsAtTime(void *tkPtr, int millisec) noexcept {
    return verovioxide_binding::call<const char *>([&] { return vrvToolkit_getElementsAtTime(tkPtr, millisec); }, tkPtr);
}

extern "C" const char * verovioxide_guarded_vrvToolkit_getExpansionIdsForElement(void *tkPtr, const char *xmlId) noexcept {
    return verovioxide_binding::call<const char *>([&] { return vrvToolkit_getExpansionIdsForElement(tkPtr, xmlId); }, tkPtr);
}

extern "C" const char * verovioxide_guarded_vrvToolkit_getHumdrum(void *tkPtr) noexcept {
    return verovioxide_binding::call<const char *>([&] { return vrvToolkit_getHumdrum(tkPtr); }, tkPtr);
}

extern "C" bool verovioxide_guarded_vrvToolkit_getHumdrumFile(void *tkPtr, const char *filename) noexcept {
    return verovioxide_binding::call<bool>([&] { return vrvToolkit_getHumdrumFile(tkPtr, filename); }, tkPtr);
}

extern "C" const char * verovioxide_guarded_vrvToolkit_getID(void *tkPtr) noexcept {
    return verovioxide_binding::call<const char *>([&] { return vrvToolkit_getID(tkPtr); }, tkPtr);
}

extern "C" const char * verovioxide_guarded_vrvToolkit_convertHumdrumToHumdrum(void *tkPtr, const char *humdrumData) noexcept {
    return verovioxide_binding::call<const char *>([&] { return vrvToolkit_convertHumdrumToHumdrum(tkPtr, humdrumData); }, tkPtr);
}

extern "C" const char * verovioxide_guarded_vrvToolkit_convertHumdrumToMIDI(void *tkPtr, const char *humdrumData) noexcept {
    return verovioxide_binding::call<const char *>([&] { return vrvToolkit_convertHumdrumToMIDI(tkPtr, humdrumData); }, tkPtr);
}

extern "C" const char * verovioxide_guarded_vrvToolkit_convertMEIToHumdrum(void *tkPtr, const char *meiData) noexcept {
    return verovioxide_binding::call<const char *>([&] { return vrvToolkit_convertMEIToHumdrum(tkPtr, meiData); }, tkPtr);
}

extern "C" const char * verovioxide_guarded_vrvToolkit_getLog(void *tkPtr) noexcept {
    return verovioxide_binding::call<const char *>([&] { return vrvToolkit_getLog(tkPtr); }, tkPtr);
}

extern "C" const char * verovioxide_guarded_vrvToolkit_getMEI(void *tkPtr, const char *options) noexcept {
    return verovioxide_binding::call<const char *>([&] { return vrvToolkit_getMEI(tkPtr, options); }, tkPtr);
}

extern "C" const char * verovioxide_guarded_vrvToolkit_getMIDIValuesForElement(void *tkPtr, const char *xmlId) noexcept {
    return verovioxide_binding::call<const char *>([&] { return vrvToolkit_getMIDIValuesForElement(tkPtr, xmlId); }, tkPtr);
}

extern "C" const char * verovioxide_guarded_vrvToolkit_getNotatedIdForElement(void *tkPtr, const char *xmlId) noexcept {
    return verovioxide_binding::call<const char *>([&] { return vrvToolkit_getNotatedIdForElement(tkPtr, xmlId); }, tkPtr);
}

extern "C" const char * verovioxide_guarded_vrvToolkit_getOptions(void *tkPtr) noexcept {
    return verovioxide_binding::call<const char *>([&] { return vrvToolkit_getOptions(tkPtr); }, tkPtr);
}

extern "C" const char * verovioxide_guarded_vrvToolkit_getOptionUsageString(void *tkPtr) noexcept {
    return verovioxide_binding::call<const char *>([&] { return vrvToolkit_getOptionUsageString(tkPtr); }, tkPtr);
}

extern "C" int verovioxide_guarded_vrvToolkit_getPageCount(void *tkPtr) noexcept {
    return verovioxide_binding::call<int>([&] { return vrvToolkit_getPageCount(tkPtr); }, tkPtr);
}

extern "C" int verovioxide_guarded_vrvToolkit_getPageWithElement(void *tkPtr, const char *xmlId) noexcept {
    return verovioxide_binding::call<int>([&] { return vrvToolkit_getPageWithElement(tkPtr, xmlId); }, tkPtr);
}

extern "C" const char * verovioxide_guarded_vrvToolkit_getResourcePath(void *tkPtr) noexcept {
    return verovioxide_binding::call<const char *>([&] { return vrvToolkit_getResourcePath(tkPtr); }, tkPtr);
}

extern "C" int verovioxide_guarded_vrvToolkit_getScale(void *tkPtr) noexcept {
    return verovioxide_binding::call<int>([&] { return vrvToolkit_getScale(tkPtr); }, tkPtr);
}

extern "C" double verovioxide_guarded_vrvToolkit_getTimeForElement(void *tkPtr, const char *xmlId) noexcept {
    return verovioxide_binding::call<double>([&] { return vrvToolkit_getTimeForElement(tkPtr, xmlId); }, tkPtr);
}

extern "C" const char * verovioxide_guarded_vrvToolkit_getTimesForElement(void *tkPtr, const char *xmlId) noexcept {
    return verovioxide_binding::call<const char *>([&] { return vrvToolkit_getTimesForElement(tkPtr, xmlId); }, tkPtr);
}

extern "C" const char * verovioxide_guarded_vrvToolkit_getVersion(void *tkPtr) noexcept {
    return verovioxide_binding::call<const char *>([&] { return vrvToolkit_getVersion(tkPtr); }, tkPtr);
}

extern "C" bool verovioxide_guarded_vrvToolkit_loadData(void *tkPtr, const char *data) noexcept {
    return verovioxide_binding::call<bool>([&] { return vrvToolkit_loadData(tkPtr, data); }, tkPtr);
}

extern "C" bool verovioxide_guarded_vrvToolkit_loadFile(void *tkPtr, const char *filename) noexcept {
    return verovioxide_binding::call<bool>([&] { return vrvToolkit_loadFile(tkPtr, filename); }, tkPtr);
}

extern "C" bool verovioxide_guarded_vrvToolkit_loadZipDataBase64(void *tkPtr, const char *data) noexcept {
    return verovioxide_binding::call<bool>([&] { return vrvToolkit_loadZipDataBase64(tkPtr, data); }, tkPtr);
}

extern "C" bool verovioxide_guarded_vrvToolkit_loadZipDataBuffer(void *tkPtr, const unsigned char *data, int length) noexcept {
    return verovioxide_binding::call<bool>([&] { return vrvToolkit_loadZipDataBuffer(tkPtr, data, length); }, tkPtr);
}

extern "C" const char * verovioxide_guarded_vrvToolkit_registerTextFont(void *tkPtr, const unsigned char *data, int length, const char *alias) noexcept {
    return verovioxide_binding::call<const char *>([&] { return vrvToolkit_registerTextFont(tkPtr, data, length, alias); }, tkPtr);
}

extern "C" const char * verovioxide_guarded_vrvToolkit_registerMusicFont(
    void *tkPtr, const unsigned char *data, int length, const char *smuflMetadataJson, const char *alias) noexcept {
    return verovioxide_binding::call<const char *>([&] { return vrvToolkit_registerMusicFont(tkPtr, data, length, smuflMetadataJson, alias); }, tkPtr);
}

extern "C" const char * verovioxide_guarded_vrvToolkit_registerTextFontBase64(void *tkPtr, const char *data, const char *alias) noexcept {
    return verovioxide_binding::call<const char *>([&] { return vrvToolkit_registerTextFontBase64(tkPtr, data, alias); }, tkPtr);
}

extern "C" const char * verovioxide_guarded_vrvToolkit_registerMusicFontBase64(
    void *tkPtr, const char *data, const char *smuflMetadataJson, const char *alias) noexcept {
    return verovioxide_binding::call<const char *>([&] { return vrvToolkit_registerMusicFontBase64(tkPtr, data, smuflMetadataJson, alias); }, tkPtr);
}

extern "C" const char * verovioxide_guarded_vrvToolkit_registerTextFontFile(void *tkPtr, const char *filename, const char *alias) noexcept {
    return verovioxide_binding::call<const char *>([&] { return vrvToolkit_registerTextFontFile(tkPtr, filename, alias); }, tkPtr);
}

extern "C" const char * verovioxide_guarded_vrvToolkit_registerMusicFontFile(
    void *tkPtr, const char *filename, const char *smuflMetadataFilename, const char *alias) noexcept {
    return verovioxide_binding::call<const char *>([&] { return vrvToolkit_registerMusicFontFile(tkPtr, filename, smuflMetadataFilename, alias); }, tkPtr);
}

extern "C" void verovioxide_guarded_vrvToolkit_redoLayout(void *tkPtr, const char *c_options) noexcept {
    verovioxide_binding::call_void([&] { vrvToolkit_redoLayout(tkPtr, c_options); }, tkPtr);
}

extern "C" void verovioxide_guarded_vrvToolkit_redoPagePitchPosLayout(void *tkPtr) noexcept {
    verovioxide_binding::call_void([&] { vrvToolkit_redoPagePitchPosLayout(tkPtr); }, tkPtr);
}

extern "C" const char * verovioxide_guarded_vrvToolkit_renderData(void *tkPtr, const char *data, const char *options) noexcept {
    return verovioxide_binding::call<const char *>([&] { return vrvToolkit_renderData(tkPtr, data, options); }, tkPtr);
}

extern "C" const char * verovioxide_guarded_vrvToolkit_renderToExpansionMap(void *tkPtr) noexcept {
    return verovioxide_binding::call<const char *>([&] { return vrvToolkit_renderToExpansionMap(tkPtr); }, tkPtr);
}

extern "C" bool verovioxide_guarded_vrvToolkit_renderToExpansionMapFile(void *tkPtr, const char *filename) noexcept {
    return verovioxide_binding::call<bool>([&] { return vrvToolkit_renderToExpansionMapFile(tkPtr, filename); }, tkPtr);
}

extern "C" const char * verovioxide_guarded_vrvToolkit_renderToMIDI(void *tkPtr) noexcept {
    return verovioxide_binding::call<const char *>([&] { return vrvToolkit_renderToMIDI(tkPtr); }, tkPtr);
}

extern "C" bool verovioxide_guarded_vrvToolkit_renderToMIDIFile(void *tkPtr, const char *filename) noexcept {
    return verovioxide_binding::call<bool>([&] { return vrvToolkit_renderToMIDIFile(tkPtr, filename); }, tkPtr);
}

extern "C" const char * verovioxide_guarded_vrvToolkit_renderToMIDIJson(void *tkPtr) noexcept {
    return verovioxide_binding::call<const char *>([&] { return vrvToolkit_renderToMIDIJson(tkPtr); }, tkPtr);
}

extern "C" bool verovioxide_guarded_vrvToolkit_renderToMIDIJsonFile(void *tkPtr, const char *filename) noexcept {
    return verovioxide_binding::call<bool>([&] { return vrvToolkit_renderToMIDIJsonFile(tkPtr, filename); }, tkPtr);
}

extern "C" const char * verovioxide_guarded_vrvToolkit_renderToPAE(void *tkPtr) noexcept {
    return verovioxide_binding::call<const char *>([&] { return vrvToolkit_renderToPAE(tkPtr); }, tkPtr);
}

extern "C" bool verovioxide_guarded_vrvToolkit_renderToPAEFile(void *tkPtr, const char *filename) noexcept {
    return verovioxide_binding::call<bool>([&] { return vrvToolkit_renderToPAEFile(tkPtr, filename); }, tkPtr);
}

extern "C" const char * verovioxide_guarded_vrvToolkit_renderToSVG(void *tkPtr, int page_no, bool xmlDeclaration) noexcept {
    return verovioxide_binding::call<const char *>([&] { return vrvToolkit_renderToSVG(tkPtr, page_no, xmlDeclaration); }, tkPtr);
}

extern "C" bool verovioxide_guarded_vrvToolkit_renderToSVGFile(void *tkPtr, const char *filename, int pageNo) noexcept {
    return verovioxide_binding::call<bool>([&] { return vrvToolkit_renderToSVGFile(tkPtr, filename, pageNo); }, tkPtr);
}

extern "C" const char * verovioxide_guarded_vrvToolkit_renderToTimemap(void *tkPtr, const char *c_options) noexcept {
    return verovioxide_binding::call<const char *>([&] { return vrvToolkit_renderToTimemap(tkPtr, c_options); }, tkPtr);
}

extern "C" bool verovioxide_guarded_vrvToolkit_renderToTimemapFile(void *tkPtr, const char *filename, const char *c_options) noexcept {
    return verovioxide_binding::call<bool>([&] { return vrvToolkit_renderToTimemapFile(tkPtr, filename, c_options); }, tkPtr);
}

extern "C" void verovioxide_guarded_vrvToolkit_resetOptions(void *tkPtr) noexcept {
    verovioxide_binding::call_void([&] { vrvToolkit_resetOptions(tkPtr); }, tkPtr);
}

extern "C" void verovioxide_guarded_vrvToolkit_resetXmlIdSeed(void *tkPtr, int seed) noexcept {
    verovioxide_binding::call_void([&] { vrvToolkit_resetXmlIdSeed(tkPtr, seed); }, tkPtr);
}

extern "C" bool verovioxide_guarded_vrvToolkit_saveFile(void *tkPtr, const char *filename, const char *c_options) noexcept {
    return verovioxide_binding::call<bool>([&] { return vrvToolkit_saveFile(tkPtr, filename, c_options); }, tkPtr);
}

extern "C" bool verovioxide_guarded_vrvToolkit_select(void *tkPtr, const char *selection) noexcept {
    return verovioxide_binding::call<bool>([&] { return vrvToolkit_select(tkPtr, selection); }, tkPtr);
}

extern "C" bool verovioxide_guarded_vrvToolkit_setInputFrom(void *tkPtr, const char *inputFrom) noexcept {
    return verovioxide_binding::call<bool>([&] { return vrvToolkit_setInputFrom(tkPtr, inputFrom); }, tkPtr);
}

extern "C" bool verovioxide_guarded_vrvToolkit_setOptions(void *tkPtr, const char *options) noexcept {
    return verovioxide_binding::call<bool>([&] { return vrvToolkit_setOptions(tkPtr, options); }, tkPtr);
}

extern "C" bool verovioxide_guarded_vrvToolkit_setOutputTo(void *tkPtr, const char *outputTo) noexcept {
    return verovioxide_binding::call<bool>([&] { return vrvToolkit_setOutputTo(tkPtr, outputTo); }, tkPtr);
}

extern "C" bool verovioxide_guarded_vrvToolkit_setResourcePath(void *tkPtr, const char *path) noexcept {
    return verovioxide_binding::call<bool>([&] { return vrvToolkit_setResourcePath(tkPtr, path); }, tkPtr);
}

extern "C" bool verovioxide_guarded_vrvToolkit_setScale(void *tkPtr, int scale) noexcept {
    return verovioxide_binding::call<bool>([&] { return vrvToolkit_setScale(tkPtr, scale); }, tkPtr);
}

extern "C" const char * verovioxide_guarded_vrvToolkit_validatePAE(void *tkPtr, const char *data) noexcept {
    return verovioxide_binding::call<const char *>([&] { return vrvToolkit_validatePAE(tkPtr, data); }, tkPtr);
}

extern "C" const char * verovioxide_guarded_vrvToolkit_validatePAEFile(void *tkPtr, const char *filename) noexcept {
    return verovioxide_binding::call<const char *>([&] { return vrvToolkit_validatePAEFile(tkPtr, filename); }, tkPtr);
}

extern "C" const char * verovioxide_guarded_vrvToolkit_editInfo(void *tkPtr) noexcept {
    return verovioxide_binding::call<const char *>([&] { return vrvToolkit_editResponse(tkPtr); }, tkPtr);
}

// Fault injection for the raw boundary's return categories and capture cleanup.
// This function is unsafe on the Rust side and intended only for tests.
extern "C" bool verovioxide_raw_test_exception(void *toolkit, int kind) noexcept {
    return verovioxide_binding::call<bool>([&]() -> bool {
        std::stringbuf temporary;
        std::cerr.rdbuf(&temporary);
        if (kind == 0) throw std::runtime_error("injected standard exception");
        if (kind == 1) throw 42;
        throw std::bad_alloc();
    }, toolkit);
}
