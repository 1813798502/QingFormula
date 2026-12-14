// Stateless native Office add-in. Never retain document or application references.
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <oleauto.h>
#include <olectl.h>
#include "ribbon_xml.h"

static HINSTANCE module;
static LONG users;
static const GUID plugin={0x6c00a1f3,0xe996,0x4a41,{0xac,0x97,0x52,0xea,0xfb,0xe9,0xbd,0x71}};
static const GUID extensibility={0xb65ad801,0xabaf,0x11d0,{0xbb,0x8b,0,0xa0,0xc9,0x0f,0x27,0x44}};
static const GUID ribbon={0x000c0396,0,0,{0xc0,0,0,0,0,0,0,0x46}};

struct Lifecycle : IDispatch {
    virtual HRESULT STDMETHODCALLTYPE OnConnection(IDispatch*,LONG,IDispatch*,SAFEARRAY**)=0;
    virtual HRESULT STDMETHODCALLTYPE OnDisconnection(LONG,SAFEARRAY**)=0;
    virtual HRESULT STDMETHODCALLTYPE OnAddInsUpdate(SAFEARRAY**)=0;
    virtual HRESULT STDMETHODCALLTYPE OnStartupComplete(SAFEARRAY**)=0;
    virtual HRESULT STDMETHODCALLTYPE OnBeginShutdown(SAFEARRAY**)=0;
};
struct Ribbon : IDispatch {
    virtual HRESULT STDMETHODCALLTYPE GetCustomUI(BSTR,BSTR*)=0;
};
static const wchar_t* const actions[]={L"open",L"read",L"capture",L"mini",L"number",L"reference",L"style",L"batch"};
static constexpr int count=sizeof(actions)/sizeof(actions[0]);

static bool directory(HMODULE h, wchar_t* buf, int capacity, wchar_t** name) {
    DWORD n=GetModuleFileNameW(h,buf,capacity);
    if(!n || n>=(DWORD)capacity) return false;
    while(n && buf[n-1]!=L'\\') --n;
    *name=buf+n;
    return n!=0;
}
static bool launch(int index) {
    wchar_t path[2048],dir[2048],cmd[2304],*name;
    if(!directory(nullptr,path,2048,&name)) return false;
    const wchar_t* app=!lstrcmpiW(name,L"WINWORD.EXE")?L"word":!lstrcmpiW(name,L"wps.exe")?L"wps":nullptr;
    if(!app || !directory(module,dir,2048,&name)) return false;
    *name=0;
    if(name-dir>2000) return false;
    lstrcpyW(path,dir);
    lstrcatW(path,L"轻公式.exe");
    lstrcpyW(cmd,L"\"");
    lstrcatW(cmd,path);
    lstrcatW(cmd,L"\" --ribbon ");
    lstrcatW(cmd,app);
    lstrcatW(cmd,L" ");
    lstrcatW(cmd,actions[index]);
    STARTUPINFOW startup={};
    startup.cb=sizeof(startup);
    PROCESS_INFORMATION pi={};
    if(!CreateProcessW(path,cmd,nullptr,nullptr,FALSE,0,nullptr,dir,&startup,&pi)) return false;
    AllowSetForegroundWindow(pi.dwProcessId);
    CloseHandle(pi.hThread);
    CloseHandle(pi.hProcess);
    return true;
}

