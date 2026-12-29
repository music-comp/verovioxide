#include "c_wrapper.h"
#include "json.hpp"
#include "pugixml.hpp"
#include "toolkit.h"
#include "vrv.h"

#include <dlfcn.h>
#include <fstream>
#include <iostream>
#include <memory>
#include <sstream>
#include <stdexcept>
#include <string>
#include <vector>

using nlohmann::json;

class HostBuffer : public std::stringbuf {
public:
    int writes = 0;
    int wrongBuffer = 0;

protected:
    std::streamsize xsputn(const char *data, std::streamsize size) override
    {
        ++writes;
        if (std::cerr.rdbuf() != this) ++wrongBuffer;
        return std::stringbuf::xsputn(data, size);
    }

    int overflow(int ch) override
    {
        ++writes;
        if (std::cerr.rdbuf() != this) ++wrongBuffer;
        return std::stringbuf::overflow(ch);
    }
};

class HostGuard {
public:
    explicit HostGuard(HostBuffer &buffer) : m_previous(std::cerr.rdbuf(&buffer)) {}
    ~HostGuard() { std::cerr.rdbuf(m_previous); }

private:
    std::streambuf *m_previous;
};

class LogGuard {
public:
    LogGuard() : m_level(vrv::logLevel), m_buffering(vrv::loggingToBuffer), m_logs(vrv::logBuffer)
    {
        vrv::EnableLog(vrv::LOG_WARNING);
        vrv::EnableLogToBuffer(true);
        vrv::logBuffer.clear();
    }
    ~LogGuard()
    {
        vrv::EnableLog(m_level);
        vrv::EnableLogToBuffer(m_buffering);
        vrv::logBuffer = m_logs;
    }

private:
    vrv::LogLevel m_level;
    bool m_buffering;
    std::vector<std::string> m_logs;
};

class Probe : public vrv::Toolkit {
public:
    Probe() : Toolkit(false) {}
    void Start() { this->LogRedirectStart(); }
    void Stop() { this->LogRedirectStop(); }
};

#ifdef HAS_CAPTURE_HOOK
class OptOutProbe : public Probe {
public:
    explicit OptOutProbe(std::streambuf *host, int *observed = NULL) : m_host(host), m_observed(observed) {}
    int Hits() const { return m_hits; }
    int WrongBuffer() const { return m_wrongBuffer; }

protected:
    bool ShouldCaptureStdErr() const noexcept override
    {
        ++m_hits;
        if (m_observed) ++*m_observed;
        if (std::cerr.rdbuf() != m_host) ++m_wrongBuffer;
        return false;
    }

private:
    std::streambuf *const m_host;
    int *const m_observed;
    mutable int m_hits = 0;
    mutable int m_wrongBuffer = 0;
};
#endif

class StopGuard {
public:
    explicit StopGuard(Probe &probe) : m_probe(probe) { m_probe.Start(); }
    ~StopGuard() { m_probe.Stop(); }

private:
    Probe &m_probe;
};

std::string ReadFile(const std::string &path)
{
    std::ifstream file(path);
    std::ostringstream text;
    text << file.rdbuf();
    return text.str();
}

