#include "c_wrapper.h"
#include "json.hpp"
#include "toolkit.h"

#include <csignal>
#include <dlfcn.h>
#include <fstream>
#include <iostream>
#include <memory>
#include <sstream>
#include <string>
#include <sys/resource.h>

using nlohmann::json;

std::string ReadFile(const std::string &path)
{
    std::ifstream file(path);
    std::ostringstream text;
    text << file.rdbuf();
    return text.str();
}

// Compare the musical spine without generated XML IDs, which may change on reload.
std::string MusicalSpine(const std::string &humdrum)
{
    std::istringstream input(humdrum);
    std::ostringstream output;
    std::string line;
    while (std::getline(input, line)) output << line.substr(0, line.find('\t')) << '\n';
    return output.str();
}

class Adapter {
public:
    explicit Adapter(const std::string &resources, bool raw) : m_raw(raw)
    {
        if (raw) {
            m_handle = vrvToolkit_constructorNoResource();
            if (!vrvToolkit_setResourcePath(m_handle, resources.c_str())) std::abort();
            vrvToolkit_resetXmlIdSeed(m_handle, 1357);
        }
        else {
            m_toolkit.reset(new vrv::Toolkit(false));
            if (!m_toolkit->SetResourcePath(resources)) std::abort();
            m_toolkit->ResetXmlIdSeed(1357);
        }
    }

    ~Adapter()
    {
        if (m_raw) vrvToolkit_destructor(m_handle);
    }

    bool Load(const std::string &score)
    {
        return m_raw ? vrvToolkit_loadData(m_handle, score.c_str()) : m_toolkit->LoadData(score);
    }

    std::string Convert(const std::string &score)
    {
        return m_raw ? std::string(vrvToolkit_convertMEIToHumdrum(m_handle, score.c_str()))
                     : m_toolkit->ConvertMEIToHumdrum(score);
    }

    std::string Filter(const std::string &score)
    {
        return m_raw ? std::string(vrvToolkit_convertHumdrumToHumdrum(m_handle, score.c_str()))
                     : m_toolkit->ConvertHumdrumToHumdrum(score);
    }

    std::string Humdrum() { return m_raw ? std::string(vrvToolkit_getHumdrum(m_handle)) : m_toolkit->GetHumdrum(); }

    const char *Pointer() { return m_raw ? vrvToolkit_getHumdrum(m_handle) : m_toolkit->GetHumdrumBuffer(); }

    void Clear(const std::string &score)
    {
        if (m_raw) {
            if (!this->Load(score)) std::abort();
        }
        else {
            m_toolkit->ClearHumdrumBuffer();
        }
    }

    std::string Expected(const std::string &family)
    {
        if (m_raw) {
            if (family == "mei") return vrvToolkit_getMEI(m_handle, "");
            if (family == "svg") return vrvToolkit_renderToSVG(m_handle, 1, true);
            if (family == "humdrum") return vrvToolkit_getHumdrum(m_handle);
            if (family == "pae") return vrvToolkit_renderToPAE(m_handle);
            if (family == "midi") return vrvToolkit_renderToMIDI(m_handle);
            if (family == "midi-json") return vrvToolkit_renderToMIDIJson(m_handle);
            if (family == "timemap") return vrvToolkit_renderToTimemap(m_handle, "");
            if (family == "expansion") return vrvToolkit_renderToExpansionMap(m_handle);
            if (family == "musicxml") return vrvToolkit_exportToMusicXML(m_handle);
        }
        else {
            if (family == "mei") return m_toolkit->GetMEI();
            if (family == "svg") return m_toolkit->RenderToSVG(1, true);
            if (family == "humdrum") return m_toolkit->GetHumdrum();
            if (family == "pae") return m_toolkit->RenderToPAE();
            if (family == "midi") return m_toolkit->RenderToMIDI();
            if (family == "midi-json") return m_toolkit->RenderToMIDIJson();
            if (family == "timemap") return m_toolkit->RenderToTimemap();
            if (family == "expansion") return m_toolkit->RenderToExpansionMap();
            if (family == "musicxml") return m_toolkit->ExportToMusicXML();
        }
        std::abort();
    }

