#pragma once
// =========================================================================
//  Aion Classic 5.0 (x64) — Unified Static-Data Daeva Pass Sync & Standard-Only UI
// =========================================================================
//  Active across ALL 3 GameServers (GameForge, Remake, Battle Royale):
//  1. Intercepts SM_DAEVAPASS_SYNC (dec 0x1E5, wire 0x27D) populated exclusively
//     from /data/static_data/battle_pass/ (12 monthly America/Sao_Paulo seasons)
//     and patches live CDataTable entries in Game.dll memory:
//     - BattlePassSeasonTable        (stride 0x78): Pass_Type=0 (Standard),
//       Start_Limit_Lv=0 (Level 1+), costs=0, active monthly Unix timestamps.
//     - BattlePassRewardTable        (stride 0x54): Strictly STANDARD track
//       rewards for BOTH Elyos & Asmodian races (Premium/Unlock slots zeroed).
//     - ScheduledMissionEventTable   (stride 0x210): active=1, event_period,
//       minlevel=1, maxlevel=80, completepoint.
//     - ScheduledMissionActionTable  (stride 0x430): maxprogress + localized
//       ENG/BRA mission title, desc & indicator_desc via StringTable hook!
//  2. Hooks DlgBattlePass::Refresh (0x48B5A0) and recursively walks the full
//     UIWidget hierarchy (UIWidget::GetChildren @ vtable +0x2F8) to ALWAYS hide
//     and disable ALL Premium/Deluxe/monetization widgets at any nesting depth:
//     btn_open_advanced, STR_DEVAPASS_DIALOG_UNLOCK_ACTIVATION, reward_list_p,
//     buy_level_popup_btn, buy_personalpass_popup_btn, bp_charge, end_buypass_*,
//     bp_tab_2..6, path_tab_new_2..6, badge_event_2..6, badge_hot_2..6, and
//     monetization popups (popup_buyexp, popup_advanced, popup_buypersonalpass).
//
//  Zero C++ exceptions (_HAS_EXCEPTIONS=0).
// =========================================================================

#if defined(_M_AMD64)

static constexpr WORD kDaevaPassSyncWire = 0x027D; // (0x1E5 + 0xC4) ^ 0xD4

static BYTE*   s_dpActionTablePtr   = nullptr; // stride 0x430
static BYTE*   s_dpEventTablePtr    = nullptr; // stride 0x210
static BYTE*   s_dpSeasonTablePtr   = nullptr; // stride 0x78
static BYTE*   s_dpRewardTablePtr   = nullptr; // stride 0x54
static BYTE*** s_dpDataPoolBaseAddr = nullptr; // g_DataPoolBase (0x1674FA0)

using DpRefreshFn    = void (__fastcall*)(BYTE*);
using DpGetActionStr = const wchar_t* (__fastcall*)(void*, uint32_t);
static DpRefreshFn    s_origDpRefresh      = nullptr;
static DpGetActionStr s_origDpGetTitle     = nullptr;
static DpGetActionStr s_origDpGetDesc      = nullptr;
static DpGetActionStr s_origDpGetIndDesc   = nullptr;
static SRWLOCK        s_dpInitLock         = SRWLOCK_INIT;
static bool           s_dpInstalled        = false;

// Direct ScheduledMissionAction text override table (keyed by missionActionId).
// Game.dll's ScheduledMissionAction::GetTitle (0xA00630), GetDesc (0xA00770), and
// GetIndicatorDesc (0xA008B0) resolve direct g_DataPoolBase handles and NEVER call
// StringTable::GetStringById, so hooking these 3 getters directly ensures every
// synced Daeva Pass mission displays its exact server title and description.
static constexpr uint32_t kDpMaxActionTextOvrs = 256;
struct DpActionTextOvr {
    uint32_t actionId;
    wchar_t  title[160];
    wchar_t  desc[160];
};
static DpActionTextOvr s_dpActionTextOvrs[kDpMaxActionTextOvrs] = {};
static volatile LONG   s_dpActionTextOvrCnt = 0;

