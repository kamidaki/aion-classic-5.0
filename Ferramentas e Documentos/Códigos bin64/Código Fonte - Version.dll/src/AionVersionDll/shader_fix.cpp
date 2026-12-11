#include "battle-royale/hud/battleroyale_hud.h"
#include <algorithm>
#include <cstring>
#include <string>
#include <shlobj.h>
#include <shlwapi.h>
#pragma comment(lib, "Shlwapi.lib")
#include "detours.h"

typedef HRESULT(WINAPI* PFN_D3DXCompileShader)(LPCSTR, UINT, const void*, void*, LPCSTR, LPCSTR, DWORD, void**, void**, void**);
static PFN_D3DXCompileShader real_D3DXCompileShader = nullptr;

static HRESULT WINAPI zzD3DXCompileShader(LPCSTR pSrcData, UINT SrcDataLen, const void* pDefines, void* pInclude, LPCSTR pFunctionName, LPCSTR pProfile, DWORD Flags, void** ppShader, void** ppErrorMsgs, void** ppConstantTable) {
    static constexpr char target[] = "  fogInt *= ( 1.0f - exp( -t ) ) / t;";
    static constexpr char insertFix[] = " if (t != 0)";
    const char* begin = pSrcData;
    const char* end = pSrcData + SrcDataLen;
    auto it = std::search(begin, end, std::begin(target), std::end(target) - 1);
    if (it != end) {
        size_t pos = it - begin;
        std::string modified(pSrcData, SrcDataLen);
        modified.insert(pos + 1, insertFix);
        UINT modifiedLen = static_cast<UINT>(modified.size());
        return real_D3DXCompileShader(modified.c_str(), modifiedLen, pDefines, pInclude, pFunctionName, pProfile, Flags, ppShader, ppErrorMsgs, ppConstantTable);
    }
    return real_D3DXCompileShader(pSrcData, SrcDataLen, pDefines, pInclude, pFunctionName, pProfile, Flags, ppShader, ppErrorMsgs, ppConstantTable);
}

static std::string getGameRootDir() {
    char gameDir[MAX_PATH];
    GetModuleFileNameA(NULL, gameDir, MAX_PATH);
    PathRemoveFileSpecA(gameDir);
    PathRemoveFileSpecA(gameDir);
    return std::string(gameDir);
}

static void CreateFoldersRecursive(const std::string& path) {
    SHCreateDirectoryExA(NULL, path.c_str(), NULL);
}

static void DeleteFiles(const std::string& folder, const std::string& pattern) {
    WIN32_FIND_DATAA findData;
    HANDLE hFind = FindFirstFileA((folder + "\\" + pattern).c_str(), &findData);
    if (hFind == INVALID_HANDLE_VALUE) {
        return;
    }
    do {
        if (!(findData.dwFileAttributes & FILE_ATTRIBUTE_DIRECTORY)) {
            std::string filePath = folder + "\\" + findData.cFileName;
            DeleteFileA(filePath.c_str());
        }
    } while (FindNextFileA(hFind, &findData) != 0);
    FindClose(hFind);
}

static void SetupShaderCache() {
    std::string cacheDir = getGameRootDir() + "\\Shaders\\Cache";
    // the game client deletes all cached shader files on startup if it crashed or closed improperly.
    // we name the marker file so that it also gets deleted on such recompilation events.
    // this way there remains no stale marker file if the game client recompiled shaders without the fix installed
    std::string markerFile = cacheDir + "\\CGPShaders\\#shader_fix_marker.cgps";
    CreateFoldersRecursive(cacheDir + "\\CGPShaders");
    CreateFoldersRecursive(cacheDir + "\\CGVShaders");
    bool markerFileMissing = GetFileAttributesA(markerFile.c_str()) == INVALID_FILE_ATTRIBUTES;
    if (markerFileMissing) {
        // delete all cached shader files to force recompilation with the fix
        DeleteFiles(cacheDir + "\\CGPShaders", "*.cgps");
        DeleteFiles(cacheDir + "\\CGVShaders", "*.cgvp");
        HANDLE hFile = CreateFileA(markerFile.c_str(), GENERIC_WRITE, 0, nullptr, CREATE_NEW, FILE_ATTRIBUTE_NORMAL, nullptr);
        if (hFile != INVALID_HANDLE_VALUE) {
            CloseHandle(hFile);
        }
    }
}

#include <mutex>
#include <d3d9.h>
#pragma comment(lib, "d3d9.lib")

