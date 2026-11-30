#pragma once
// =========================================================================
//  Global & Battle Royale UI/HUD Cleanup + Dialog Blocker (version.dll)
// =========================================================================
//  1. GLOBAL CLEANUP (active across ALL 3 GameServers — GameForge, Remake & BR):
//     - Blocks dialogs: Aion Today (0x17F), Use Level (0x17E), Change Channel
//       (0x0EB), Aion Shop (0x107), Aion Web Shop (0x090), Quna Market (0x088).
//     - Hides UI widgets on ALL 3 GameServers:
//         * system_menu_dialog (0x1E): menu_schedule, menu_gamegrade,
//           menu_channel_change, menu_quna
//         * start_dialog (0x17C): default_quna
//         * radar_dialog (0x0E): item_shop, item_shop_bg, btn_quna_shop, quna_shop_bg
//         * inventory_dialog (0x1A): charge_btn (purple '+' Buy Quna button)
//         * player_info_dialog (0x1D): btn_web_shop
//     - Keeps Daeva Pass (0x146 / 0x1B0, menu_devapass, default_devapass,
//       btn_battlepass) 100% ENABLED on ALL 3 GameServers (including BR!).
//
//  2. BATTLE ROYALE ONLY CLEANUP (strictly gated on BrIsServerActive()):
//     - Blocks all BR-removed dialogs (Legion, Friends, Broker, GlobalTrade,
//       Siel's Anvil, Altar of Transcendence, Storybook, Moreth, Quests,
//       Macro, LFG, Trade, Private Store, Survey, Chat Input).
//     - Hides BR-only icons from System Menu, Start Bar, Map & locks Chat Input.
//     - Restores BR-only widgets cleanly when switching back to GF/Remake
//       while keeping Global removals hidden on all servers.
//
//  Zero C++ exceptions (_HAS_EXCEPTIONS=0).
// =========================================================================

#if defined(_M_AMD64)

static constexpr int kDlgIdRadar         = 0x0E;
static constexpr int kDlgIdInventory     = 0x1A;
static constexpr int kDlgIdPlayerInfo    = 0x1D;
static constexpr int kDlgIdSystemMenu    = 0x1E;
static constexpr int kDlgIdChatInput     = 0xAC;
static constexpr int kDlgIdNewMap        = 0xBB;
static constexpr int kDlgIdBattlePass    = 0x146;
static constexpr int kDlgIdAionLook      = 0x173;
static constexpr int kDlgIdStartBar      = 0x17C;
static constexpr int kDlgIdDevaSchedule  = 0x17F;

static BYTE*   s_brUiMgrPtr       = nullptr;
static SRWLOCK s_brUiCleanupLock  = SRWLOCK_INIT;
static bool    s_brUiCleanupReady = false;

using BrChatInputOnInitFn  = void  (__fastcall*)(BYTE*);
using GlobalDlgInitHookFn  = void* (__fastcall*)(BYTE*, void*, void*, void*);

static BrChatInputOnInitFn s_origChatInputOnInit  = nullptr;
static GlobalDlgInitHookFn s_origInventoryOnInit  = nullptr;
static GlobalDlgInitHookFn s_origPlayerInfoOnInit = nullptr;
static BYTE*               s_brChatInputDlgPtr    = nullptr;
static BYTE*               s_globalInvDlgPtr      = nullptr;
static BYTE*               s_globalPlayerInfoPtr  = nullptr;

// Helper UI calls (ASCII FindChild at vtable +0x370, Show +0xD8, Hide +0xE0, Enable +0xF0)
static inline void* BrUiFindChild(void* parent, const char* asciiName) {
    if (!parent || !asciiName) return nullptr;
    __try {
        void** vt = *(void***)parent;
        using FindFn = void* (__fastcall*)(void*, const char*);
        return ((FindFn)vt[0x370 / 8])(parent, asciiName);
    } __except (EXCEPTION_EXECUTE_HANDLER) {
        return nullptr;
    }
}

static inline void BrUiSetVisible(void* widget, bool visible) {
    if (!widget) return;
    __try {
        void** vt = *(void***)widget;
        using VisFn = void (__fastcall*)(void*, int, int);
        ((VisFn)vt[(visible ? 0xD8 : 0xE0) / 8])(widget, 1, 0);
    } __except (EXCEPTION_EXECUTE_HANDLER) {}
}