static void DpClearActionTextOverridesLocked() {
    InterlockedExchange(&s_dpActionTextOvrCnt, 0);
    for (uint32_t i = 0; i < kDpMaxActionTextOvrs; ++i) {
        s_dpActionTextOvrs[i].actionId = 0;
        s_dpActionTextOvrs[i].title[0] = L'\0';
        s_dpActionTextOvrs[i].desc[0]  = L'\0';
    }
}

static void DpPutActionTextOverrideLocked(uint32_t actionId, const wchar_t* titleW, const wchar_t* descW) {
    if (actionId == 0) return;
    int freeSlot = -1;
    for (uint32_t i = 0; i < kDpMaxActionTextOvrs; ++i) {
        if (s_dpActionTextOvrs[i].actionId == actionId) {
            if (titleW && titleW[0]) wcsncpy_s(s_dpActionTextOvrs[i].title, 160, titleW, _TRUNCATE);
            if (descW  && descW[0])  wcsncpy_s(s_dpActionTextOvrs[i].desc,  160, descW,  _TRUNCATE);
            return;
        }
        if (freeSlot < 0 && s_dpActionTextOvrs[i].actionId == 0) {
            freeSlot = (int)i;
        }
    }
    if (freeSlot >= 0) {
        s_dpActionTextOvrs[freeSlot].title[0] = L'\0';
        s_dpActionTextOvrs[freeSlot].desc[0]  = L'\0';
        if (titleW && titleW[0]) wcsncpy_s(s_dpActionTextOvrs[freeSlot].title, 160, titleW, _TRUNCATE);
        if (descW  && descW[0])  wcsncpy_s(s_dpActionTextOvrs[freeSlot].desc,  160, descW,  _TRUNCATE);
        s_dpActionTextOvrs[freeSlot].actionId = actionId;
        InterlockedIncrement(&s_dpActionTextOvrCnt);
    }
}

static const wchar_t* DpLookupActionText(uint32_t actionId, bool wantDesc) {
    if (actionId == 0 || InterlockedCompareExchange(&s_dpActionTextOvrCnt, 0, 0) <= 0) return nullptr;
    const wchar_t* result = nullptr;
    AcquireSRWLockShared(&s_brSyncDataLock);
    __try {
        for (uint32_t i = 0; i < kDpMaxActionTextOvrs; ++i) {
            if (s_dpActionTextOvrs[i].actionId == actionId) {
                const wchar_t* s = wantDesc ? s_dpActionTextOvrs[i].desc : s_dpActionTextOvrs[i].title;
                if (s && s[0]) result = s;
                break;
            }
        }
    } __except (EXCEPTION_EXECUTE_HANDLER) {
        result = nullptr;
    }
    ReleaseSRWLockShared(&s_brSyncDataLock);
    return result;
}

static const wchar_t* __fastcall HookDpActionGetTitle(void* tbl, uint32_t actionId) {
    const wchar_t* ovr = DpLookupActionText(actionId, false);
    if (ovr) return ovr;
    return s_origDpGetTitle ? s_origDpGetTitle(tbl, actionId) : L"";
}

static const wchar_t* __fastcall HookDpActionGetDesc(void* tbl, uint32_t actionId) {
    const wchar_t* ovr = DpLookupActionText(actionId, true);
    if (ovr) return ovr;
    return s_origDpGetDesc ? s_origDpGetDesc(tbl, actionId) : L"";
}

static const wchar_t* __fastcall HookDpActionGetIndicatorDesc(void* tbl, uint32_t actionId) {
    const wchar_t* ovr = DpLookupActionText(actionId, true);
    if (ovr) return ovr;
    return s_origDpGetIndDesc ? s_origDpGetIndDesc(tbl, actionId) : L"";
}

static BYTE* DpResolveTableData(BYTE* tbl, uint32_t* outCount) {
    if (!tbl || !s_dpDataPoolBaseAddr) return nullptr;
    __try {
        const uint32_t count  = *(const uint32_t*)(tbl + 0x08);
        const uint32_t handle = *(const uint32_t*)(tbl + 0x18);
        if (count == 0 || count > 200000u || handle < 0x10000000u) return nullptr;
        BYTE** pool = *s_dpDataPoolBaseAddr;
        if (!pool) return nullptr;
        const uint32_t poolIdx = (handle >> 28) - 1u;
        BYTE* chunkBase = pool[poolIdx * 3u];
        if (!chunkBase) return nullptr;
        if (outCount) *outCount = count;
        return chunkBase + (handle & 0x0FFFFFFFu);
    } __except (EXCEPTION_EXECUTE_HANDLER) {
        return nullptr;
    }
}