#pragma pack(push, 1)
struct AionSharedFrameHeader {
    uint32_t magic;       // 0x41494F4E ("AION")
    uint32_t width;
    uint32_t height;
    uint32_t stride;
    uint32_t format;      // 1 = 32-bit BGRA
    uint32_t frameSeq;
    uint64_t timestamp;
    uint32_t dataSize;
};
#pragma pack(pop)

static HANDLE s_hMapFile = NULL;
static void* s_pSharedView = NULL;
static IDirect3DSurface9* s_pOffscreenSurface = nullptr;
static UINT s_offscreenWidth = 0;
static UINT s_offscreenHeight = 0;
static D3DFORMAT s_offscreenFormat = D3DFMT_UNKNOWN;
static DWORD s_lastCaptureTick = 0;
static uint32_t s_frameSeq = 0;

typedef HRESULT (WINAPI* PFN_Present)(
    IDirect3DDevice9* pThis,
    const RECT* pSourceRect,
    const RECT* pDestRect,
    HWND hDestWindowOverride,
    const RGNDATA* pDirtyRegion
);
typedef HRESULT (WINAPI* PFN_Reset)(
    IDirect3DDevice9* pThis,
    D3DPRESENT_PARAMETERS* pPresentationParameters
);
typedef HRESULT (WINAPI* PFN_SetTransform)(
    IDirect3DDevice9* pThis,
    D3DTRANSFORMSTATETYPE State,
    const D3DMATRIX* pMatrix
);
static PFN_Present       real_Present      = nullptr;
static PFN_Reset         real_Reset        = nullptr;
static PFN_SetTransform  real_SetTransform = nullptr;
static IDirect3DDevice9* s_pD3D9Device     = nullptr;

// Live 3D camera matrices captured from CryEngine's 3D world SetTransform calls each frame
static D3DMATRIX         s_worldViewMat    = {};
static D3DMATRIX         s_worldProjMat    = {};
static volatile LONG     s_hasWorldView    = 0;
static volatile LONG     s_hasWorldProj    = 0;

static HRESULT WINAPI zzSetTransform(
    IDirect3DDevice9* pThis,
    D3DTRANSFORMSTATETYPE State,
    const D3DMATRIX* pMatrix
) {
    if (pMatrix && pThis == s_pD3D9Device) {
        if (State == D3DTS_PROJECTION) {
            // Capture genuine 3D perspective projection (reject ortho 2D UI projections where _44 == 1 or _34 == 0)
            if (fabsf(pMatrix->_34) > 0.5f && fabsf(pMatrix->_44) < 0.1f &&
                fabsf(pMatrix->_11) > 0.05f && fabsf(pMatrix->_22) > 0.05f) {
                s_worldProjMat = *pMatrix;
                InterlockedExchange(&s_hasWorldProj, 1);
            }
        } else if (State == D3DTS_VIEW) {
            // Capture genuine 3D world camera view (orthonormal rotation, _44 ~= 1, non-zero world translation)
            float tx = pMatrix->_41, ty = pMatrix->_42, tz = pMatrix->_43;
            float tLenSq = tx * tx + ty * ty + tz * tz;
            if (fabsf(pMatrix->_44 - 1.0f) < 0.02f && tLenSq > 1.0f) {
                s_worldViewMat = *pMatrix;
                InterlockedExchange(&s_hasWorldView, 1);
            }
        }
    }
    return real_SetTransform ? real_SetTransform(pThis, State, pMatrix) : D3DERR_INVALIDCALL;
}

extern "C" bool WINAPI IsWebPortClient();
extern "C" void AionLookTickLiveCountdown();

#if defined(_M_AMD64)
using UiBegin2DFn = void (__fastcall*)(void*);
static UiBegin2DFn   s_origUiBegin2D    = nullptr;
static volatile LONG s_brPreUiDrawn     = 0;
static volatile LONG s_uiBegin2DChecked = 0;
static bool          s_uiBegin2DHooked  = false;