static inline void BrUiSetEnabled(void* widget, bool enabled) {
    if (!widget) return;
    __try {
        void** vt = *(void***)widget;
        using EnableFn = void (__fastcall*)(void*, int);
        ((EnableFn)vt[0xF0 / 8])(widget, enabled ? 1 : 0);
    } __except (EXCEPTION_EXECUTE_HANDLER) {}
}

static inline void* BrUiGetDialog(int dialogId) {
    BYTE* mgr = s_brUiMgrPtr;
    if (!mgr || dialogId < 0 || dialogId > 0x241) return nullptr;
    __try {
        return *(void**)(mgr + 0x38 + (size_t)dialogId * 8);
    } __except (EXCEPTION_EXECUTE_HANDLER) {
        return nullptr;
    }
}

static void BrSetChildListVisibility(void* dialog, const char* const* names, size_t count, bool visible) {
    if (!dialog) return;
    for (size_t i = 0; i < count; ++i) {
        void* child = BrUiFindChild(dialog, names[i]);
        if (child) {
            BrUiSetVisible(child, visible);
            BrUiSetEnabled(child, visible);
        }
    }
}

// Forward declaration implemented in daevapass_sync.h
static void DpHideMonetizationWidgets(void* dlg);

// Dialogs blocked GLOBALLY across ALL 3 GameServers (GameForge, Remake & Battle Royale)
static bool GlobalIsBlockedDialogId(int dialogId) {
    switch (dialogId) {
        case 0x17F: // Aion Today (dlg_deva_schedule_browser)
        case 0x17E: // Use Level (dlg_game_grade)
        case 0x0EB: // Change Channel (dlg_channel)
        case 0x107: // Aion Shop (dlg_ingame_shop)
        case 0x090: // Aion Web Shop (dlg_ingame_web_shop)
        case 0x088: // Quna Market / Spinel Shop (dlg_shop_spinel_new)
            return true;
        default:
            return false;
    }
}

// Dialogs blocked STRICTLY on Battle Royale (note: Daeva Pass 0x146 & 0x1B0 are UNBLOCKED!)
static bool BrIsBlockedDialogId(int dialogId) {
    if (GlobalIsBlockedDialogId(dialogId)) return true;
    if (!BrIsServerActive()) return false;
    switch (dialogId) {
        case 0x196: // Siel's Anvil (menu_highcraft)
        case 0x098: // Global Auction House (menu_exchange)
        case 0x083: // Trade (dlg_exchange)
        case 0x0E9: // Macro (dlg_macro)
        case 0x0EA: // Macro name
        case 0x123: // LFG (dlg_party_match)
        case 0x124:
        case 0x125:
        case 0x126:
        case 0x127:
        case 0x0E6: // Friends (menu_friend)
        case 0x163: // Manage Own Channel (dlg_personal_channel)
        case 0x164:
        case 0x099: // Legion create
        case 0x09A: // Legion (dlg_guild_info)
        case 0x09B:
        case 0x09C:
        case 0x09D:
        case 0x09E: // Find Legion (dlg_search_guild)
        case 0x09F:
        case 0x0A0:
        case 0x0A1:
        case 0x0A2:
        case 0x0A3:
        case 0x0C6:
        case 0x02E: // Alliance (dlg_force)
        case 0x02F:
        case 0x07C: // League (menu_force_union)
        case 0x19D: // Altar of Transcendence (dlg_item_compose)
        case 0x19E:
        case 0x19F:
        case 0x11C: // Instance Queue Info (dlg_indun_cooltime)
        case 0x11D:
        case 0x11E:
        case 0x19C: // Relic Appraiser (dlg_option_clear)
        case 0x169: // Book of Legends (menu_storybook)
        case 0x180:
        case 0x182:
        case 0x170: // Moreth (dlg_moros)
        case 0x093: // Quests (dlg_quest_renewal)
        case 0x095: // Quest tracker indicator
        case 0x0C7:
        case 0x189: // Reassign (dlg_item_skill_enchant)
        case 0x18A:
        case 0x0F0: // Influence Ratio (menu_ratio)
        case 0x157: // Login Reward Event (menu_reward)
        case 0x008: // Returnee reward
        case 0x0AD: // Private Store (dlg_personal_shop)
        case 0x0D1: // Survey / Poll (dlg_gm_poll)
        case 0x1BD: // Daily Mission Achv
        case 0x160: // Gacha
        case 0x161:
        case 0x15D: // Lucky Dice
        case 0x144: // Aion Home
        case 0x145: // Customer Support / Restoration
            return true;
        case 0x0AC: // DlgChatInput: completely disable opening/typing into chat when disabled in BR
            return InterlockedCompareExchange(&s_brDisableChatInput, 0, 0) != 0;
        default:
            return false;
    }
}

