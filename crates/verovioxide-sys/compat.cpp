// Compatibility for the pre-6.5 C wrapper name. The returned string remains
// owned by the stock toolkit, with the same lifetime as editResponse.
extern "C" const char *vrvToolkit_editResponse(void *);
extern "C" const char *vrvToolkit_editInfo(void *toolkit)
{
    return vrvToolkit_editResponse(toolkit);
}