static BYTE* FindUniqueInGameDll(HMODULE hMod, const BYTE* pat, const char* mask, size_t len) {
    if (!hMod || !pat || !mask || len == 0) return nullptr;
    BYTE* base = (BYTE*)hMod;
    auto dos = (PIMAGE_DOS_HEADER)base;
    if (dos->e_magic != IMAGE_DOS_SIGNATURE || dos->e_lfanew <= 0 || dos->e_lfanew > 0x10000000) return nullptr;
    auto nt = (PIMAGE_NT_HEADERS)(base + dos->e_lfanew);
    if (nt->Signature != IMAGE_NT_SIGNATURE || nt->FileHeader.Machine != IMAGE_FILE_MACHINE_AMD64) return nullptr;
    auto sec = IMAGE_FIRST_SECTION(nt);
    BYTE* hit = nullptr;
    for (WORD i = 0; i < nt->FileHeader.NumberOfSections; ++i) {
        if (!(sec[i].Characteristics & IMAGE_SCN_MEM_EXECUTE)) continue;
        BYTE* start = base + sec[i].VirtualAddress;
        size_t sz = sec[i].Misc.VirtualSize ? sec[i].Misc.VirtualSize : sec[i].SizeOfRawData;
        if (sz < len) continue;
        for (size_t off = 0; off + len <= sz; ++off) {
            bool ok = true;
            for (size_t j = 0; j < len; ++j) {
                if (mask[j] == 'x' && start[off + j] != pat[j]) { ok = false; break; }
            }
            if (ok) {
                if (hit) return nullptr; // Must be 100% unique
                hit = start + off;
            }
        }
    }
    return hit;
}

static void __fastcall HookUiBegin2D(void* self) {
    if (s_origUiBegin2D) {
        s_origUiBegin2D(self);
    }
    // Execute ONCE per frame strictly when rendering to the PRIMARY BackBuffer (never to
    // offscreen render targets such as Daeva Pass / 3D portrait RTs!), right AFTER 3D world
    // and strictly BEFORE UI dialogs, windows, popups, or tooltips!
    if (InterlockedCompareExchange(&s_brPreUiDrawn, 0, 0) == 0) {
        IDirect3DDevice9* dev = s_pD3D9Device;
        if (dev) {
            bool isBackBuffer = false;
            IDirect3DSurface9* pRt = nullptr;
            IDirect3DSurface9* pBb = nullptr;
            if (SUCCEEDED(dev->GetRenderTarget(0, &pRt)) && pRt) {
                if (SUCCEEDED(dev->GetBackBuffer(0, 0, D3DBACKBUFFER_TYPE_MONO, &pBb)) && pBb) {
                    isBackBuffer = (pRt == pBb);
                    pBb->Release();
                }
                pRt->Release();
            }
            if (isBackBuffer) {
                AionLookTickLiveCountdown();
                // 1. Render true depth-occluded 3D volumetric gas/storm wall in world space BEFORE 2D UI!
                bool hasMats = (InterlockedCompareExchange(&s_hasWorldView, 0, 0) != 0) &&
                               (InterlockedCompareExchange(&s_hasWorldProj, 0, 0) != 0);
                BrHud::RenderVolumetricStormWorld3D(dev, s_worldViewMat, s_worldProjMat, hasMats);
                // 2. Render BR Lobby Queue HUD strictly below all opened windows & tooltips
                if (BrHud::RenderLobbyHudPreUi(dev)) {
                    InterlockedExchange(&s_brPreUiDrawn, 1);
                }
            }
        }
    }
}

static void TryInstallUiBegin2DHook() {
    if (s_uiBegin2DHooked) return;
    HMODULE hGame = GetModuleHandleW(L"Game.dll");
    if (!hGame) return;
    if (InterlockedCompareExchange(&s_uiBegin2DChecked, 1, 0) != 0) return;

    // CUIGraphic::Begin2D (0xB5E1D0 — verified unique in Game.dll x64)
    static const BYTE kBegin2DPat[] = {
        0x48, 0x83, 0xEC, 0x28,
        0x48, 0x8B, 0x0D, 0,0,0,0,
        0x48, 0x85, 0xC9, 0x74, 0x1C,
        0x48, 0x8B, 0x01, 0xFF, 0x90, 0x40, 0x01, 0x00, 0x00,
        0x48, 0x8B, 0xC8, 0xB2, 0x01,
        0x48, 0x8B, 0x00, 0x48, 0x83, 0xC4, 0x28,
        0x48, 0xFF, 0xA0, 0xD8, 0x01, 0x00, 0x00
    };
    static const char kBegin2DMask[] = "xxxxxxx????xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx";
    static_assert(sizeof(kBegin2DMask) - 1 == sizeof(kBegin2DPat), "kBegin2DPat mask");

    BYTE* fn = FindUniqueInGameDll(hGame, kBegin2DPat, kBegin2DMask, sizeof(kBegin2DPat));
    if (fn) {
        s_origUiBegin2D = (UiBegin2DFn)fn;
        if (DetourTransactionBegin() == NO_ERROR) {
            DetourUpdateThread(GetCurrentThread());
            if (DetourAttach(&(PVOID&)s_origUiBegin2D, HookUiBegin2D) == NO_ERROR &&
                DetourTransactionCommit() == NO_ERROR) {
                s_uiBegin2DHooked = true;
                OutputDebugStringA("[BR-HUD] Hooked CUIGraphic::Begin2D (0xB5E1D0) — Queue HUD renders strictly below all windows & tooltips.\n");
            } else {
                DetourTransactionAbort();
            }
        }
    }
}
#else
static bool s_uiBegin2DHooked = false;
static volatile LONG s_brPreUiDrawn = 0;
static void TryInstallUiBegin2DHook() {}
#endif

