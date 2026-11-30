#pragma once
// Battle Royale client-side restrictions & capabilities:
// 1. Disables player Follow (/follow, context menu "follow", skillbar follow)
//    when connected to Battle Royale (controlled by server BR capability flags).
// 2. Enables free flight everywhere (g_freefly = 1) when connected to Battle Royale.
// Strictly dormant on GameForge / Remake servers until activated by Battle Royale server.
// Zero C++ exceptions (_HAS_EXCEPTIONS=0).

#if defined(_M_AMD64)

static volatile LONG s_brFreeFlyEnabled        = 0;
static volatile LONG s_brDisableFollow         = 0;
static volatile LONG s_brDisableChatInput      = 0;
static volatile LONG s_brDisableRemovedSystems = 0;

static void** s_brSystemPtrAddr = nullptr;

using BrStartFollowFn    = void (__fastcall*)(void*, uint32_t);
using BrExecAutoActionFn = uint8_t (__fastcall*)(void*, int, uint32_t, uint16_t);

static BrStartFollowFn    s_origStartFollow    = nullptr;
static BrExecAutoActionFn s_origExecAutoAction = nullptr;
static SRWLOCK            s_brRestrictLock     = SRWLOCK_INIT;
static bool               s_brRestrictChecked  = false;

static void BrSetCVarInt(const char* name, int val) {
    if (!s_brSystemPtrAddr || !name) return;
    __try {
        void* pSystem = *s_brSystemPtrAddr;
        if (!pSystem) return;
        void** sysVt = *(void***)pSystem;
        if (!sysVt) return;
        using GetConsoleFn = void* (__fastcall*)(void*);
        void* pConsole = ((GetConsoleFn)sysVt[0x158 / 8])(pSystem);
        if (!pConsole) return;
        void** conVt = *(void***)pConsole;
        if (!conVt) return;
        using GetCVarFn = void* (__fastcall*)(void*, const char*, uint8_t);
        void* pCVar = ((GetCVarFn)conVt[0xC8 / 8])(pConsole, name, 1);
        if (!pCVar) return;
        void** varVt = *(void***)pCVar;
        if (!varVt) return;
        using SetIntFn = void (__fastcall*)(void*, int);
        ((SetIntFn)varVt[0x20 / 8])(pCVar, val);
    } __except (EXCEPTION_EXECUTE_HANDLER) {
    }
}

// Called from aionlook_shop_fix.h when BR server sends capabilities/catalog flags.
// bit 0 (0x01): enable g_freefly = 1
// bit 1 (0x02): disable player follow
// bit 2 (0x04): disable chat typing completely (DlgChatInput)
// bit 3 (0x08): enable full 22-feature HUD/UI & packet suppression
static void BrApplyServerCapabilities(uint8_t flags) {
    LONG freeFly     = (flags & 0x01) ? 1 : 0;
    LONG noFollow    = (flags & 0x02) ? 1 : 0;
    LONG noChat      = (flags & 0x04) ? 1 : 0;
    LONG noRemoved   = (flags & 0x08) ? 1 : 0;
    LONG prevFreeFly = InterlockedExchange(&s_brFreeFlyEnabled, freeFly);
    InterlockedExchange(&s_brDisableFollow,         noFollow);
    InterlockedExchange(&s_brDisableChatInput,      noChat);
    InterlockedExchange(&s_brDisableRemovedSystems, noRemoved);
    if (freeFly) {
        BrSetCVarInt("g_freefly", 1);
    } else if (prevFreeFly) {
        BrSetCVarInt("g_freefly", 0);
    }
}

static void __fastcall HookBrStartFollow(void* pPlayer, uint32_t targetEntityId) {
    // Allow targetEntityId == 0 (stop follow), block initiating follow on any entity in BR
    if (InterlockedCompareExchange(&s_brDisableFollow, 0, 0) != 0 && targetEntityId != 0) {
        return;
    }
    if (s_origStartFollow) {
        s_origStartFollow(pPlayer, targetEntityId);
    }
}

static uint8_t __fastcall HookBrExecAutoAction(void* pSelf, int actionId, uint32_t targetId, uint16_t flags) {
    // actionId == 2 is "follow" (/follow, hotkey, action bar)
    if (InterlockedCompareExchange(&s_brDisableFollow, 0, 0) != 0 && actionId == 2) {
        return 0;
    }
    return s_origExecAutoAction ? s_origExecAutoAction(pSelf, actionId, targetId, flags) : 0;
}