class Addin final : public Lifecycle, public Ribbon {
public:
    HRESULT STDMETHODCALLTYPE QueryInterface(REFIID iid,void** out) override {
        if(!out) return E_POINTER;
        *out=nullptr;
        if(iid==IID_IUnknown || iid==IID_IDispatch || iid==extensibility) *out=static_cast<Lifecycle*>(this);
        else if(iid==ribbon) *out=static_cast<Ribbon*>(this);
        else return E_NOINTERFACE;
        AddRef();
        return S_OK;
    }
    ULONG STDMETHODCALLTYPE AddRef() override {return InterlockedIncrement(&users);}
    ULONG STDMETHODCALLTYPE Release() override {return InterlockedDecrement(&users);}
    HRESULT STDMETHODCALLTYPE OnConnection(IDispatch*,LONG,IDispatch*,SAFEARRAY**) override {return S_OK;}
    HRESULT STDMETHODCALLTYPE OnDisconnection(LONG,SAFEARRAY**) override {return S_OK;}
    HRESULT STDMETHODCALLTYPE OnAddInsUpdate(SAFEARRAY**) override {return S_OK;}
    HRESULT STDMETHODCALLTYPE OnStartupComplete(SAFEARRAY**) override {return S_OK;}
    HRESULT STDMETHODCALLTYPE OnBeginShutdown(SAFEARRAY**) override {return S_OK;}
    HRESULT STDMETHODCALLTYPE GetCustomUI(BSTR,BSTR* out) override {
        if(!out) return E_POINTER;
        wchar_t path[2048], *name;
        bool wps=directory(nullptr,path,2048,&name) && !lstrcmpiW(name,L"wps.exe");
        *out=SysAllocString(wps?wpsXml:xml);
        return *out ? S_OK:E_OUTOFMEMORY;
    }
    HRESULT STDMETHODCALLTYPE GetTypeInfoCount(UINT* n) override {
        if(!n) return E_POINTER;
        *n=0;
        return S_OK;
    }
    HRESULT STDMETHODCALLTYPE GetTypeInfo(UINT,LCID,ITypeInfo**) override {return DISP_E_BADINDEX;}
    HRESULT STDMETHODCALLTYPE GetIDsOfNames(REFIID,LPOLESTR* names,UINT n,LCID,DISPID* ids) override {
        if(!names || !ids || !n || !names[0]) return E_INVALIDARG;
        for(UINT i=0;i<n;i++) ids[i]=DISPID_UNKNOWN;
        if(!lstrcmpiW(names[0],L"GetCustomUI")) ids[0]=100;
        for(int i=0;i<count;i++) if(!lstrcmpiW(names[0],actions[i])) ids[0]=101+i;
        return n==1 && ids[0]!=DISPID_UNKNOWN?S_OK:DISP_E_UNKNOWNNAME;
    }
    HRESULT STDMETHODCALLTYPE Invoke(DISPID id,REFIID,LCID,WORD flags,DISPPARAMS*,VARIANT* result,EXCEPINFO*,UINT*) override {
        if(result) VariantInit(result);
        if(!(flags & DISPATCH_METHOD)) return DISP_E_MEMBERNOTFOUND;
        if(id==100 && result) {
            result->vt=VT_BSTR;
            return GetCustomUI(nullptr,&result->bstrVal);
        }
        if(id>=1 && id<=5) return S_OK; // Lifecycle notifications from late-bound hosts.
        if(id<101 || id>=101+count) return DISP_E_MEMBERNOTFOUND;
        if(!launch(id-101))
            MessageBoxW(nullptr,L"无法打开轻公式，请检查软件目录是否完整，再运行功能区管理。",L"轻公式",MB_OK|MB_ICONWARNING);
        return S_OK;
    }
};
static Addin instance;

class Factory final : public IClassFactory {
public:
    HRESULT STDMETHODCALLTYPE QueryInterface(REFIID iid,void** out) override {
        if(!out) return E_POINTER;
        *out=nullptr;
        if(iid!=IID_IUnknown && iid!=IID_IClassFactory) return E_NOINTERFACE;
        *out=static_cast<IClassFactory*>(this);
        AddRef();
        return S_OK;
    }
    ULONG STDMETHODCALLTYPE AddRef() override {return InterlockedIncrement(&users);}
    ULONG STDMETHODCALLTYPE Release() override {return InterlockedDecrement(&users);}
    HRESULT STDMETHODCALLTYPE CreateInstance(IUnknown* outer,REFIID iid,void** out) override {
        if(outer) return CLASS_E_NOAGGREGATION;
        return instance.QueryInterface(iid,out);
    }
    HRESULT STDMETHODCALLTYPE LockServer(BOOL lock) override {
        if(lock) AddRef(); else Release();
        return S_OK;
    }
};
static Factory factory;
extern "C" HRESULT WINAPI DllGetClassObject(REFCLSID clsid,REFIID iid,void** out) {
    return clsid==plugin?factory.QueryInterface(iid,out):CLASS_E_CLASSNOTAVAILABLE;
}
extern "C" HRESULT WINAPI DllCanUnloadNow() {
    return InterlockedCompareExchange(&users,0,0)==0?S_OK:S_FALSE;
}
extern "C" BOOL WINAPI DllMain(HINSTANCE h,DWORD why,LPVOID) {
    if(why==DLL_PROCESS_ATTACH) module=h;
    return TRUE;
}