static HRESULT WINAPI zzReset(
    IDirect3DDevice9* pThis,
    D3DPRESENT_PARAMETERS* pPresentationParameters
) {
    BrHud::OnDeviceReset();
    if (s_pOffscreenSurface) {
        s_pOffscreenSurface->Release();
        s_pOffscreenSurface = nullptr;
    }
    return real_Reset ? real_Reset(pThis, pPresentationParameters) : D3DERR_INVALIDCALL;
}

static HRESULT WINAPI zzPresent(
    IDirect3DDevice9* pThis,
    const RECT* pSourceRect,
    const RECT* pDestRect,
    HWND hDestWindowOverride,
    const RGNDATA* pDirtyRegion
) {
    if (pThis) {
        s_pD3D9Device = pThis;
        if (!s_uiBegin2DHooked) {
            TryInstallUiBegin2DHook();
        }
        bool drawnPreUi = (InterlockedExchange(&s_brPreUiDrawn, 0) != 0);
        // Active-match Safe Zone native M/N/Radar/HUD overlay (+ lobby fallback whenever Begin2D missed BackBuffer!)
        BrHud::RenderBattleRoyaleOverlay(pThis, !drawnPreUi);
        InterlockedExchange(&s_hasWorldView, 0);
        InterlockedExchange(&s_hasWorldProj, 0);
    }

    // Only capture D3D9 backbuffer to shared memory when explicitly launched in -webPort mode.
    // Desktop clients MUST NOT run continuous GetRenderTargetData GPU-to-CPU full-frame readbacks!
    if (pThis && IsWebPortClient()) {
        DWORD now = GetTickCount();
        if (now - s_lastCaptureTick >= 8) { // 8ms = ~120 FPS target for web port
            s_lastCaptureTick = now;
            __try {
                IDirect3DSurface9* pBackBuffer = nullptr;
                if (SUCCEEDED(pThis->GetBackBuffer(0, 0, D3DBACKBUFFER_TYPE_MONO, &pBackBuffer)) && pBackBuffer) {
                    D3DSURFACE_DESC desc;
                    if (SUCCEEDED(pBackBuffer->GetDesc(&desc)) &&
                        desc.Width > 0 && desc.Height > 0 &&
                        (desc.Format == D3DFMT_A8R8G8B8 || desc.Format == D3DFMT_X8R8G8B8)) {
                        if (!s_pOffscreenSurface || s_offscreenWidth != desc.Width || s_offscreenHeight != desc.Height || s_offscreenFormat != desc.Format) {
                            if (s_pOffscreenSurface) {
                                s_pOffscreenSurface->Release();
                                s_pOffscreenSurface = nullptr;
                            }
                            if (SUCCEEDED(pThis->CreateOffscreenPlainSurface(desc.Width, desc.Height, desc.Format, D3DPOOL_SYSTEMMEM, &s_pOffscreenSurface, NULL))) {
                                s_offscreenWidth = desc.Width;
                                s_offscreenHeight = desc.Height;
                                s_offscreenFormat = desc.Format;

                                uint32_t bufSize = sizeof(AionSharedFrameHeader) + (desc.Width * desc.Height * 4);
                                if (s_pSharedView) {
                                    UnmapViewOfFile(s_pSharedView);
                                    s_pSharedView = NULL;
                                }
                                if (s_hMapFile) {
                                    CloseHandle(s_hMapFile);
                                    s_hMapFile = NULL;
                                }
                                char frameMapName[128] = { 0 };
                                sprintf_s(frameMapName, "Local\\AionFrameBuffer_%lu", GetCurrentProcessId());
                                s_hMapFile = CreateFileMappingA(INVALID_HANDLE_VALUE, NULL, PAGE_READWRITE, 0, bufSize, frameMapName);
                                if (s_hMapFile) {
                                    s_pSharedView = MapViewOfFile(s_hMapFile, FILE_MAP_ALL_ACCESS, 0, 0, bufSize);
                                }
                            }
                        }

                        if (s_pOffscreenSurface && s_pSharedView) {
                            if (SUCCEEDED(pThis->GetRenderTargetData(pBackBuffer, s_pOffscreenSurface))) {
                                D3DLOCKED_RECT lr;
                                if (SUCCEEDED(s_pOffscreenSurface->LockRect(&lr, NULL, D3DLOCK_READONLY))) {
                                    uint32_t rowBytes = desc.Width * 4;
                                    if (lr.pBits && lr.Pitch >= (INT)rowBytes) {
                                        AionSharedFrameHeader* pHdr = (AionSharedFrameHeader*)s_pSharedView;
                                        uint8_t* pDest = (uint8_t*)s_pSharedView + sizeof(AionSharedFrameHeader);
                                        for (UINT y = 0; y < desc.Height; y++) {
                                            memcpy(pDest + (y * rowBytes), (const uint8_t*)lr.pBits + (y * lr.Pitch), rowBytes);
                                        }
                                        pHdr->magic = 0x41494F4E; // "AION"
                                        pHdr->width = desc.Width;
                                        pHdr->height = desc.Height;
                                        pHdr->stride = rowBytes;
                                        pHdr->format = 1;
                                        pHdr->frameSeq = ++s_frameSeq;
                                        pHdr->timestamp = (uint64_t)now;
                                        pHdr->dataSize = desc.Width * desc.Height * 4;
                                    }
                                    s_pOffscreenSurface->UnlockRect();
                                }
                            }
                        }
                    }
                    pBackBuffer->Release();
                }
            } __except (EXCEPTION_EXECUTE_HANDLER) {
            }
        }
    }

    return real_Present(pThis, pSourceRect, pDestRect, hDestWindowOverride, pDirtyRegion);
}