    bool Write(const std::string &family, const std::string &path, int page)
    {
        if (m_raw) {
            if (family == "mei") return vrvToolkit_saveFile(m_handle, path.c_str(), "");
            if (family == "svg") return vrvToolkit_renderToSVGFile(m_handle, path.c_str(), page);
            if (family == "humdrum") return vrvToolkit_getHumdrumFile(m_handle, path.c_str());
            if (family == "pae") return vrvToolkit_renderToPAEFile(m_handle, path.c_str());
            if (family == "midi") return vrvToolkit_renderToMIDIFile(m_handle, path.c_str());
            if (family == "midi-json") return vrvToolkit_renderToMIDIJsonFile(m_handle, path.c_str());
            if (family == "timemap") return vrvToolkit_renderToTimemapFile(m_handle, path.c_str(), "");
            if (family == "expansion") return vrvToolkit_renderToExpansionMapFile(m_handle, path.c_str());
            if (family == "musicxml") return vrvToolkit_exportToMusicXMLFile(m_handle, path.c_str());
        }
        else {
            if (family == "mei") return m_toolkit->SaveFile(path);
            if (family == "svg") return m_toolkit->RenderToSVGFile(path, page);
            if (family == "humdrum") return m_toolkit->GetHumdrumFile(path);
            if (family == "pae") return m_toolkit->RenderToPAEFile(path);
            if (family == "midi") return m_toolkit->RenderToMIDIFile(path);
            if (family == "midi-json") return m_toolkit->RenderToMIDIJsonFile(path);
            if (family == "timemap") return m_toolkit->RenderToTimemapFile(path);
            if (family == "expansion") return m_toolkit->RenderToExpansionMapFile(path);
            if (family == "musicxml") return m_toolkit->ExportToMusicXMLFile(path);
        }
        std::abort();
    }

private:
    bool m_raw;
    void *m_handle = NULL;
    std::unique_ptr<vrv::Toolkit> m_toolkit;
};