static BYTE* DpFindRecordById(BYTE* tbl, size_t stride, uint32_t targetId) {
    uint32_t count = 0;
    BYTE* base = DpResolveTableData(tbl, &count);
    if (!base || count == 0) return nullptr;
    __try {
        for (uint32_t i = 0; i < count; ++i) {
            BYTE* row = base + (size_t)i * stride;
            if (*(const uint32_t*)(row + 0x00) == targetId) {
                return row;
            }
        }
    } __except (EXCEPTION_EXECUTE_HANDLER) {
    }
    return nullptr;
}

static bool DpReadUtf16String(const BYTE*& p, const BYTE* end, wchar_t* outBuf, size_t maxChars) {
    if (!outBuf || maxChars == 0) return false;
    outBuf[0] = L'\0';
    size_t n = 0;
    while (p + 2 <= end) {
        wchar_t ch = (wchar_t)(*(const uint16_t*)p);
        p += 2;
        if (ch == 0) {
            outBuf[n] = L'\0';
            return true;
        }
        if (n + 1 < maxChars) {
            outBuf[n++] = ch;
        }
    }
    outBuf[n] = L'\0';
    return false;
}

static bool DpIsForbiddenMonetizationWidgetName(const char* name) {
    if (!name || !name[0]) return false;
    static const char* const kExactHide[] = {
        "buy_level_popup_btn",
        "buy_personalpass_popup_btn",
        "btn_open_advanced",
        "bp_charge",
        "reward_list_p",
        "end_buypass_time",
        "end_buypass_title",
        "bp_tab_2", "bp_tab_3", "bp_tab_4", "bp_tab_5", "bp_tab_6",
        "path_tab_new_2", "path_tab_new_3", "path_tab_new_4", "path_tab_new_5", "path_tab_new_6",
        "badge_event_2", "badge_event_3", "badge_event_4", "badge_event_5", "badge_event_6",
        "badge_hot_2", "badge_hot_3", "badge_hot_4", "badge_hot_5", "badge_hot_6",
        "popup_buyexp",
        "popup_advanced",
        "popup_buypersonalpass",
        "buy_level_btn",
        "open_advanced",
        "buy_personalpass"
    };
    for (size_t i = 0; i < sizeof(kExactHide) / sizeof(kExactHide[0]); ++i) {
        if (strcmp(name, kExactHide[i]) == 0) {
            return true;
        }
    }
    return false;
}

static void DpHideStandardOnlyRecursive(void* widget, bool inLevelContainer, int depth) {
    if (!widget || depth > 10) return;
    __try {
        const char* name = BrUiGetName(widget);
        if (DpIsForbiddenMonetizationWidgetName(name)) {
            BrUiSetVisible(widget, false);
            BrUiSetEnabled(widget, false);
            return;
        }

        // Hide unnamed STR_DEVAPASS_DIALOG_UNLOCK_ACTIVATION static inside level_container (frame 140,204,182,39)
        if (inLevelContainer && (!name || !name[0])) {
            BrUiRectD rect{};
            if (BrUiGetFrame(widget, &rect)) {
                if (rect.x >= 134.0 && rect.x <= 146.0 &&
                    rect.y >= 198.0 && rect.y <= 210.0 &&
                    rect.w >= 174.0 && rect.w <= 192.0) {
                    BrUiSetVisible(widget, false);
                    BrUiSetEnabled(widget, false);
                    return;
                }
            }
        }

        // Keep "Accept All" neatly centered inside level_container when Buy Level button is removed
        if (inLevelContainer && name && strcmp(name, "receiv_all") == 0) {
            BrUiRectD rect{};
            if (BrUiGetFrame(widget, &rect) && rect.x != 166.0) {
                rect.x = 166.0;
                BrUiSetFrame(widget, &rect);
            }
        }

        const bool nextInLevelCon = inLevelContainer || (name && strcmp(name, "level_container") == 0);

        // Traverse child widgets via UIWidget::GetChildren() (vtable +0x2F8 -> std::list<UIWidget*>*)
        void** vt = *(void***)widget;
        using GetChildrenFn = void* (__fastcall*)(void*);
        void* listObj = ((GetChildrenFn)vt[0x2F8 / 8])(widget);
        if (!listObj) return;
        void* head = *(void**)listObj;
        if (!head) return;
        void* node = *(void**)head;
        int guard = 0;
        while (node && node != head && guard < 256) {
            void* child = *(void**)((BYTE*)node + 0x10);
            if (child) {
                DpHideStandardOnlyRecursive(child, nextInLevelCon, depth + 1);
            }
            node = *(void**)node;
            ++guard;
        }
    } __except (EXCEPTION_EXECUTE_HANDLER) {
    }
}