static void GlobalHideInventoryChargeBtn(void* invDlg) {
    if (!invDlg) return;
    __try {
        void* chargeBtn = *(void**)((BYTE*)invDlg + 0x520);
        if (!chargeBtn) chargeBtn = BrUiFindChild(invDlg, "charge_btn");
        if (chargeBtn) {
            BrUiSetVisible(chargeBtn, false);
            BrUiSetEnabled(chargeBtn, false);
        }
    } __except (EXCEPTION_EXECUTE_HANDLER) {}
}

static void GlobalHidePlayerInfoShopBtn(void* infoDlg) {
    if (!infoDlg) return;
    __try {
        void* webShopBtn = *(void**)((BYTE*)infoDlg + 0x520);
        if (!webShopBtn) webShopBtn = BrUiFindChild(infoDlg, "btn_web_shop");
        if (webShopBtn) {
            BrUiSetVisible(webShopBtn, false);
            BrUiSetEnabled(webShopBtn, false);
        }
    } __except (EXCEPTION_EXECUTE_HANDLER) {}
}

// Applies global UI removals across ALL 3 GameServers (Aion Shop, Quna '+', Aion Today, Use Level, Change Channel)
static void GlobalApplyCleanupOnDialog(int dialogId, void* dlg) {
    if (!dlg) return;
    if (dialogId == kDlgIdSystemMenu) {
        static const char* const kGlobalSysMenuHidden[] = {
            "menu_schedule",       // Aion Today
            "menu_gamegrade",      // Use Level
            "menu_channel_change", // Change Channel
            "menu_quna"            // Aion Shop
        };
        BrSetChildListVisibility(dlg, kGlobalSysMenuHidden, sizeof(kGlobalSysMenuHidden) / sizeof(kGlobalSysMenuHidden[0]), false);
    } else if (dialogId == kDlgIdStartBar) {
        static const char* const kGlobalStartBarHidden[] = {
            "default_quna"         // Aion Shop
        };
        BrSetChildListVisibility(dlg, kGlobalStartBarHidden, sizeof(kGlobalStartBarHidden) / sizeof(kGlobalStartBarHidden[0]), false);
    } else if (dialogId == kDlgIdRadar) {
        static const char* const kGlobalRadarHidden[] = {
            "item_shop",
            "item_shop_bg",
            "btn_quna_shop",
            "quna_shop_bg"
        };
        BrSetChildListVisibility(dlg, kGlobalRadarHidden, sizeof(kGlobalRadarHidden) / sizeof(kGlobalRadarHidden[0]), false);
    } else if (dialogId == kDlgIdInventory) {
        GlobalHideInventoryChargeBtn(dlg);
    } else if (dialogId == kDlgIdPlayerInfo) {
        GlobalHidePlayerInfoShopBtn(dlg);
    } else if (dialogId == kDlgIdBattlePass) {
        DpHideMonetizationWidgets(dlg);
    }
}