int main(int argc, char **argv)
{
    if (argc < 4) return 1;
    Dl_info info;
    if (!dladdr(reinterpret_cast<void *>(&vrvToolkit_constructorNoResource), &info)) return 2;
    const std::string library = info.dli_fname;
    const std::string mode = argv[1];
    const std::string resources = argv[2];
    const bool raw = std::string(argv[3]) == "raw";
    json result;
    result["library"] = library;
    if (mode == "life" || mode == "life-fixed") {
        if (argc != 8) return 3;
        const std::string loadedA = ReadFile(argv[4]), loadedB = ReadFile(argv[5]);
        const std::string convertedA = ReadFile(argv[6]), convertedB = ReadFile(argv[7]);
        Adapter a(resources, raw);
        if (!a.Load(loadedA)) return 4;
        const std::string expectedA = a.Convert(convertedA);
        const char *savedA = a.Pointer();
        std::unique_ptr<Adapter> b(new Adapter(resources, raw));
        if (!b->Load(loadedB)) return 4;
        const std::string expectedB = b->Convert(convertedB);
        result["distinct"] = !expectedA.empty() && !expectedB.empty() && expectedA != expectedB;
        const std::string afterB = a.Humdrum();
        result["aAfterB"] = afterB == expectedA;
        result["aGotB"] = afterB == expectedB;
        result["bAfterA"] = b->Humdrum() == expectedB;
        {
            Adapter c(resources, raw);
            result["aAfterCreateC"] = a.Humdrum() == expectedA;
        }
        b->Clear(loadedB);
        result["aAfterClearB"] = a.Humdrum() == expectedA;
        const std::string regeneratedB = b->Humdrum();
        b.reset();
        result["aAfterDropB"] = a.Humdrum() == expectedA;
        if (mode == "life-fixed") result["savedPointerValid"] = std::string(savedA) == expectedA;
        a.Clear(loadedA);
        const std::string regenerated = a.Humdrum();
        result["clearRegeneratesLoaded"] = !regenerated.empty() && MusicalSpine(regenerated) != MusicalSpine(expectedA);
        result["clearStable"] = a.Humdrum() == regenerated;
        std::string referenceA, referenceB;
        {
            Adapter reference(resources, raw);
            if (!reference.Load(loadedA)) return 4;
            referenceA = reference.Humdrum();
        }
        {
            Adapter reference(resources, raw);
            if (!reference.Load(loadedB)) return 4;
            referenceB = reference.Humdrum();
        }
        result["clearMatchesLoadedA"] = MusicalSpine(regenerated) == MusicalSpine(referenceA);
        result["clearMatchesLoadedB"] = MusicalSpine(regeneratedB) == MusicalSpine(referenceB);
        result["loadedScoresDistinct"] = !referenceA.empty() && MusicalSpine(referenceA) != MusicalSpine(referenceB);
        bool repeated = true;
        for (int i = 0; i < 4; ++i) {
            Adapter temp(resources, raw);
            if (!temp.Load(loadedB) || temp.Convert(convertedB) != expectedB) repeated = false;
        }
        result["repeated"] = repeated;
        {
            Adapter filteredA(resources, raw);
            const std::string first = filteredA.Filter("**kern\n*M2/4\n=1\n4c\n4d\n==\n*-\n");
            Adapter filteredB(resources, raw);
            const std::string second = filteredB.Filter("**kern\n*M2/4\n=1\n4e\n4f\n==\n*-\n");
            result["filterDistinct"] = !first.empty() && !second.empty() && first != second;
            result["filterRetainsA"] = filteredA.Humdrum() == first;
            result["filterRetainsB"] = filteredB.Humdrum() == second;
        }
    }
    else if (mode == "interaction") {
        if (argc != 7) return 3;
        const std::string scoreA = ReadFile(argv[4]), scoreB = ReadFile(argv[5]), dir = argv[6];
        Adapter a(resources, raw);
        const std::string expectedA = a.Convert(scoreA);
        Adapter b(resources, raw);
        const std::string expectedB = b.Convert(scoreB);
        const bool writtenA = a.Write("humdrum", dir + "/a", 1);
        const bool writtenB = b.Write("humdrum", dir + "/b", 1);
        const std::string actualA = ReadFile(dir + "/a"), actualB = ReadFile(dir + "/b");
        result["writtenA"] = writtenA;
        result["writtenB"] = writtenB;
        result["aOwn"] = !expectedA.empty() && actualA == expectedA;
        result["aGotB"] = !expectedB.empty() && actualA == expectedB;
        result["bOwn"] = !expectedB.empty() && actualB == expectedB;
    }
    else if (mode == "file") {
        if (argc != 9) return 3;
        const std::string score = ReadFile(argv[4]), family = argv[5], path = argv[6], condition = argv[7];
        const int page = std::stoi(argv[8]);
        Adapter toolkit(resources, raw);
        if (condition != "unloaded" && !toolkit.Load(score)) return 4;
        if (condition == "normal") result["expected"] = toolkit.Expected(family);
        if (condition == "cap") {
            const rlimit limit = { 1, 1 };
            if (setrlimit(RLIMIT_FSIZE, &limit) != 0 || std::signal(SIGXFSZ, SIG_IGN) == SIG_ERR) return 5;
        }
        result["ok"] = toolkit.Write(family, path, page);
    }
    else if (mode == "timing") {
        if (argc != 6 || raw) return 3;
        vrv::Toolkit toolkit(false);
        if (!toolkit.SetResourcePath(resources)) return 4;
        toolkit.ResetXmlIdSeed(1357);
        if (!toolkit.LoadData(ReadFile(argv[4]))) return 4;
        for (const std::string id : { "target", "target-rend2", "missing-id" }) {
            result[id]["scalar"] = toolkit.GetTimeForElement(id);
            result[id]["detailed"] = json::parse(toolkit.GetTimesForElement(id));
        }
        result["svg"] = toolkit.RenderToSVG(1, true);
        result["midi"] = toolkit.RenderToMIDI();
        result["timemap"] = json::parse(toolkit.RenderToTimemap());
        if (!toolkit.LoadData(ReadFile(argv[5]))) return 4;
        result["reload"] = json::parse(toolkit.GetTimesForElement("target"));
    }
    else
        return 3;
    std::cout << result.dump() << std::endl;
}