static void DpHideMonetizationWidgets(void* dlg) {
    if (!dlg) return;
    DpHideStandardOnlyRecursive(dlg, false, 0);
}

static void __fastcall HookDlgBattlePassRefresh(BYTE* dlg) {
    if (s_origDpRefresh) s_origDpRefresh(dlg);
    DpHideMonetizationWidgets(dlg);
}

static bool DaevaPassOnServerPacket(const BYTE* body, int length) {
    if (!body || length < 8) return false;
    const WORD wire = *(const WORD*)body;
    if (wire != kDaevaPassSyncWire || *(const WORD*)(body + 3) != (WORD)~wire) return false;

    const BYTE* p = body + 5;
    const BYTE* end = body + length;
    if (p + 3 > end) return true;

    const uint8_t protoVer = p[0];
    if (protoVer != 1) return true;
    p += 1;

    __try {
        // 1. Patch BattlePassSeasonTable (stride 0x78) — Standard Pass ONLY
        if (p + 2 > end) return true;
        const uint16_t seasonCount = *(const uint16_t*)p;
        p += 2;
        if (seasonCount > 0) {
            // Clear stale Daeva Pass string overrides ONCE at the start of a sync batch (seasons packet),
            // never on subsequent multi-chunk mission packets so earlier chunks keep their localized titles/descriptions!
            AcquireSRWLockExclusive(&s_brSyncDataLock);
            BrSyncEnsureTables();
            DpClearStringOverridesLocked();
            DpClearActionTextOverridesLocked();
            ReleaseSRWLockExclusive(&s_brSyncDataLock);

            // Expire all static seasons first (eliminates Return Pass 42004 & Novice Pass 32002 in client memory)
            uint32_t allSeasonsCount = 0;
            BYTE* allSeasonsBase = DpResolveTableData(s_dpSeasonTablePtr, &allSeasonsCount);
            if (allSeasonsBase && allSeasonsCount > 0) {
                for (uint32_t idx = 0; idx < allSeasonsCount; ++idx) {
                    BYTE* row = allSeasonsBase + (size_t)idx * 0x78;
                    *(int64_t*)(row + 0x28) = 0;
                    *(int64_t*)(row + 0x30) = 0;
                    *(int64_t*)(row + 0x38) = 0;
                    *(int64_t*)(row + 0x40) = 0;
                }
            }
            // Deactivate all static ScheduledMissionEvent rows before the server re-enables only generated missions
            uint32_t allEventsCount = 0;
            BYTE* allEventsBase = DpResolveTableData(s_dpEventTablePtr, &allEventsCount);
            if (allEventsBase && allEventsCount > 0) {
                for (uint32_t idx = 0; idx < allEventsCount; ++idx) {
                    BYTE* evRow = allEventsBase + (size_t)idx * 0x210;
                    *(uint32_t*)(evRow + 0x14) = 0;
                }
            }
        }
        for (uint16_t i = 0; i < seasonCount; ++i) {
            if (p + 40 > end) break;
            const uint32_t seasonId      = *(const uint32_t*)(p + 0);
            const uint32_t maxLv         = *(const uint32_t*)(p + 4);
            const int64_t  passStartSec  = *(const int64_t*) (p + 8);
            const int64_t  missionEndSec = *(const int64_t*) (p + 16);
            const int64_t  rewardTimeSec = *(const int64_t*) (p + 24);
            const int64_t  passEndSec    = *(const int64_t*) (p + 32);
            p += 40;

            BYTE* row = DpFindRecordById(s_dpSeasonTablePtr, 0x78, seasonId);
            if (row) {
                *(int32_t*)(row + 0x0C) = 0; // Pass_Type = 0 (Standard Pass, zero personal-pass gate)
                *(int32_t*)(row + 0x10) = 0; // pass_type_new_return_user = 0 (visible to ALL players!)
                *(int32_t*)(row + 0x14) = (int32_t)maxLv;
                *(int32_t*)(row + 0x18) = 0; // Start_Limit_Lv = 0 (Level 1!)
                *(int32_t*)(row + 0x1C) = 0; // Buy_Unlockpass_Quna = 0
                *(int32_t*)(row + 0x20) = 0; // Buy_Exp_Quna = 0
                *(int64_t*)(row + 0x28) = passStartSec;
                *(int64_t*)(row + 0x30) = missionEndSec;
                *(int64_t*)(row + 0x38) = rewardTimeSec;
                *(int64_t*)(row + 0x40) = passEndSec;
                *(int32_t*)(row + 0x60) = 0; // Kina_Cost = 0
                *(int32_t*)(row + 0x64) = 0; // Quna_Cost = 0
            }
        }

        // 2. Patch BattlePassRewardTable (stride 0x54)
        if (p + 2 > end) return true;
        const uint16_t rewardCount = *(const uint16_t*)p;
        p += 2;
        for (uint16_t i = 0; i < rewardCount; ++i) {
            if (p + 44 > end) break;
            const uint32_t rewardId     = *(const uint32_t*)(p + 0);
            const uint32_t seasonId     = *(const uint32_t*)(p + 4);
            const uint32_t passLevel    = *(const uint32_t*)(p + 8);
            const uint32_t basicItem1   = *(const uint32_t*)(p + 12);
            const uint32_t basicCount1  = *(const uint32_t*)(p + 16);
            const uint32_t basicItem2   = *(const uint32_t*)(p + 20);
            const uint32_t basicCount2  = *(const uint32_t*)(p + 24);
            const uint32_t unlockItem1  = *(const uint32_t*)(p + 28);
            const uint32_t unlockCount1 = *(const uint32_t*)(p + 32);
            const uint32_t unlockItem2  = *(const uint32_t*)(p + 36);
            const uint32_t unlockCount2 = *(const uint32_t*)(p + 40);
            p += 44;

            BYTE* row = DpFindRecordById(s_dpRewardTablePtr, 0x54, rewardId);
            if (row) {
                *(uint32_t*)(row + 0x08) = seasonId;
                *(uint32_t*)(row + 0x0C) = passLevel;
                // Layout verified @ Game.dll 0x4357DA: +0x14 + (race*4 + track*2 + slot)*8
                // Strictly STANDARD-only pass: Premium/Unlock slots are unconditionally zeroed.
                (void)unlockItem1; (void)unlockCount1; (void)unlockItem2; (void)unlockCount2;
                for (int race = 0; race < 2; ++race) {
                    const size_t baseOff = 0x14 + (size_t)(race * 4) * 8;
                    *(uint32_t*)(row + baseOff + 0x00) = basicItem1;
                    *(uint32_t*)(row + baseOff + 0x04) = basicCount1;
                    *(uint32_t*)(row + baseOff + 0x08) = basicItem2;
                    *(uint32_t*)(row + baseOff + 0x0C) = basicCount2;
                    *(uint32_t*)(row + baseOff + 0x10) = 0u;
                    *(uint32_t*)(row + baseOff + 0x14) = 0u;
                    *(uint32_t*)(row + baseOff + 0x18) = 0u;
                    *(uint32_t*)(row + baseOff + 0x1C) = 0u;
                }
            }
        }

        // 3. Patch ScheduledMissionEventTable (stride 0x210), ScheduledMissionActionTable (stride 0x430) & StringTable overrides
        if (p + 2 > end) return true;
        const uint16_t missionCount = *(const uint16_t*)p;
        p += 2;

        if (missionCount > 0) {
            AcquireSRWLockExclusive(&s_brSyncDataLock);
            BrSyncEnsureTables();
            for (uint16_t i = 0; i < missionCount; ++i) {
                if (p + 17 > end) break;
                const uint32_t eventId     = *(const uint32_t*)(p + 0);
                const uint32_t seasonId    = *(const uint32_t*)(p + 4);
                const uint8_t  period      = p[8];
                const uint32_t targetCount = *(const uint32_t*)(p + 9);
                const uint32_t completeExp = *(const uint32_t*)(p + 13);
                p += 17;

                wchar_t titleW[160];
                wchar_t descW[160];
                if (!DpReadUtf16String(p, end, titleW, 160)) break;
                if (!DpReadUtf16String(p, end, descW, 160)) break;

                uint32_t missionActionId = eventId;
                BYTE* evRow = DpFindRecordById(s_dpEventTablePtr, 0x210, eventId);
                if (evRow) {
                    *(uint32_t*)(evRow + 0x10) = seasonId;
                    *(uint32_t*)(evRow + 0x14) = 1; // active = 1
                    *(uint32_t*)(evRow + 0x38) = (uint32_t)period;
                    *(uint32_t*)(evRow + 0x3C) = 1;  // minlevel = 1
                    *(uint32_t*)(evRow + 0x40) = 80; // maxlevel = 80
                    *(uint32_t*)(evRow + 0x48) = completeExp;
                    const uint32_t mid = *(const uint32_t*)(evRow + 0x20);
                    if (mid != 0) missionActionId = mid;
                }

                BYTE* actRow = DpFindRecordById(s_dpActionTablePtr, 0x430, missionActionId);
                if (actRow) {
                    *(uint32_t*)(actRow + 0x18) = targetCount; // maxprogress
                    const uint32_t titleStrId = *(const uint32_t*)(actRow + 0x08);
                    const uint32_t descStrId  = *(const uint32_t*)(actRow + 0x0C);
                    const uint32_t indStrId   = *(const uint32_t*)(actRow + 0x10);
                    if (titleStrId != 0 && titleW[0] != 0) DpPutStringOverrideWLocked(titleStrId, titleW);
                    if (descStrId  != 0 && descW[0]  != 0) DpPutStringOverrideWLocked(descStrId,  descW);
                    if (indStrId   != 0 && descW[0]  != 0) DpPutStringOverrideWLocked(indStrId,   descW);
                }
                // Always register direct ScheduledMissionAction getter override (keyed by actionId)
                if (missionActionId != 0 && (titleW[0] != 0 || descW[0] != 0)) {
                    DpPutActionTextOverrideLocked(missionActionId, titleW, descW);
                }
            }
            ReleaseSRWLockExclusive(&s_brSyncDataLock);
        }
    } __except (EXCEPTION_EXECUTE_HANDLER) {
    }
    return true; // Consumed custom SM_DAEVAPASS_SYNC packet
}

