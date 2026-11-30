#pragma once

// =========================================================================
//  Aion Classic 5.0 (x64) — Battle Royale OpenDialog Gate & AION Today Block
// =========================================================================
//  STRICT MULTI-SERVER ISOLATION:
//  Hooks OpenDialog (0x716170) and DlgDevaSchedule::NavigateUrl (0x31FA40).
//  - On Battle Royale (BrIsServerActive() == true):
//      * Blocks AION Today (0x17F) + all 22 removed dialogs + locked chat input.
//      * Prevents DlgDevaSchedule::NavigateUrl from loading any external URL.
//      * Applies runtime widget cleanup to System Menu, Start Bar, Radar & Map.
//  - On GameForge & Remake (BrIsServerActive() == false):
//      * 100% pass-through — native AION Today and all menus/HUD work untouched!
// =========================================================================

#if defined(_M_AMD64)
#ifndef AION_TODAY_FIX_TEST

using AionTodayOpenDialogFn = INT_PTR(__fastcall*)(void*, int);
using AionTodayNavFn        = void(__fastcall*)(void*);

static AionTodayOpenDialogFn s_aionTodayOpenDialog = nullptr;
static AionTodayNavFn        s_aionTodayNav        = nullptr;
static SRWLOCK               s_aionTodayLock       = SRWLOCK_INIT;
static bool                  s_aionTodayInstalled  = false;

static constexpr int kDlgDevaScheduleId = 0x17F;

// Forward declarations implemented in br_ui_cleanup.h
static bool BrUiCleanupBeforeOpenDialog(void* uiMgr, int dialogId);
static void BrUiCleanupAfterOpenDialog(void* uiMgr, int dialogId);

static INT_PTR __fastcall AionTodayOpenDialogHook(void* uiMgr, int dialogId) {
    if (BrUiCleanupBeforeOpenDialog(uiMgr, dialogId)) {
        return 0;
    }
    INT_PTR ret = s_aionTodayOpenDialog(uiMgr, dialogId);
    BrUiCleanupAfterOpenDialog(uiMgr, dialogId);
    return ret;
}

static void __fastcall AionTodayNavHook(void* /*dlg*/) {
    // Aion Today external web navigation is disabled across ALL GameServers (GameForge, Remake & Battle Royale).
    return;
}

static void InstallAionTodayFix(HMODULE module) {
    if (!module) return;
    if (!TryAcquireSRWLockExclusive(&s_aionTodayLock)) return;
    __try {
        if (s_aionTodayInstalled) __leave;
        BYTE* base = (BYTE*)module;
        auto dos = (PIMAGE_DOS_HEADER)base;
        if (dos->e_magic != IMAGE_DOS_SIGNATURE || dos->e_lfanew <= 0 || dos->e_lfanew > 0x10000000) __leave;
        auto nt = (PIMAGE_NT_HEADERS)(base + dos->e_lfanew);
        if (nt->Signature != IMAGE_NT_SIGNATURE || nt->FileHeader.Machine != IMAGE_FILE_MACHINE_AMD64) __leave;

        // 1. OpenDialog(uiMgr, dialogId) (0x716170):
        static const BYTE openSig[] = {
            0x48, 0x89, 0x5C, 0x24, 0x10,
            0x48, 0x89, 0x6C, 0x24, 0x18,
            0x48, 0x89, 0x7C, 0x24, 0x20,
            0x41, 0x56, 0x48, 0x83, 0xEC, 0x20,
            0x48, 0x63, 0xDA, 0x48, 0x8B, 0xE9,
            0x81, 0xFB, 0x41, 0x02, 0x00, 0x00,
            0x0F, 0x87, 0x21, 0x07, 0x00, 0x00
        };
        static const char openMask[] = "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx";
        static_assert(sizeof(openMask) - 1 == sizeof(openSig), "openSig mask mismatch");

        // 2. DlgDevaSchedule::NavigateUrl (0x31FA40):
        static const BYTE navSig[] = {
            0x40, 0x55, 0x48, 0x8B, 0xEC, 0x48, 0x83, 0xEC, 0x50,
            0x66, 0x0F, 0x6F, 0x05, 0, 0, 0, 0,
            0x48, 0x89, 0x5C, 0x24, 0x70,
            0x48, 0x89, 0x74, 0x24, 0x78,
            0x48, 0x8B, 0xF1,
            0x48, 0x89, 0x7C, 0x24, 0x48,
            0x48, 0x8D, 0x0D, 0, 0, 0, 0,
            0x4C, 0x89, 0x74, 0x24, 0x40,
            0x45, 0x33, 0xF6,
            0xF3, 0x0F, 0x7F, 0x45, 0xE0, 0x66,
            0x44, 0x89, 0x75, 0xD0,
            0x41, 0x8D, 0x56, 0x21,
            0xE8, 0, 0, 0, 0,
            0x3C, 0x01, 0x0F, 0x85, 0x82, 0x00, 0x00, 0x00,
            0xC7, 0x45, 0x10, 0x68, 0x00, 0x00, 0x00,
            0xE8, 0, 0, 0, 0,
            0x48, 0x8D, 0x55, 0x10, 0x48, 0x8D, 0x48, 0x10,
            0xE8, 0, 0, 0, 0,
            0x48, 0x8B, 0x18,
            0x48, 0x81, 0xC3, 0xD8, 0x01, 0x00, 0x00
        };
        static const char navMask[] =
            "xxxxxxxxxxxxx????"
            "xxxxxxxxxxxxx"
            "xxxxxxxx????"
            "xxxxxxxxxxxxxx"
            "xxxxxxxxx????"
            "xxxxxxxxxxxxxxx"
            "x????xxxxxxxx"
            "x????"
            "xxxxxxxxxx";
        static_assert(sizeof(navMask) - 1 == sizeof(navSig), "navSig mask mismatch");

        BYTE* openAt = QunaFindUnique(base, nt, openSig, openMask, sizeof(openSig));
        BYTE* navAt  = QunaFindUnique(base, nt, navSig,  navMask,  sizeof(navSig));

        s_aionTodayInstalled = true;

        if (openAt || navAt) {
            LONG err = DetourTransactionBegin();
            if (err == NO_ERROR) {
                err = DetourUpdateThread(GetCurrentThread());
                if (err == NO_ERROR && openAt) {
                    s_aionTodayOpenDialog = (AionTodayOpenDialogFn)openAt;
                    err = DetourAttach(&(PVOID&)s_aionTodayOpenDialog, AionTodayOpenDialogHook);
                }
                if (err == NO_ERROR && navAt) {
                    s_aionTodayNav = (AionTodayNavFn)navAt;
                    err = DetourAttach(&(PVOID&)s_aionTodayNav, AionTodayNavHook);
                }
                if (err == NO_ERROR) err = DetourTransactionCommit();
                else DetourTransactionAbort();
            } else {
                s_aionTodayInstalled = false;
            }
        }
        OutputDebugStringA("[AionToday] BR-gated OpenDialog + NavigateUrl hooks installed.\n");
    }
    __finally {
        ReleaseSRWLockExclusive(&s_aionTodayLock);
    }
}

#endif // AION_TODAY_FIX_TEST
#else
static void InstallAionTodayFix(HMODULE) {}
#endif