static void GlobalApplyUiCleanupNow() {
    GlobalApplyCleanupOnDialog(kDlgIdSystemMenu, BrUiGetDialog(kDlgIdSystemMenu));
    GlobalApplyCleanupOnDialog(kDlgIdStartBar,   BrUiGetDialog(kDlgIdStartBar));
    GlobalApplyCleanupOnDialog(kDlgIdRadar,      BrUiGetDialog(kDlgIdRadar));
    void* inv = BrUiGetDialog(kDlgIdInventory);
    if (!inv) inv = s_globalInvDlgPtr;
    GlobalHideInventoryChargeBtn(inv);
    void* pinfo = BrUiGetDialog(kDlgIdPlayerInfo);
    if (!pinfo) pinfo = s_globalPlayerInfoPtr;
    GlobalHidePlayerInfoShopBtn(pinfo);
    DpHideMonetizationWidgets(BrUiGetDialog(kDlgIdBattlePass));

    static const int kGlobalAutoClose[] = { 0x17F, 0x17E, 0x0EB, 0x107, 0x090, 0x088 };
    for (size_t i = 0; i < sizeof(kGlobalAutoClose) / sizeof(kGlobalAutoClose[0]); ++i) {
        void* d = BrUiGetDialog(kGlobalAutoClose[i]);
        if (d) BrUiSetVisible(d, false);
    }
}

static void BrApplyChatInputLock(bool lockChat) {
    void* dlg = BrUiGetDialog(kDlgIdChatInput);
    if (!dlg) dlg = s_brChatInputDlgPtr;
    if (!dlg) return;
    __try {
        void* inputBox = *(void**)((BYTE*)dlg + 0x4F8);
        if (!inputBox) inputBox = BrUiFindChild(dlg, "chat_input");
        if (inputBox) {
            *(uint32_t*)((BYTE*)inputBox + 0x3D4) = lockChat ? 0u : 0x400u;
            BrUiSetEnabled(inputBox, !lockChat);
            BrUiSetVisible(inputBox, !lockChat);
        }
        static const char* const kChatChildren[] = { "chat_whisper", "chat_emotion", "chat_ime" };
        BrSetChildListVisibility(dlg, kChatChildren, sizeof(kChatChildren) / sizeof(kChatChildren[0]), !lockChat);
        if (lockChat) {
            BrUiSetVisible(dlg, false);
        }
    } __except (EXCEPTION_EXECUTE_HANDLER) {}
}

// Applies BR-ONLY removals (leaving Daeva Pass visible on BR, and Global removals always hidden!)
static void BrApplyCleanupOnDialog(int dialogId, void* dlg, bool hideForBr) {
    if (!dlg) return;
    const bool show = !hideForBr;

    if (dialogId == kDlgIdSystemMenu) {
        static const char* const kBrOnlySysMenu[] = {
            "menu_highcraft",        // Siel's Anvil
            "menu_exchange",         // Global Auction House
            "menu_macro",            // Macro
            "menu_party",            // LFG
            "menu_friend",           // Friends
            "menu_personal_channel", // Manage Own Channel
            "menu_region",           // Legion
            "menu_region_search",    // Find Legion
            "menu_force",            // Alliance
            "menu_force_union",      // League
            "menu_item_compose",     // Altar of Transcendence
            "menu_indun",            // Instance Queue Info
            "menu_option_clear",     // Relic Appraiser
            "menu_storybook",        // Book of Legends
            "menu_moros",            // Moreth
            "menu_mission",          // Quests
            "item_skill_enchant",    // Reassign
            "menu_artifact_cal",     // Influence Ratio / Artifact
            "menu_ratio",            // Influence Ratio
            "menu_reward",           // Login Reward Event
            "menu_personal_shop",    // Private Store
            "menu_aionhome",         // Aion Home
            "menu_customer_support", // Customer Support
            "menu_restoration",      // Restoration
            "menu_probability"       // Probability Info
        };
        BrSetChildListVisibility(dlg, kBrOnlySysMenu, sizeof(kBrOnlySysMenu) / sizeof(kBrOnlySysMenu[0]), show);
        // Always ensure Daeva Pass icon is visible & Global removals stay hidden!
        void* dpBtn = BrUiFindChild(dlg, "menu_devapass");
        if (dpBtn) { BrUiSetVisible(dpBtn, true); BrUiSetEnabled(dpBtn, true); }
        GlobalApplyCleanupOnDialog(dialogId, dlg);
    } else if (dialogId == kDlgIdStartBar) {
        static const char* const kBrOnlyStartBar[] = {
            "default_highcraft",
            "default_exchange",
            "etc_indun",
            "etc_indun_reg",
            "etc_gatha",
            "etc_poll",
            "etc_dice",
            "etc_party_search",
            "etc_dailyquest",
            "etc_missionAchv",
            "etc_attendance",
            "prophet_button"
        };
        BrSetChildListVisibility(dlg, kBrOnlyStartBar, sizeof(kBrOnlyStartBar) / sizeof(kBrOnlyStartBar[0]), show);
        void* dpBtn = BrUiFindChild(dlg, "default_devapass");
        if (dpBtn) { BrUiSetVisible(dpBtn, true); BrUiSetEnabled(dpBtn, true); }
        GlobalApplyCleanupOnDialog(dialogId, dlg);
    } else if (dialogId == kDlgIdRadar) {
        void* bpBtn = BrUiFindChild(dlg, "btn_battlepass");
        if (bpBtn) { BrUiSetVisible(bpBtn, true); BrUiSetEnabled(bpBtn, true); }
        GlobalApplyCleanupOnDialog(dialogId, dlg);
    } else if (dialogId == kDlgIdNewMap) {
        static const char* const kMapRemoved[] = {
            "region_selection",
            "return_list",
            "btn_mini_map",
            "tabbtn_quest",
            "tabbtn_info",
            "party_match",
            "btn_droplist"
        };
        BrSetChildListVisibility(dlg, kMapRemoved, sizeof(kMapRemoved) / sizeof(kMapRemoved[0]), show);
    } else if (dialogId == kDlgIdChatInput) {
        BrApplyChatInputLock(hideForBr && InterlockedCompareExchange(&s_brDisableChatInput, 0, 0) != 0);
    }
}

