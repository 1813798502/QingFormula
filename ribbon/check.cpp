// Standalone smoke test. No registration, documents, or running Office process needed.
#include "Connect.cpp"
#include <stdio.h>
#define CHECK(v) do {if(!(v)){printf("Failure at line %d\n",__LINE__);return 1;}}while(0)
int main() {
    HMODULE lib=LoadLibraryW(sizeof(void*)==8?L"QingFormula.Office64.dll":L"QingFormula.Office32.dll");
    CHECK(lib);
    auto make=reinterpret_cast<decltype(&DllGetClassObject)>(GetProcAddress(lib,"DllGetClassObject"));
    auto unload=reinterpret_cast<decltype(&DllCanUnloadNow)>(GetProcAddress(lib,"DllCanUnloadNow"));
    CHECK(make && unload && unload()==S_OK);
    IClassFactory* f=nullptr;
    CHECK(make(plugin,IID_IClassFactory,(void**)&f)==S_OK);
    Lifecycle* c=nullptr;
    CHECK(f->CreateInstance(nullptr,extensibility,(void**)&c)==S_OK);
    SAFEARRAY* custom=nullptr;
    CHECK(c->OnConnection(nullptr,1,nullptr,&custom)==S_OK);
    CHECK(c->OnStartupComplete(&custom)==S_OK);
    Ribbon* r=nullptr;
    CHECK(c->QueryInterface(ribbon,(void**)&r)==S_OK);
    BSTR b=nullptr;
    CHECK(r->GetCustomUI(nullptr,&b)==S_OK && b && lstrcmpW(b,xml)==0);
    int n=0;
    for(wchar_t* s=b;(s=wcsstr(s,L"onAction=\""));){
        s+=10;
        wchar_t* end=wcschr(s,L'"');
        CHECK(end);
        *end=0;
        DISPID id=0;
        CHECK(c->GetIDsOfNames(IID_NULL,&s,1,0,&id)==S_OK && id==101+n);
        ++n;
        s=end+1;
    }
    CHECK(n==8);
    SysFreeString(b);
    r->Release();
    CHECK(c->OnBeginShutdown(&custom)==S_OK);
    CHECK(c->OnDisconnection(0,&custom)==S_OK);
    c->Release();
    f->Release();
    CHECK(unload()==S_OK);
    FreeLibrary(lib);
    printf("PASS %u-bit COM lifecycle, ribbon XML, 8 callbacks and unload\n",(unsigned)sizeof(void*)*8);
}