typedef HRESULT (WINAPI* PFN_CreateDevice)(
    IDirect3D9* pThis,
    UINT Adapter,
    D3DDEVTYPE DeviceType,
    HWND hFocusWindow,
    DWORD BehaviorFlags,
    D3DPRESENT_PARAMETERS* pPresentationParameters,
    IDirect3DDevice9** ppReturnedDeviceInterface
);
static PFN_CreateDevice real_CreateDevice = nullptr;

static HRESULT WINAPI zzCreateDevice(
    IDirect3D9* pThis,
    UINT Adapter,
    D3DDEVTYPE DeviceType,
    HWND hFocusWindow,
    DWORD BehaviorFlags,
    D3DPRESENT_PARAMETERS* pPresentationParameters,
    IDirect3DDevice9** ppReturnedDeviceInterface
) {
    if (IsWebPortClient() && pPresentationParameters) {
        pPresentationParameters->Windowed = TRUE;
        pPresentationParameters->FullScreen_RefreshRateInHz = 0;
    }
    HRESULT hr = real_CreateDevice(pThis, Adapter, DeviceType, hFocusWindow, BehaviorFlags, pPresentationParameters, ppReturnedDeviceInterface);
    if (SUCCEEDED(hr) && ppReturnedDeviceInterface && *ppReturnedDeviceInterface) {
        IDirect3DDevice9* pDev = *ppReturnedDeviceInterface;
        s_pD3D9Device = pDev;
        static bool s_presentHooked = false;
        if (!s_presentHooked) {
            void** devVtbl = *(void***)pDev;
            real_Reset        = (PFN_Reset)devVtbl[16];
            real_Present      = (PFN_Present)devVtbl[17];
            real_SetTransform = (PFN_SetTransform)devVtbl[44];
            DetourTransactionBegin();
            DetourUpdateThread(GetCurrentThread());
            if (real_Reset)        DetourAttach(&(PVOID&)real_Reset,        zzReset);
            if (real_Present)      DetourAttach(&(PVOID&)real_Present,      zzPresent);
            if (real_SetTransform) DetourAttach(&(PVOID&)real_SetTransform, zzSetTransform);
            DetourTransactionCommit();
            s_presentHooked = true;
            // Safe to start background BR LostSocket telemetry thread outside DllMain loader lock
            BrHud::InstallBattleRoyaleHud();
            TryInstallUiBegin2DHook();
        }
    }
    return hr;
}

typedef void* (WINAPI* PFN_Direct3DCreate9)(UINT);
static PFN_Direct3DCreate9 real_Direct3DCreate9 = nullptr;
static PFN_Direct3DCreate9 dxvk_Direct3DCreate9 = nullptr;