static void BrApplyUiCleanupNow() {
    GlobalApplyUiCleanupNow();
    if (!BrIsServerActive()) return;
    BrApplyCleanupOnDialog(kDlgIdSystemMenu, BrUiGetDialog(kDlgIdSystemMenu), true);
    BrApplyCleanupOnDialog(kDlgIdStartBar,   BrUiGetDialog(kDlgIdStartBar),   true);
    BrApplyCleanupOnDialog(kDlgIdRadar,      BrUiGetDialog(kDlgIdRadar),      true);
    BrApplyCleanupOnDialog(kDlgIdNewMap,     BrUiGetDialog(kDlgIdNewMap),     true);
    BrApplyChatInputLock(InterlockedCompareExchange(&s_brDisableChatInput, 0, 0) != 0);
    // Close any already-open BR-blocked dialogs (Daeva Pass 0x146 is intentionally NOT closed!)
    static const int kBrAutoClose[] = { 0x095, 0x093, 0x0D1 };
    for (size_t i = 0; i < sizeof(kBrAutoClose) / sizeof(kBrAutoClose[0]); ++i) {
        void* d = BrUiGetDialog(kBrAutoClose[i]);
        if (d) BrUiSetVisible(d, false);
    }
}

static void BrRestoreUiCleanupNow() {
    BrApplyCleanupOnDialog(kDlgIdSystemMenu, BrUiGetDialog(kDlgIdSystemMenu), false);
    BrApplyCleanupOnDialog(kDlgIdStartBar,   BrUiGetDialog(kDlgIdStartBar),   false);
    BrApplyCleanupOnDialog(kDlgIdRadar,      BrUiGetDialog(kDlgIdRadar),      false);
    BrApplyCleanupOnDialog(kDlgIdNewMap,     BrUiGetDialog(kDlgIdNewMap),     false);
    BrApplyChatInputLock(false);
    // Keep Global removals hidden on GameForge & Remake too!
    GlobalApplyUiCleanupNow();
}

static void __fastcall HookBrChatInputOnInit(BYTE* dlg) {
    s_brChatInputDlgPtr = dlg;
    if (s_origChatInputOnInit) s_origChatInputOnInit(dlg);
    if (BrIsServerActive() && InterlockedCompareExchange(&s_brDisableChatInput, 0, 0) != 0) {
        BrApplyChatInputLock(true);
    }
}

static void* __fastcall HookGlobalInventoryOnInit(BYTE* dlg, void* a2, void* a3, void* a4) {
    s_globalInvDlgPtr = dlg;
    void* ret = s_origInventoryOnInit ? s_origInventoryOnInit(dlg, a2, a3, a4) : nullptr;
    GlobalHideInventoryChargeBtn(dlg);
    return ret;
}

