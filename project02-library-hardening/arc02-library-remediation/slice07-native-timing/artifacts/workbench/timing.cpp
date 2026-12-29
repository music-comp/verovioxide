#include "toolkit.h"

#include <fstream>
#include <iostream>
#include <sstream>
#include <string>

std::string ReadFile(const std::string &path)
{
    std::ifstream input(path);
    std::ostringstream contents;
    contents << input.rdbuf();
    return contents.str();
}

void WriteFile(const std::string &path, const std::string &contents)
{
    std::ofstream output(path, std::ios::binary);
    output << contents;
}

int main(int argc, char **argv)
{
    if (argc != 8) return 1;
    const std::string score = ReadFile(argv[1]);
    const std::string reload = ReadFile(argv[2]);
    const std::string resources = argv[3];
    const std::string mode = argv[4];
    const std::string order = argv[5];
    const std::string output = argv[6];
    const std::string id = argv[7];
    vrv::Toolkit toolkit(false);
    if (!toolkit.SetResourcePath(resources)) return 2;
    if (mode == "never" && !toolkit.SetOptions(R"({"expandNever":true})")) return 3;
    if (mode == "always" && !toolkit.SetOptions(R"({"expandAlways":true})")) return 3;
    toolkit.ResetXmlIdSeed(1357);
    if (!toolkit.LoadData(score)) return 4;

    int scalar = 0;
    std::string detailed;
    if (order == "scalar-first") {
        scalar = toolkit.GetTimeForElement(id);
        detailed = toolkit.GetTimesForElement(id);
    }
    else {
        detailed = toolkit.GetTimesForElement(id);
        scalar = toolkit.GetTimeForElement(id);
    }
    const int missingScalar = toolkit.GetTimeForElement("missing-id");
    const std::string missingDetailed = toolkit.GetTimesForElement("missing-id");
    WriteFile(output + ".svg", toolkit.RenderToSVG(1, false));
    WriteFile(output + ".midi64", toolkit.RenderToMIDI());
    WriteFile(output + ".timemap", toolkit.RenderToTimemap("{}"));
    if (!toolkit.LoadData(reload)) return 5;
    const int reloadScalar = toolkit.GetTimeForElement(id);
    const std::string reloadDetailed = toolkit.GetTimesForElement(id);
    std::cout << "{\"scalar\":" << scalar << ",\"detailed\":" << detailed << ",\"missingScalar\":" << missingScalar
              << ",\"missingDetailed\":" << missingDetailed << ",\"reloadScalar\":" << reloadScalar
              << ",\"reloadDetailed\":" << reloadDetailed << "}\n";
    return 0;
}