int main(int argc, char **argv)
{
    if (argc != 5) return 1;
    Dl_info info;
    if (!dladdr(reinterpret_cast<void *>(&vrvToolkit_constructorNoResource), &info)) return 2;
    const std::string mode = argv[1], resources = argv[2], score = ReadFile(argv[3]), converted = ReadFile(argv[4]);
    json result;
    result["library"] = info.dli_fname;
    HostBuffer host;
    {
        HostGuard hostGuard(host);
        LogGuard logGuard;
        std::cerr << "host-before|";
        if (mode == "default") {
            Probe probe;
            if (!probe.SetResourcePath(resources)) return 3;
            probe.ResetXmlIdSeed(1357);
            probe.Start();
            result["redirectedDuring"] = std::cerr.rdbuf() != &host;
            std::cerr << "captured-marker|";
            probe.Stop();
            result["restoredAfter"] = std::cerr.rdbuf() == &host;
            result["capturedLog"] = probe.GetLog();
            result["converted"] = probe.ConvertMEIToHumdrum(converted);
            if (!probe.LoadData(score)) return 4;
            result["cacheConversion"] = probe.GetHumdrum();
            result["svg"] = probe.RenderToSVG(1, true);
            result["midi"] = probe.RenderToMIDI();
            result["timemap"] = probe.RenderToTimemap();
            result["hostAfterCall"] = std::cerr.rdbuf() == &host;
        }
#ifdef HAS_CAPTURE_HOOK
        else if (mode == "optout") {
            {
                OptOutProbe probe(&host);
                if (!probe.SetResourcePath(resources)) return 3;
                probe.ResetXmlIdSeed(1357);
                probe.Start();
                result["preservedDuring"] = std::cerr.rdbuf() == &host;
                std::cerr << "uncaptured-marker|";
                probe.Stop();
                result["preservedAfter"] = std::cerr.rdbuf() == &host;
                result["capturedLog"] = probe.GetLog();
                const int beforeConversion = probe.Hits();
                result["converted"] = probe.ConvertMEIToHumdrum(converted);
                result["conversionHits"] = probe.Hits() - beforeConversion;
                if (!probe.LoadData(score)) return 4;
                const int beforeCache = probe.Hits();
                result["cacheConversion"] = probe.GetHumdrum();
                result["cacheHits"] = probe.Hits() - beforeCache;
                result["svg"] = probe.RenderToSVG(1, true);
                result["midi"] = probe.RenderToMIDI();
                result["timemap"] = probe.RenderToTimemap();
                result["hostAfterCall"] = std::cerr.rdbuf() == &host;
                const int before = probe.Hits();
                const char *malformed = "<mei><music>";
                pugi::xml_document parsed;
                result["invalidXmlParsed"] = static_cast<bool>(parsed.load_string(malformed));
                result["invalidConversion"] = probe.ConvertMEIToHumdrum(malformed);
                result["invalidHits"] = probe.Hits() - before;
                result["wrongAtPredicate"] = probe.WrongBuffer();
            }
            result["afterDestruction"] = std::cerr.rdbuf() == &host;
            for (int i = 0; i < 2; ++i) {
                int hits = 0, wrong = 0, observed = 0;
                try {
                    OptOutProbe probe(&host, &observed);
                    if (i == 0) {
                        probe.Start();
                        std::cerr << "failure-no-stop|";
                        hits = probe.Hits();
                        wrong = probe.WrongBuffer();
                        throw std::runtime_error("simulated failure");
                    }
                    StopGuard stop(probe);
                    std::cerr << "failure-with-stop|";
                    hits = probe.Hits();
                    wrong = probe.WrongBuffer();
                    throw std::runtime_error("simulated failure");
                }
                catch (const std::runtime_error &) {
                    result["failure"][i == 0 ? "noStop" : "unwindStop"]
                        = { { "hostIntact", std::cerr.rdbuf() == &host }, { "startHits", hits },
                              { "totalHits", observed }, { "wrongBeforeUnwind", wrong } };
                }
            }
        }
#endif
        else if (mode == "raw") {
            void *toolkit = vrvToolkit_constructorNoResource();
            if (!vrvToolkit_setResourcePath(toolkit, resources.c_str())) return 3;
            vrvToolkit_resetXmlIdSeed(toolkit, 1357);
            result["converted"] = vrvToolkit_convertMEIToHumdrum(toolkit, converted.c_str());
            if (!vrvToolkit_loadData(toolkit, score.c_str())) return 4;
            result["cacheConversion"] = vrvToolkit_getHumdrum(toolkit);
            result["svg"] = vrvToolkit_renderToSVG(toolkit, 1, true);
            result["midi"] = vrvToolkit_renderToMIDI(toolkit);
            result["timemap"] = vrvToolkit_renderToTimemap(toolkit, "");
            vrvToolkit_destructor(toolkit);
            result["hostAfterCall"] = std::cerr.rdbuf() == &host;
        }
        else
            return 5;
        std::cerr << "host-after|";
        result["hostIntact"] = std::cerr.rdbuf() == &host;
        result["hostText"] = host.str();
        result["hostWrites"] = host.writes;
        result["hostWrongBuffer"] = host.wrongBuffer;
    }
    std::cout << "\nP02_RESULT=" << result.dump() << std::endl;
}