static void* __fastcall HookGlobalPlayerInfoOnInit(BYTE* dlg, void* a2, void* a3, void* a4) {
    s_globalPlayerInfoPtr = dlg;
    void* ret = s_origPlayerInfoOnInit ? s_origPlayerInfoOnInit(dlg, a2, a3, a4) : nullptr;
    GlobalHidePlayerInfoShopBtn(dlg);
    return ret;
}

// Invoked by aion_today_fix.h's OpenDialog hook (0x716170)
static bool BrUiCleanupBeforeOpenDialog(void* uiMgr, int dialogId) {
    if (uiMgr) s_brUiMgrPtr = (BYTE*)uiMgr;
    if (BrIsBlockedDialogId(dialogId)) {
        return true; // Block opening completely!
    }
    return false;
}

static void BrUiCleanupAfterOpenDialog(void* uiMgr, int dialogId) {
    if (uiMgr) s_brUiMgrPtr = (BYTE*)uiMgr;
    GlobalApplyCleanupOnDialog(dialogId, BrUiGetDialog(dialogId));
    if (BrIsServerActive()) {
        if (dialogId == kDlgIdSystemMenu || dialogId == kDlgIdStartBar ||
            dialogId == kDlgIdRadar || dialogId == kDlgIdNewMap || dialogId == kDlgIdChatInput) {
            BrApplyCleanupOnDialog(dialogId, BrUiGetDialog(dialogId), true);
        }
    }
}