typedef HRESULT (WINAPI* PFN_Direct3DCreate9Ex)(UINT, void**);
static PFN_Direct3DCreate9Ex real_Direct3DCreate9Ex = nullptr;

static void HookD3D9CreateDevice(void* pD3D) {
    if (!pD3D) return;
    static bool s_createDeviceHooked = false;
    if (!s_createDeviceHooked) {
        void** vtbl = *(void***)pD3D;
        if (vtbl && vtbl[16]) {
            real_CreateDevice = (PFN_CreateDevice)vtbl[16];
            DetourTransactionBegin();
            DetourUpdateThread(GetCurrentThread());
            DetourAttach(&(PVOID&)real_CreateDevice, zzCreateDevice);
            DetourTransactionCommit();
            s_createDeviceHooked = true;
        }
    }
}

static HRESULT WINAPI zzDirect3DCreate9Ex(UINT SDKVersion, void** ppD3D) {
    if (!real_Direct3DCreate9Ex) return E_FAIL;
    HRESULT hr = real_Direct3DCreate9Ex(SDKVersion, ppD3D);
    if (SUCCEEDED(hr) && ppD3D && *ppD3D) {
        HookD3D9CreateDevice(*ppD3D);
    }
    return hr;
}

static void* WINAPI zzDirect3DCreate9(UINT SDKVersion) {
    static std::once_flag s_d3dInit;
    std::call_once(s_d3dInit, []() {
        wchar_t exeDir[MAX_PATH];
        GetModuleFileNameW(nullptr, exeDir, MAX_PATH);
        PathRemoveFileSpecW(exeDir);
        PathAppendW(exeDir, L"dxvk_d3d9.dll");

        HMODULE hDxvk = LoadLibraryW(exeDir);
        if (!hDxvk) {
            hDxvk = LoadLibraryW(L"dxvk_d3d9.dll");
        }
        if (hDxvk) {
            dxvk_Direct3DCreate9 = (PFN_Direct3DCreate9)GetProcAddress(hDxvk, "Direct3DCreate9");
        }
    });

    if (dxvk_Direct3DCreate9) {
        void* pD3D = dxvk_Direct3DCreate9(SDKVersion);
        if (pD3D) {
            HookD3D9CreateDevice(pD3D);
            return pD3D;
        }
    }
    if (real_Direct3DCreate9Ex) {
        void* pEx = nullptr;
        HRESULT hr = real_Direct3DCreate9Ex(SDKVersion, &pEx);
        if (SUCCEEDED(hr) && pEx) {
            HookD3D9CreateDevice(pEx);
            return pEx;
        }
    }
    if (real_Direct3DCreate9) {
        void* pD3D = real_Direct3DCreate9(SDKVersion);
        if (pD3D) {
            HookD3D9CreateDevice(pD3D);
        }
        return pD3D;
    }
    return nullptr;
}

/// Fixes black flickering when using the High Quality graphics engine with Nvidia drivers from 2016 or later, as well as rendering issues with AMD's Vulkan driver for Windows.
/// Bridges Direct3DCreate9 to DXVK (or Direct3DCreate9Ex) on Windows 10/11 WDDM systems to eliminate 'Could not find any compatible Direct3D acceleration devices' CryEngine crash.
void InstallShaderFix() {
    HMODULE hD3d9 = LoadLibraryW(L"d3d9.dll");
    if (hD3d9) {
        real_Direct3DCreate9 = (PFN_Direct3DCreate9)GetProcAddress(hD3d9, "Direct3DCreate9");
        real_Direct3DCreate9Ex = (PFN_Direct3DCreate9Ex)GetProcAddress(hD3d9, "Direct3DCreate9Ex");
        if (real_Direct3DCreate9) {
            DetourAttach(&(PVOID&)real_Direct3DCreate9, zzDirect3DCreate9);
        }
        if (real_Direct3DCreate9Ex) {
            DetourAttach(&(PVOID&)real_Direct3DCreate9Ex, zzDirect3DCreate9Ex);
        }
    }

    HMODULE hD3dx9 = LoadLibrary(L"d3dx9_38.dll");
    if (hD3dx9) {
        SetupShaderCache();
        real_D3DXCompileShader = (PFN_D3DXCompileShader)GetProcAddress(hD3dx9, "D3DXCompileShader");
        DetourAttach(&(PVOID&)real_D3DXCompileShader, zzD3DXCompileShader);
    }
}