static void InstallBrRestrictionsFix(HMODULE hGame) {
    if (!hGame) return;
    if (!TryAcquireSRWLockExclusive(&s_brRestrictLock)) return;
    __try {
        if (s_brRestrictChecked) __leave;
        BYTE* base = (BYTE*)hGame;
        auto dos = (PIMAGE_DOS_HEADER)base;
        if (dos->e_magic != IMAGE_DOS_SIGNATURE || dos->e_lfanew <= 0 || dos->e_lfanew > 0x10000000) __leave;
        auto nt = (PIMAGE_NT_HEADERS)(base + dos->e_lfanew);
        if (nt->Signature != IMAGE_NT_SIGNATURE || nt->FileHeader.Machine != IMAGE_FILE_MACHINE_AMD64) __leave;

        // 1. Locate g_pSystem pointer via: mov rcx,[rip+disp32]; mov byte ptr [rip+disp32],1; test rcx,rcx; je +0E; mov rax,[rcx]; call [rax+158h]
        static const BYTE kSysPat[] = {
            0x48, 0x8B, 0x0D, 0x00, 0x00, 0x00, 0x00,
            0xC6, 0x05, 0x00, 0x00, 0x00, 0x00, 0x01,
            0x48, 0x85, 0xC9, 0x74, 0x0E,
            0x48, 0x8B, 0x01, 0xFF, 0x90, 0x58, 0x01, 0x00, 0x00
        };
        static const char kSysMask[] = "xxx????xx????xxxxxxxxxxxxxxx";
        static_assert(sizeof(kSysMask) - 1 == sizeof(kSysPat), "kSysPat mask length");
        BYTE* sysHit = QunaFindUnique(base, nt, kSysPat, kSysMask, sizeof(kSysPat));
        if (sysHit) {
            int32_t disp = *(int32_t*)(sysHit + 3);
            s_brSystemPtrAddr = (void**)(sysHit + 7 + disp);
        }

        // 2. StartFollowEntity (0x16E0A0)
        static const BYTE kFollowPat[] = {
            0x48, 0x89, 0x5C, 0x24, 0x08,
            0x48, 0x89, 0x6C, 0x24, 0x18,
            0x48, 0x89, 0x74, 0x24, 0x20,
            0x57, 0x48, 0x83, 0xEC, 0x60,
            0x8B, 0xEA, 0x48, 0x8B, 0xF9, 0x85, 0xD2, 0x0F, 0x85
        };
        static const char kFollowMask[] = "xxxxxxxxxxxxxxxxxxxxxxxxxxxxx";
        static_assert(sizeof(kFollowMask) - 1 == sizeof(kFollowPat), "kFollowPat mask length");
        BYTE* followFn = QunaFindUnique(base, nt, kFollowPat, kFollowMask, sizeof(kFollowPat));

        // 3. ExecuteAutoAction (0x8FDCD0)
        static const BYTE kAutoPat[] = {
            0x48, 0x89, 0x5C, 0x24, 0x08,
            0x48, 0x89, 0x6C, 0x24, 0x10,
            0x48, 0x89, 0x74, 0x24, 0x18,
            0x48, 0x89, 0x7C, 0x24, 0x20,
            0x41, 0x56, 0x48, 0x83, 0xEC, 0x20,
            0xF6, 0x81, 0x38, 0x18, 0x00, 0x00, 0x01
        };
        static const char kAutoMask[] = "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx";
        static_assert(sizeof(kAutoMask) - 1 == sizeof(kAutoPat), "kAutoPat mask length");
        BYTE* autoFn = QunaFindUnique(base, nt, kAutoPat, kAutoMask, sizeof(kAutoPat));

        s_brRestrictChecked = true;
        if (followFn || autoFn) {
            LONG err = DetourTransactionBegin();
            if (err == NO_ERROR) {
                err = DetourUpdateThread(GetCurrentThread());
                if (err == NO_ERROR && followFn) {
                    s_origStartFollow = (BrStartFollowFn)followFn;
                    err = DetourAttach(&(PVOID&)s_origStartFollow, HookBrStartFollow);
                }
                if (err == NO_ERROR && autoFn) {
                    s_origExecAutoAction = (BrExecAutoActionFn)autoFn;
                    err = DetourAttach(&(PVOID&)s_origExecAutoAction, HookBrExecAutoAction);
                }
                if (err == NO_ERROR) err = DetourTransactionCommit();
                else DetourTransactionAbort();
            } else {
                s_brRestrictChecked = false;
            }
        }
        OutputDebugStringA("[BR-Restrict] FreeFly + Follow hooks installed.\n");
    } __finally {
        ReleaseSRWLockExclusive(&s_brRestrictLock);
    }
}
#else
static void BrApplyServerCapabilities(uint8_t) {}
static void InstallBrRestrictionsFix(HMODULE) {}
#endif