static void InstallBrUiCleanup(HMODULE hGame) {
    if (!hGame) return;
    if (!TryAcquireSRWLockExclusive(&s_brUiCleanupLock)) return;
    __try {
        if (s_brUiCleanupReady) __leave;
        BYTE* base = (BYTE*)hGame;
        auto dos = (PIMAGE_DOS_HEADER)base;
        if (dos->e_magic != IMAGE_DOS_SIGNATURE || dos->e_lfanew <= 0 || dos->e_lfanew > 0x10000000) __leave;
        auto nt = (PIMAGE_NT_HEADERS)(base + dos->e_lfanew);
        if (nt->Signature != IMAGE_NT_SIGNATURE || nt->FileHeader.Machine != IMAGE_FILE_MACHINE_AMD64) __leave;

        // 1. Resolve g_uiMgr global (0x155F140)
        static const BYTE kUiMgrPat[] = {
            0xD2, 0x74, 0x18,
            0xBA, 0x1F, 0x00, 0x00, 0x00,
            0x48, 0x8D, 0x0D, 0x00, 0x00, 0x00, 0x00,
            0xE8, 0x00, 0x00, 0x00, 0x00,
            0xBA, 0x01, 0x00, 0x00, 0x00,
            0xEB, 0x3E
        };
        static const char kUiMgrMask[] = "xxxxxxxxxxx????x????xxxxxxx";
        static_assert(sizeof(kUiMgrMask) - 1 == sizeof(kUiMgrPat), "kUiMgrPat mask");
        BYTE* uiMgrSite = QunaFindUnique(base, nt, kUiMgrPat, kUiMgrMask, sizeof(kUiMgrPat));
        if (uiMgrSite) {
            int32_t disp = *(int32_t*)(uiMgrSite + 11);
            s_brUiMgrPtr = uiMgrSite + 15 + disp;
        }

        // 2. DlgChatInput::OnInit (0x4BF020)
        static const BYTE kChatInitPat[] = {
            0x40, 0x53, 0x48, 0x83, 0xEC, 0x60,
            0x48, 0x8B, 0xD9,
            0xE8, 0x00, 0x00, 0x00, 0x00,
            0x48, 0x8B, 0x03,
            0x48, 0x8D, 0x15, 0x00, 0x00, 0x00, 0x00,
            0x41, 0xB8, 0x0D, 0x20, 0x00, 0x00,
            0x48, 0x8B, 0xCB,
            0xFF, 0x90, 0x68, 0x03, 0x00, 0x00,
            0x48, 0x89, 0x83, 0xF8, 0x04, 0x00, 0x00
        };
        static const char kChatInitMask[] = "xxxxxxxxxx????xxxxxx????xxxxxxxxxxxxxxxxxxxxxx";
        static_assert(sizeof(kChatInitMask) - 1 == sizeof(kChatInitPat), "kChatInitPat mask");
        BYTE* chatInitFn = QunaFindUnique(base, nt, kChatInitPat, kChatInitMask, sizeof(kChatInitPat));

        // 3. DlgInventory::OnInit (0x56D1A0 — hides charge_btn purple '+' across ALL 3 GameServers)
        static const BYTE kInvInitPat[] = {
            0x48, 0x8B, 0xC4, 0x56, 0x41, 0x54,
            0x48, 0x81, 0xEC, 0x58, 0x01, 0x00, 0x00,
            0x48, 0x89, 0x58, 0x08,
            0x48, 0x8B, 0xF1,
            0x48, 0x89, 0x68, 0x10,
            0x48, 0x89, 0x78, 0x18,
            0x4C, 0x89, 0x70, 0x20,
            0x4C, 0x89, 0x78, 0xE8
        };
        static const char kInvInitMask[] = "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx";
        static_assert(sizeof(kInvInitMask) - 1 == sizeof(kInvInitPat), "kInvInitPat mask");
        BYTE* invInitFn = QunaFindUnique(base, nt, kInvInitPat, kInvInitMask, sizeof(kInvInitPat));

        // 4. DlgPlayerInfo::OnInit (0x6055E0 — hides btn_web_shop across ALL 3 GameServers)
        static const BYTE kPInfoInitPat[] = {
            0x48, 0x89, 0x5C, 0x24, 0x18,
            0x48, 0x89, 0x74, 0x24, 0x20,
            0x57, 0x48, 0x83, 0xEC, 0x20,
            0x48, 0x8B, 0x01,
            0x48, 0x8D, 0x15, 0,0,0,0,
            0x41, 0xB8, 0x25, 0x20, 0x00, 0x00,
            0x48, 0x8B, 0xF9,
            0xFF, 0x90, 0x68, 0x03, 0x00, 0x00
        };
        static const char kPInfoInitMask[] = "xxxxxxxxxxxxxxxxxxxxx????xxxxxxxxxxxxxxx";
        static_assert(sizeof(kPInfoInitMask) - 1 == sizeof(kPInfoInitPat), "kPInfoInitPat mask");
        BYTE* pinfoInitFn = QunaFindUnique(base, nt, kPInfoInitPat, kPInfoInitMask, sizeof(kPInfoInitPat));

        s_brUiCleanupReady = true;

        if (chatInitFn || invInitFn || pinfoInitFn) {
            LONG err = DetourTransactionBegin();
            if (err == NO_ERROR) {
                err = DetourUpdateThread(GetCurrentThread());
                if (err == NO_ERROR && chatInitFn) {
                    s_origChatInputOnInit = (BrChatInputOnInitFn)chatInitFn;
                    err = DetourAttach(&(PVOID&)s_origChatInputOnInit, HookBrChatInputOnInit);
                }
                if (err == NO_ERROR && invInitFn) {
                    s_origInventoryOnInit = (GlobalDlgInitHookFn)invInitFn;
                    err = DetourAttach(&(PVOID&)s_origInventoryOnInit, HookGlobalInventoryOnInit);
                }
                if (err == NO_ERROR && pinfoInitFn) {
                    s_origPlayerInfoOnInit = (GlobalDlgInitHookFn)pinfoInitFn;
                    err = DetourAttach(&(PVOID&)s_origPlayerInfoOnInit, HookGlobalPlayerInfoOnInit);
                }
                if (err == NO_ERROR) err = DetourTransactionCommit();
                else DetourTransactionAbort();
            } else {
                s_brUiCleanupReady = false;
            }
        }
        OutputDebugStringA("[UI-Cleanup] Global + BR UI cleanup, dialog blocker & chat lock installed.\n");
    } __finally {
        ReleaseSRWLockExclusive(&s_brUiCleanupLock);
    }
}
#else
static void GlobalApplyUiCleanupNow() {}
static void BrApplyUiCleanupNow() {}
static void BrRestoreUiCleanupNow() {}
static void InstallBrUiCleanup(HMODULE) {}
#endif