static void InstallDaevaPassSync(HMODULE hGame) {
    if (!hGame) return;
    if (!TryAcquireSRWLockExclusive(&s_dpInitLock)) return;
    __try {
        if (s_dpInstalled) __leave;
        BYTE* base = (BYTE*)hGame;
        auto dos = (PIMAGE_DOS_HEADER)base;
        if (dos->e_magic != IMAGE_DOS_SIGNATURE || dos->e_lfanew <= 0 || dos->e_lfanew > 0x10000000) __leave;
        auto nt = (PIMAGE_NT_HEADERS)(base + dos->e_lfanew);
        if (nt->Signature != IMAGE_NT_SIGNATURE || nt->FileHeader.Machine != IMAGE_FILE_MACHINE_AMD64) __leave;

        // 1. All 4 Daeva Pass CDataTable singletons in one unique registration block @ 0xA681A4
        static const BYTE kTablesPat[] = {
            0x48, 0x8D, 0x05, 0,0,0,0,  0x48, 0x89, 0x85, 0x08, 0x07, 0x00, 0x00,
            0x48, 0x8D, 0x05, 0,0,0,0,  0x48, 0x89, 0x85, 0x28, 0x07, 0x00, 0x00,
            0x48, 0x8D, 0x05, 0,0,0,0,  0x48, 0x89, 0x85, 0x48, 0x07, 0x00, 0x00,
            0x48, 0x8D, 0x05, 0,0,0,0,  0x48, 0x89, 0x85, 0x68, 0x07, 0x00, 0x00
        };
        static const char kTablesMask[] =
            "xxx????xxxxxxx"
            "xxx????xxxxxxx"
            "xxx????xxxxxxx"
            "xxx????xxxxxxx";
        static_assert(sizeof(kTablesMask) - 1 == sizeof(kTablesPat), "kTablesPat mask");
        BYTE* tblSite = QunaFindUnique(base, nt, kTablesPat, kTablesMask, sizeof(kTablesPat));
        if (tblSite) {
            s_dpActionTablePtr = tblSite + 0  + 7 + *(int32_t*)(tblSite + 0  + 3);
            s_dpEventTablePtr  = tblSite + 14 + 7 + *(int32_t*)(tblSite + 14 + 3);
            s_dpSeasonTablePtr = tblSite + 28 + 7 + *(int32_t*)(tblSite + 28 + 3);
            s_dpRewardTablePtr = tblSite + 42 + 7 + *(int32_t*)(tblSite + 42 + 3);
        }

        // 2. g_DataPoolBase @ 0x436B19
        static const BYTE kPoolPat[] = {
            0xFF, 0xC8, 0x41, 0x8B, 0xC8,
            0x81, 0xE1, 0xFF, 0xFF, 0xFF, 0x0F,
            0x48, 0x8D, 0x14, 0x40,
            0x48, 0x8B, 0x05, 0,0,0,0,
            0x48, 0x03, 0x0C, 0xD0,
            0x8B, 0x46, 0x08,
            0x4C, 0x6B, 0xC8, 0x78
        };
        static const char kPoolMask[] = "xxxxxxxxxxxxxxxxxx????xxxxxxxxxxx";
        static_assert(sizeof(kPoolMask) - 1 == sizeof(kPoolPat), "kPoolPat mask");
        BYTE* poolSite = QunaFindUnique(base, nt, kPoolPat, kPoolMask, sizeof(kPoolPat));
        if (poolSite) {
            s_dpDataPoolBaseAddr = (BYTE***)(poolSite + 15 + 7 + *(int32_t*)(poolSite + 15 + 3));
        }

        // 3. DlgBattlePass::Refresh @ 0x48B5A0
        static const BYTE kRefreshPat[] = {
            0x48, 0x89, 0x5C, 0x24, 0x10,
            0x48, 0x89, 0x6C, 0x24, 0x18,
            0x48, 0x89, 0x74, 0x24, 0x20,
            0x57, 0x41, 0x56, 0x41, 0x57,
            0x48, 0x83, 0xEC, 0x40,
            0x48, 0x8B, 0x3D, 0,0,0,0,
            0x45, 0x33, 0xFF,
            0x48, 0x8B, 0xF1,
            0x48, 0x8B, 0x1F,
            0x48, 0x3B, 0xDF
        };
        static const char kRefreshMask[] = "xxxxxxxxxxxxxxxxxxxxxxxxxxx????xxxxxxxxxxxx";
        static_assert(sizeof(kRefreshMask) - 1 == sizeof(kRefreshPat), "kRefreshPat mask");
        BYTE* refreshFn = QunaFindUnique(base, nt, kRefreshPat, kRefreshMask, sizeof(kRefreshPat));

        // 4. ScheduledMissionAction::GetDesc (0xA00770), GetIndicatorDesc (0xA008B0), and GetTitle (0xA00630 = GetDesc - 0x140)
        static const BYTE kGetDescPat[] = {
            0xFF, 0xFF, 0xFF, 0x48, 0x2B, 0xC1, 0x48, 0x03, 0xD0, 0xEB, 0x03, 0x48, 0x8B, 0xD1, 0x48, 0x85,
            0xD2, 0x7F, 0xCD, 0x4C, 0x3B, 0xC3, 0x48, 0x8B, 0x1C, 0x24, 0x74, 0x05, 0x45, 0x3B, 0x10, 0x73,
            0x03, 0x4D, 0x8B, 0xC1, 0x45, 0x89, 0x53, 0x1C, 0x4D, 0x89, 0x43, 0x20, 0x4D, 0x85, 0xC0, 0x74,
            0x4A, 0x45, 0x8B, 0x50, 0x0C
        };
        static const BYTE kGetIndDescPat[] = {
            0xFF, 0xFF, 0xFF, 0x48, 0x2B, 0xC1, 0x48, 0x03, 0xD0, 0xEB, 0x03, 0x48, 0x8B, 0xD1, 0x48, 0x85,
            0xD2, 0x7F, 0xCD, 0x4C, 0x3B, 0xC3, 0x48, 0x8B, 0x1C, 0x24, 0x74, 0x05, 0x45, 0x3B, 0x10, 0x73,
            0x03, 0x4D, 0x8B, 0xC1, 0x45, 0x89, 0x53, 0x1C, 0x4D, 0x89, 0x43, 0x20, 0x4D, 0x85, 0xC0, 0x74,
            0x4A, 0x45, 0x8B, 0x50, 0x10
        };
        static const char kGetterMask[] = "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx";
        static_assert(sizeof(kGetterMask) - 1 == sizeof(kGetDescPat), "kGetDescPat mask");
        static_assert(sizeof(kGetterMask) - 1 == sizeof(kGetIndDescPat), "kGetIndDescPat mask");

        BYTE* getDescSite = QunaFindUnique(base, nt, kGetDescPat, kGetterMask, sizeof(kGetDescPat));
        BYTE* getIndSite  = QunaFindUnique(base, nt, kGetIndDescPat, kGetterMask, sizeof(kGetIndDescPat));
        BYTE* fnGetDesc   = (getDescSite && getDescSite >= base + 0xB0) ? (getDescSite - 0xB0) : nullptr;
        BYTE* fnGetInd    = (getIndSite  && getIndSite  >= base + 0xB0) ? (getIndSite  - 0xB0) : nullptr;
        BYTE* fnGetTitle  = nullptr;
        if (fnGetDesc && fnGetDesc >= base + 0x140) {
            BYTE* cand = fnGetDesc - 0x140;
            if (cand[0] == 0x48 && cand[1] == 0x83 && cand[2] == 0xEC && cand[3] == 0x08 &&
                cand[0xE1] == 0x45 && cand[0xE2] == 0x8B && cand[0xE3] == 0x50 && cand[0xE4] == 0x08) {
                fnGetTitle = cand;
            }
        }

        s_dpInstalled = true;
        s_qunaServerPacketObserver4 = &DaevaPassOnServerPacket;

        if (refreshFn || fnGetTitle || fnGetDesc || fnGetInd) {
            LONG err = DetourTransactionBegin();
            if (err == NO_ERROR) {
                err = DetourUpdateThread(GetCurrentThread());
                if (err == NO_ERROR && refreshFn) {
                    s_origDpRefresh = (DpRefreshFn)refreshFn;
                    err = DetourAttach(&(PVOID&)s_origDpRefresh, HookDlgBattlePassRefresh);
                }
                if (err == NO_ERROR && fnGetTitle) {
                    s_origDpGetTitle = (DpGetActionStr)fnGetTitle;
                    err = DetourAttach(&(PVOID&)s_origDpGetTitle, HookDpActionGetTitle);
                }
                if (err == NO_ERROR && fnGetDesc) {
                    s_origDpGetDesc = (DpGetActionStr)fnGetDesc;
                    err = DetourAttach(&(PVOID&)s_origDpGetDesc, HookDpActionGetDesc);
                }
                if (err == NO_ERROR && fnGetInd) {
                    s_origDpGetIndDesc = (DpGetActionStr)fnGetInd;
                    err = DetourAttach(&(PVOID&)s_origDpGetIndDesc, HookDpActionGetIndicatorDesc);
                }
                if (err == NO_ERROR) err = DetourTransactionCommit();
                else DetourTransactionAbort();
            } else {
                s_dpInstalled = false;
            }
        }
        OutputDebugStringA("[DaevaPass] Live DB table sync + Action text getters + monetization cleanup installed.\n");
    } __finally {
        ReleaseSRWLockExclusive(&s_dpInitLock);
    }
}

#else
static void InstallDaevaPassSync(HMODULE) {}
#endif
