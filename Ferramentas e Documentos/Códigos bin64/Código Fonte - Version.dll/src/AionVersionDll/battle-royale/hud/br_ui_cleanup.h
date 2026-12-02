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

static constexpr int kDlgIdRadar          = 0x0E;
static constexpr int kDlgIdInventory      = 0x1A;
static constexpr int kDlgIdPlayerInfo     = 0x1D;
static constexpr int kDlgIdSystemMenu     = 0x1E;
static constexpr int kDlgIdNpcDialog      = 0x82;
static constexpr int kDlgIdChatInput      = 0xAC;
static constexpr int kDlgIdNewMap         = 0xBB;
static constexpr int kDlgIdTransparentMap = 0xBC;
static constexpr int kDlgIdBattlePass     = 0x146;
static constexpr int kDlgIdAionLook       = 0x173;
static constexpr int kDlgIdStartBar       = 0x17C;
static constexpr int kDlgIdDevaSchedule   = 0x17F;

static BYTE*   s_brUiMgrPtr       = nullptr;
static SRWLOCK s_brUiCleanupLock  = SRWLOCK_INIT;
static bool    s_brUiCleanupReady = false;

using BrChatInputOnInitFn       = void  (__fastcall*)(BYTE*);
using GlobalDlgInitHookFn       = void* (__fastcall*)(BYTE*, void*, void*, void*);
using StartBarUpdateBtnsFn      = void  (__fastcall*)(BYTE*, int);
using SysMenuRebuildBtnsFn      = void  (__fastcall*)(BYTE*);
using InvCoinOnShowFn           = void  (__fastcall*)(BYTE*);
using PlayerInfoUpdateAccTabFn  = void  (__fastcall*)(BYTE*);
using NpcDialogUpdateDisplayFn  = void  (__fastcall*)(BYTE*);

static BrChatInputOnInitFn      s_origChatInputOnInit       = nullptr;
static GlobalDlgInitHookFn      s_origInventoryOnInit       = nullptr;
static GlobalDlgInitHookFn      s_origPlayerInfoOnInit      = nullptr;
static StartBarUpdateBtnsFn     s_origStartBarUpdateBtns    = nullptr;
static SysMenuRebuildBtnsFn     s_origSysMenuRebuildBtns    = nullptr;
static InvCoinOnShowFn          s_origInvCoinOnShow         = nullptr;
static PlayerInfoUpdateAccTabFn s_origPlayerInfoUpdateAcc   = nullptr;
static NpcDialogUpdateDisplayFn s_origNpcDialogUpdateDisp   = nullptr;
static BYTE*                    s_brChatInputDlgPtr         = nullptr;
static BYTE*                    s_globalInvDlgPtr           = nullptr;
static BYTE*                    s_globalPlayerInfoPtr       = nullptr;
static BYTE*                    s_dlgStartBarPtr            = nullptr;
static BYTE*                    s_dlgSysMenuPtr             = nullptr;

struct BrUiRectD {
    double x, y, w, h;
};

// Native Aion UIWidget vtable helpers (verified via Game.dll disassembly):
//  +0x0B0: const char* GetName()
//  +0x0D8: SetFlags(flagMask, 0)   — bit 1 = VISIBLE, bit 2 = ENABLED
//  +0x0E0: ClearFlags(flagMask, 0) — bit 1 = VISIBLE, bit 2 = ENABLED
//  +0x100: bool IsVisible()        — (flags & 1) != 0
//  +0x178: SetFrame(const BrUiRectD*)
//  +0x198: const BrUiRectD* GetFrame()
//  +0x288: SetText(const wchar_t*)
//  +0x2F8: std::list<UIWidget*>* GetChildren()
//  +0x370: UIWidget* FindChild(const char*)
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

static inline const char* BrUiGetName(void* widget) {
    if (!widget) return nullptr;
    __try {
        void** vt = *(void***)widget;
        using NameFn = const char* (__fastcall*)(void*);
        return ((NameFn)vt[0xB0 / 8])(widget);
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
        using EnableFn = void (__fastcall*)(void*, int, int);
        ((EnableFn)vt[(enabled ? 0xD8 : 0xE0) / 8])(widget, 2, 0);
    } __except (EXCEPTION_EXECUTE_HANDLER) {}
}

static inline bool BrUiIsVisible(void* widget) {
    if (!widget) return false;
    __try {
        void** vt = *(void***)widget;
        using IsVisFn = int (__fastcall*)(void*);
        return ((IsVisFn)vt[0x100 / 8])(widget) != 0;
    } __except (EXCEPTION_EXECUTE_HANDLER) {
        return false;
    }
}

static inline bool BrUiGetFrame(void* widget, BrUiRectD* outRect) {
    if (!widget || !outRect) return false;
    __try {
        void** vt = *(void***)widget;
        using GetFrameFn = const BrUiRectD* (__fastcall*)(void*);
        const BrUiRectD* r = ((GetFrameFn)vt[0x198 / 8])(widget);
        if (!r) return false;
        *outRect = *r;
        return true;
    } __except (EXCEPTION_EXECUTE_HANDLER) {
        return false;
    }
}

// UIWidget::GetScreenRect (verified @ 0xB5AED0, vtable +0x1A8 — returns absolute screen-space pixels!)
static inline bool BrUiGetScreenRect(void* widget, BrUiRectD* outRect) {
    if (!widget || !outRect) return false;
    __try {
        void** vt = *(void***)widget;
        using GetScreenRectFn = const BrUiRectD* (__fastcall*)(void*);
        const BrUiRectD* r = ((GetScreenRectFn)vt[0x1A8 / 8])(widget);
        if (!r) return false;
        *outRect = *r;
        return true;
    } __except (EXCEPTION_EXECUTE_HANDLER) {
        return false;
    }
}

static inline void BrUiSetFrame(void* widget, const BrUiRectD* rect) {
    if (!widget || !rect) return;
    __try {
        void** vt = *(void***)widget;
        using SetFrameFn = void (__fastcall*)(void*, const BrUiRectD*);
        ((SetFrameFn)vt[0x178 / 8])(widget, rect);
    } __except (EXCEPTION_EXECUTE_HANDLER) {}
}

static inline void BrUiSetTextW(void* widget, const wchar_t* text) {
    if (!widget || !text) return;
    __try {
        void** vt = *(void***)widget;
        using SetTextFn = void (__fastcall*)(void*, const wchar_t*);
        ((SetTextFn)vt[0x288 / 8])(widget, text);
    } __except (EXCEPTION_EXECUTE_HANDLER) {}
}

// UIDialog::SetTitleText (verified at DlgDialog vtable +0x660 -> 0xAA2050, writes std::wstring at [dlg+0x348])
static inline void BrUiSetTitleTextW(void* dlg, const wchar_t* text) {
    if (!dlg || !text) return;
    __try {
        void** vt = *(void***)dlg;
        using SetTitleFn = void (__fastcall*)(void*, const wchar_t*);
        ((SetTitleFn)vt[0x660 / 8])(dlg, text);
    } __except (EXCEPTION_EXECUTE_HANDLER) {}
}

static inline const wchar_t* BrUiGetTitleTextW(void* dlg) {
    if (!dlg) return nullptr;
    __try {
        const BYTE* ws = (const BYTE*)dlg + 0x348; // MSVC std::wstring (SSO buf[8] / ptr, size @ +0x10, cap @ +0x18)
        size_t len = *(const size_t*)(ws + 0x10);
        size_t cap = *(const size_t*)(ws + 0x18);
        if (len == 0 || len > 512) return nullptr;
        return (cap >= 8) ? *(const wchar_t* const*)ws : (const wchar_t*)ws;
    } __except (EXCEPTION_EXECUTE_HANDLER) {
        return nullptr;
    }
}

static void BrSanitizeNpcDialogTitle(void* dlg) {
    if (!dlg || !BrIsServerActive()) return;
    const wchar_t* title = BrUiGetTitleTextW(dlg);
    if (!title) return;
    __try {
        if (wcsstr(title, L"Dokkaebi") != nullptr ||
            wcsstr(title, L"dokkaebi") != nullptr ||
            wcsstr(title, L"Lost Academy") != nullptr) {
            BrUiSetTitleTextW(dlg, L"Battle Royale");
        }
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
        // Extra Cube (inv_to_coin @ [invDlg+0x530]): hidden strictly on Battle Royale, visible on GF/Remake
        void* extraCubeBtn = *(void**)((BYTE*)invDlg + 0x530);
        if (!extraCubeBtn) extraCubeBtn = BrUiFindChild(invDlg, "inv_to_coin");
        if (extraCubeBtn) {
            bool showExtraCube = !BrIsServerActive();
            BrUiSetVisible(extraCubeBtn, showExtraCube);
            BrUiSetEnabled(extraCubeBtn, showExtraCube);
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
        // Account Information tab: permanently removed globally across ALL 3 GameServers (GF, Remake & BR)!
        void* accTabBtn = BrUiFindChild(infoDlg, "tabbtn_account_info");
        if (accTabBtn) {
            BrUiSetVisible(accTabBtn, false);
            BrUiSetEnabled(accTabBtn, false);
        }
        void* accTabPage = BrUiFindChild(infoDlg, "tabpage_account_info");
        if (accTabPage) {
            BrUiSetVisible(accTabPage, false);
            BrUiSetEnabled(accTabPage, false);
        }
    } __except (EXCEPTION_EXECUTE_HANDLER) {}
}

// =========================================================================
//  Zero-Gap Resolution/Scale-Aware Layout Reflow for Start Bar (0x17C) & Game Menu (0x1E)
// =========================================================================
static void BrReflowStartBar(void* dlg) {
    if (!dlg) return;
    const bool isBr = BrIsServerActive();

    // Always hide Aion Shop globally across all 3 GameServers
    void* qunaBtn = BrUiFindChild(dlg, "default_quna");
    if (qunaBtn) { BrUiSetVisible(qunaBtn, false); BrUiSetEnabled(qunaBtn, false); }

    BrUiRectD dlgR = {};
    if (!BrUiGetFrame(dlg, &dlgR) || dlgR.w < 60.0 || dlgR.h < 30.0) return;

    void* gmBtn = BrUiFindChild(dlg, "default_game_menu");
    BrUiRectD gmR = {};
    double scale = dlgR.w / 534.0;
    if (gmBtn && BrUiGetFrame(gmBtn, &gmR) && gmR.w > 12.0) {
        scale = gmR.w / 47.0;
    } else {
        gmR.w = 47.0 * scale;
        gmR.h = 47.0 * scale;
    }
    if (scale < 0.45) scale = 0.45;
    if (scale > 3.0)  scale = 3.0;

    // Anchor strictly INSIDE the scaled start_dialog bounds (never overflowing right/bottom edge!)
    const double marginR = 9.0 * scale;
    const double marginB = 7.0 * scale;
    const double step    = 51.0 * scale;
    double curX = dlgR.w - gmR.w - marginR;
    double rowY = dlgR.h - gmR.h - marginB;
    if (curX < 0.0) curX = 0.0;
    if (rowY < 0.0) rowY = 0.0;

    if (isBr) {
        // Battle Royale: strictly ONLY 3 bottom-right icons (Game Menu, Aion Look, Daeva Pass)!
        static const char* const kBrHiddenStart[] = {
            "default_quna",
            "default_exchange",
            "default_highcraft",
            "user_01",
            "user_02",
            "user_03",
            "etc_indun",
            "etc_indun_reg",
            "etc_indun_wait",
            "etc_gatha",
            "etc_poll",
            "etc_dice",
            "etc_party_search",
            "etc_dailyquest",
            "etc_missionAchv",
            "etc_attendance",
            "prophet_button"
        };
        BrSetChildListVisibility(dlg, kBrHiddenStart, sizeof(kBrHiddenStart) / sizeof(kBrHiddenStart[0]), false);

        static const char* const kBrKeptOrder[] = {
            "default_game_menu",
            "default_aionlook",
            "default_devapass"
        };
        for (size_t i = 0; i < sizeof(kBrKeptOrder) / sizeof(kBrKeptOrder[0]); ++i) {
            void* btn = BrUiFindChild(dlg, kBrKeptOrder[i]);
            if (!btn) continue;
            BrUiSetVisible(btn, true);
            BrUiSetEnabled(btn, true);
            BrUiRectD r;
            if (BrUiGetFrame(btn, &r)) {
                r.x = curX;
                r.y = rowY;
                BrUiSetFrame(btn, &r);
            }
            curX -= step;
            if (curX < 2.0 * scale) curX = 2.0 * scale;
        }
    } else {
        // GameForge / Remake: restore BR-hidden icons (Global Auction House, Siel's Anvil, etc.)
        // as BOTH visible AND enabled (Game.dll FUN_180321dd0 only toggles bit 1 VISIBLE and never
        // re-sets bit 2 ENABLED after Battle Royale cleared it!), while keeping default_quna hidden.
        static const char* const kStdAlwaysActive[] = {
            "default_game_menu",
            "default_aionlook",
            "default_devapass",
            "default_exchange",
            "default_highcraft"
        };
        for (size_t i = 0; i < sizeof(kStdAlwaysActive) / sizeof(kStdAlwaysActive[0]); ++i) {
            void* btn = BrUiFindChild(dlg, kStdAlwaysActive[i]);
            if (btn) {
                BrUiSetVisible(btn, true);
                BrUiSetEnabled(btn, true);
            }
        }
        static const char* const kStdReenableOnly[] = {
            "user_01",
            "user_02",
            "user_03",
            "etc_indun",
            "etc_indun_reg",
            "etc_indun_wait",
            "etc_gatha",
            "etc_poll",
            "etc_dice",
            "etc_party_search",
            "etc_dailyquest",
            "etc_missionAchv",
            "etc_attendance",
            "prophet_button"
        };
        for (size_t i = 0; i < sizeof(kStdReenableOnly) / sizeof(kStdReenableOnly[0]); ++i) {
            void* btn = BrUiFindChild(dlg, kStdReenableOnly[i]);
            if (btn) {
                BrUiSetEnabled(btn, true);
            }
        }

        // Pack visible icons right-to-left with live UI scale (excluding default_quna)
        static const char* const kStdOrder[] = {
            "default_game_menu",
            "default_aionlook",
            "default_devapass",
            "default_exchange",
            "default_highcraft",
            "user_01",
            "user_02",
            "user_03"
        };
        for (size_t i = 0; i < sizeof(kStdOrder) / sizeof(kStdOrder[0]); ++i) {
            void* btn = BrUiFindChild(dlg, kStdOrder[i]);
            if (!btn) continue;
            if (!BrUiIsVisible(btn)) continue;
            BrUiSetEnabled(btn, true);
            BrUiRectD r;
            if (BrUiGetFrame(btn, &r)) {
                r.x = curX;
                r.y = rowY;
                BrUiSetFrame(btn, &r);
            }
            curX -= step;
            if (curX < 2.0 * scale) curX = 2.0 * scale;
        }
    }
}

static void BrReflowSystemMenu(void* dlg) {
    if (!dlg) return;
    const bool isBr = BrIsServerActive();

    // 1. Global removals (permanently hidden across ALL 3 GameServers — never force-shown!)
    static const char* const kGlobalSysMenuHidden[] = {
        "menu_schedule",         // Aion Today
        "menu_gamegrade",        // Use Level
        "menu_channel_change",   // Change Channel
        "menu_quna",             // Aion Shop
        "menu_aionhome",         // Aion Home
        "menu_customer_support", // Player Support
        "menu_restoration",      // Item Restoration
        "menu_reward",           // Login Reward Event
        "menu_probability"       // Probability Info
    };
    BrSetChildListVisibility(dlg, kGlobalSysMenuHidden, sizeof(kGlobalSysMenuHidden) / sizeof(kGlobalSysMenuHidden[0]), false);

    // 2. BR-only removals (restored cleanly on GF/Remake — ONLY legitimate GF/Remake gameplay menus!)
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
        "menu_personal_shop"     // Private Store
    };
    BrSetChildListVisibility(dlg, kBrOnlySysMenu, sizeof(kBrOnlySysMenu) / sizeof(kBrOnlySysMenu[0]), !isBr);

    // Always keep Daeva Pass visible & enabled on ALL 3 GameServers (including BR!)
    void* dpBtn = BrUiFindChild(dlg, "menu_devapass");
    if (dpBtn) {
        BrUiSetVisible(dpBtn, true);
        BrUiSetEnabled(dpBtn, true);
    }

    // Re-enforce global removals in case anything re-showed them
    BrSetChildListVisibility(dlg, kGlobalSysMenuHidden, sizeof(kGlobalSysMenuHidden) / sizeof(kGlobalSysMenuHidden[0]), false);

    // Determine live UI scale from system_menu_dialog (XML width = 1196.0)
    BrUiRectD dlgR = {};
    if (!BrUiGetFrame(dlg, &dlgR) || dlgR.w < 200.0) return;
    double scale = dlgR.w / 1196.0;
    if (scale < 0.45) scale = 0.45;
    if (scale > 3.0)  scale = 3.0;

    // 3. Compact visible buttons inside each of the 5 XML containers using LIVE UI SCALE
    //    (zero horizontal gaps, zero lateral clipping, zero vertical holes!).
    struct MenuSectionDef {
        const char* containerName;
        const char* const* buttons;
        size_t buttonCount;
    };
    static const char* const kSecCharacter[] = {
        "cha_info", "cha_title", "cha_rank", "cha_inven", "cha_skill",
        "cha_stigma", "cha_pet", "cha_motion", "item_skill_enchant"
    };
    static const char* const kSecContents[] = {
        "menu_mission", "menu_moros", "menu_map", "menu_storybook", "menu_artifact_cal",
        "menu_personal_shop", "menu_indun", "menu_highcraft", "menu_option_clear", "menu_item_compose"
    };
    static const char* const kSecCommunity[] = {
        "menu_party", "menu_friend", "menu_personal_channel", "menu_ranking01", "menu_ranking02",
        "menu_ranking03", "menu_region", "menu_region_search", "menu_force", "menu_force_union"
    };
    static const char* const kSecService[] = {
        "menu_macro", "menu_memo", "menu_customer_support", "menu_restoration", "menu_channel_change",
        "menu_schedule", "menu_aionhome", "menu_reward", "menu_gamegrade", "menu_probability"
    };
    static const char* const kSecQuickMenu[] = {
        "menu_devapass", "menu_aionlook", "menu_quna", "menu_exchange", "menu_hud",
        "menu_ratio", "menu_setting", "menu_cha_select", "menu_logout"
    };
    static const MenuSectionDef kSections[] = {
        { "character",  kSecCharacter, sizeof(kSecCharacter) / sizeof(kSecCharacter[0]) },
        { "contents",   kSecContents,  sizeof(kSecContents)  / sizeof(kSecContents[0])  },
        { "community",  kSecCommunity, sizeof(kSecCommunity) / sizeof(kSecCommunity[0]) },
        { "service",    kSecService,   sizeof(kSecService)   / sizeof(kSecService[0])   },
        { "quick_menu", kSecQuickMenu, sizeof(kSecQuickMenu) / sizeof(kSecQuickMenu[0]) }
    };

    int visibleSectionRow = 0;
    for (size_t s = 0; s < sizeof(kSections) / sizeof(kSections[0]); ++s) {
        void* container = BrUiFindChild(dlg, kSections[s].containerName);
        if (!container) continue;

        // First collect visible buttons so we can auto-fit inside scaled container width cleanly
        void* visBtns[12] = {};
        int visCount = 0;
        double sampleBtnW = 114.0 * scale;
        for (size_t b = 0; b < kSections[s].buttonCount && visCount < 12; ++b) {
            void* btn = BrUiFindChild(container, kSections[s].buttons[b]);
            if (!btn || !BrUiIsVisible(btn)) continue;
            BrUiRectD br;
            if (BrUiGetFrame(btn, &br) && br.w > 10.0) {
                sampleBtnW = br.w;
            }
            visBtns[visCount++] = btn;
        }

        if (visCount == 0) {
            BrUiSetVisible(container, false);
            continue;
        }

        BrUiSetVisible(container, true);
        BrUiRectD cr = {};
        if (BrUiGetFrame(container, &cr)) {
            cr.x = 3.0 * scale;
            cr.y = (43.0 + (double)visibleSectionRow * 150.0) * scale;
            cr.w = 1187.0 * scale;
            BrUiSetFrame(container, &cr);
        }

        double padX = 6.0 * scale;
        double step = 118.0 * scale;
        double maxAvailW = (cr.w > 20.0 ? cr.w : (1187.0 * scale)) - padX * 2.0;
        if (visCount > 1 && (double)(visCount - 1) * step + sampleBtnW > maxAvailW) {
            step = (maxAvailW - sampleBtnW) / (double)(visCount - 1);
            if (step < sampleBtnW * 0.65) step = sampleBtnW * 0.65;
        }

        for (int col = 0; col < visCount; ++col) {
            BrUiRectD br;
            if (BrUiGetFrame(visBtns[col], &br)) {
                br.x = padX + (double)col * step;
                br.y = 37.0 * scale;
                BrUiSetFrame(visBtns[col], &br);
            }
        }
        ++visibleSectionRow;
    }

    // Resize system_menu_dialog height cleanly in LIVE SCALED coordinates
    if (visibleSectionRow > 0) {
        BrUiRectD dr;
        if (BrUiGetFrame(dlg, &dr)) {
            dr.h = (43.0 + (double)visibleSectionRow * 150.0 + 35.0) * scale;
            BrUiSetFrame(dlg, &dr);
        }
    }
}

// Applies global UI removals across ALL 3 GameServers (Aion Shop, Quna '+', Aion Today, Use Level, Change Channel)
static void GlobalApplyCleanupOnDialog(int dialogId, void* dlg) {
    if (!dlg) return;
    if (dialogId == kDlgIdSystemMenu) {
        BrReflowSystemMenu(dlg);
    } else if (dialogId == kDlgIdStartBar) {
        BrReflowStartBar(dlg);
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
    void* sm = BrUiGetDialog(kDlgIdSystemMenu);
    if (!sm) sm = s_dlgSysMenuPtr;
    GlobalApplyCleanupOnDialog(kDlgIdSystemMenu, sm);
    void* sb = BrUiGetDialog(kDlgIdStartBar);
    if (!sb) sb = s_dlgStartBarPtr;
    GlobalApplyCleanupOnDialog(kDlgIdStartBar, sb);
    GlobalApplyCleanupOnDialog(kDlgIdRadar, BrUiGetDialog(kDlgIdRadar));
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
        } else {
            BrUiSetEnabled(dlg, true);
        }
    } __except (EXCEPTION_EXECUTE_HANDLER) {}
}

// Applies BR-ONLY removals (leaving Daeva Pass visible on BR, and Global removals always hidden!)
static void BrApplyCleanupOnDialog(int dialogId, void* dlg, bool hideForBr) {
    if (!dlg) return;
    const bool show = !hideForBr;

    if (dialogId == kDlgIdSystemMenu) {
        BrReflowSystemMenu(dlg);
    } else if (dialogId == kDlgIdStartBar) {
        BrReflowStartBar(dlg);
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
    } else if (dialogId == kDlgIdInventory) {
        GlobalHideInventoryChargeBtn(dlg);
    } else if (dialogId == kDlgIdPlayerInfo) {
        GlobalHidePlayerInfoShopBtn(dlg);
    }
}

static void BrApplyUiCleanupNow() {
    GlobalApplyUiCleanupNow();
    if (!BrIsServerActive()) return;
    void* sm = BrUiGetDialog(kDlgIdSystemMenu);
    if (!sm) sm = s_dlgSysMenuPtr;
    BrApplyCleanupOnDialog(kDlgIdSystemMenu, sm, true);
    void* sb = BrUiGetDialog(kDlgIdStartBar);
    if (!sb) sb = s_dlgStartBarPtr;
    BrApplyCleanupOnDialog(kDlgIdStartBar, sb, true);
    BrApplyCleanupOnDialog(kDlgIdRadar,   BrUiGetDialog(kDlgIdRadar),   true);
    BrApplyCleanupOnDialog(kDlgIdNewMap,  BrUiGetDialog(kDlgIdNewMap),  true);
    BrApplyChatInputLock(InterlockedCompareExchange(&s_brDisableChatInput, 0, 0) != 0);
    // Close any already-open BR-blocked dialogs (Daeva Pass 0x146 is intentionally NOT closed!)
    static const int kBrAutoClose[] = { 0x095, 0x093, 0x0D1 };
    for (size_t i = 0; i < sizeof(kBrAutoClose) / sizeof(kBrAutoClose[0]); ++i) {
        void* d = BrUiGetDialog(kBrAutoClose[i]);
        if (d) BrUiSetVisible(d, false);
    }
}

static void BrRestoreUiCleanupNow() {
    void* sm = BrUiGetDialog(kDlgIdSystemMenu);
    if (!sm) sm = s_dlgSysMenuPtr;
    BrApplyCleanupOnDialog(kDlgIdSystemMenu, sm, false);
    void* sb = BrUiGetDialog(kDlgIdStartBar);
    if (!sb) sb = s_dlgStartBarPtr;
    BrApplyCleanupOnDialog(kDlgIdStartBar, sb, false);
    BrApplyCleanupOnDialog(kDlgIdRadar,   BrUiGetDialog(kDlgIdRadar),   false);
    BrApplyCleanupOnDialog(kDlgIdNewMap,  BrUiGetDialog(kDlgIdNewMap),  false);
    BrApplyChatInputLock(false);
    // Keep Global removals hidden on GameForge & Remake too!
    GlobalApplyUiCleanupNow();
}

static void __fastcall HookBrChatInputOnInit(BYTE* dlg) {
    s_brChatInputDlgPtr = dlg;
    if (s_origChatInputOnInit) s_origChatInputOnInit(dlg);
    if (BrIsServerActive() && InterlockedCompareExchange(&s_brDisableChatInput, 0, 0) != 0) {
        BrApplyChatInputLock(true);
    } else {
        BrApplyChatInputLock(false);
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

static void __fastcall HookStartBarUpdateBtns(BYTE* dlg, int mode) {
    s_dlgStartBarPtr = dlg;
    if (s_origStartBarUpdateBtns) s_origStartBarUpdateBtns(dlg, mode);
    BrReflowStartBar(dlg);
}

static void __fastcall HookSysMenuRebuildBtns(BYTE* dlg) {
    s_dlgSysMenuPtr = dlg;
    if (s_origSysMenuRebuildBtns) s_origSysMenuRebuildBtns(dlg);
    BrReflowSystemMenu(dlg);
}

static void __fastcall HookBrInvCoinOnShow(BYTE* dlg) {
    if (BrIsServerActive()) {
        BrUiSetVisible(dlg, false);
        return;
    }
    if (s_origInvCoinOnShow) s_origInvCoinOnShow(dlg);
}

static void __fastcall HookBrPlayerInfoUpdateAcc(BYTE* dlg) {
    s_globalPlayerInfoPtr = dlg;
    if (s_origPlayerInfoUpdateAcc) s_origPlayerInfoUpdateAcc(dlg);
    GlobalHidePlayerInfoShopBtn(dlg);
}

static void __fastcall HookNpcDialogUpdateDisplay(BYTE* dlg) {
    if (s_origNpcDialogUpdateDisp) s_origNpcDialogUpdateDisp(dlg);
    BrSanitizeNpcDialogTitle(dlg);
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
        if (dialogId == kDlgIdNpcDialog) {
            BrSanitizeNpcDialogTitle(BrUiGetDialog(kDlgIdNpcDialog));
        } else if (dialogId == kDlgIdSystemMenu || dialogId == kDlgIdStartBar ||
            dialogId == kDlgIdRadar || dialogId == kDlgIdNewMap || dialogId == kDlgIdChatInput ||
            dialogId == kDlgIdInventory || dialogId == kDlgIdPlayerInfo) {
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

        // 3. DlgInventory::OnInit (0x56D1A0 — hides charge_btn globally + inv_to_coin Extra Cube on BR)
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

        // 4. DlgPlayerInfo::OnInit (0x6055E0 — hides btn_web_shop globally + Account Info tab on BR)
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

        // 5. DlgGameMenuBookmark::UpdateButtons (0x3209A0 — zero-gap bottom-right HUD reflow)
        static const BYTE kStartBarUpdPat[] = {
            0x40, 0x57, 0x48, 0x83, 0xEC, 0x50,
            0x48, 0x89, 0x6C, 0x24, 0x68,
            0x48, 0x8B, 0xF9,
            0x48, 0x89, 0x74, 0x24, 0x70,
            0x8B, 0xF2,
            0x48, 0x8D, 0x00, 0x00, 0x00, 0x00, 0xFF,
            0xF6, 0xC2, 0x02,
            0x0F, 0x00, 0x00, 0x00, 0x00
        };
        static const char kStartBarUpdMask[] = "xxxxxxxxxxxxxxxxxxxxxxx????xxxxx????";
        static_assert(sizeof(kStartBarUpdMask) - 1 == sizeof(kStartBarUpdPat), "kStartBarUpdPat mask");
        BYTE* startBarUpdFn = QunaFindUnique(base, nt, kStartBarUpdPat, kStartBarUpdMask, sizeof(kStartBarUpdPat));

        // 6. DlgGameMenu::RebuildButtons (0x698BA0 — zero-gap Game Menu reflow + Daeva Pass restore)
        static const BYTE kSysMenuRebuildPat[] = {
            0x40, 0x53, 0x55, 0x57, 0x41, 0x56,
            0x48, 0x81, 0xEC, 0x88, 0x00, 0x00, 0x00,
            0x4C, 0x8D, 0xB1, 0x38, 0x05, 0x00, 0x00,
            0x48, 0x8B, 0xF9,
            0x49, 0x8B, 0x06,
            0x49, 0x89, 0x46, 0x08,
            0x49, 0x8B, 0x56, 0x10,
            0x48, 0x2B
        };
        static const char kSysMenuRebuildMask[] = "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx";
        static_assert(sizeof(kSysMenuRebuildMask) - 1 == sizeof(kSysMenuRebuildPat), "kSysMenuRebuildPat mask");
        BYTE* sysMenuRebuildFn = QunaFindUnique(base, nt, kSysMenuRebuildPat, kSysMenuRebuildMask, sizeof(kSysMenuRebuildPat));

        // 7. DlgInventoryCoin::OnShow (0x36B630 — blocks Extra Cube window on BR)
        static const BYTE kInvCoinShowPat[] = {
            0x48, 0x89, 0x5C, 0x24, 0x18, 0x57,
            0x48, 0x83, 0xEC, 0x20,
            0x48, 0x8B, 0xD9,
            0xE8, 0x00, 0x00, 0x00, 0x00,
            0x48, 0x8B, 0x8B, 0xF8, 0x04, 0x00, 0x00,
            0x33, 0xFF,
            0x48, 0x89, 0xBB, 0x18, 0x05
        };
        static const char kInvCoinShowMask[] = "xxxxxxxxxxxxxx????xxxxxxxxxxxxxx";
        static_assert(sizeof(kInvCoinShowMask) - 1 == sizeof(kInvCoinShowPat), "kInvCoinShowPat mask");
        BYTE* invCoinShowFn = QunaFindUnique(base, nt, kInvCoinShowPat, kInvCoinShowMask, sizeof(kInvCoinShowPat));

        // 8. DlgPlayerInfo::UpdateAccountTab (0x6057F0 — hides tabbtn_account_info globally)
        static const BYTE kPInfoAccPat[] = {
            0x48, 0x89, 0x5C, 0x24, 0x10,
            0x48, 0x89, 0x74, 0x24, 0x18,
            0x57, 0x48, 0x83, 0xEC, 0x20,
            0x48, 0x8B, 0xF9,
            0xC7, 0x44, 0x24, 0x30, 0x68, 0x00, 0x00, 0x00,
            0xE8, 0x00, 0x00, 0x00, 0x00,
            0x48, 0x8D, 0x54, 0x24, 0x30
        };
        static const char kPInfoAccMask[] = "xxxxxxxxxxxxxxxxxxxxxxxxxxx????xxxxx";
        static_assert(sizeof(kPInfoAccMask) - 1 == sizeof(kPInfoAccPat), "kPInfoAccPat mask");
        BYTE* pinfoAccFn = QunaFindUnique(base, nt, kPInfoAccPat, kPInfoAccMask, sizeof(kPInfoAccPat));

        // 9. DlgDialog::UpdateDisplay (0x4D8580 — permanently replaces "Dokkaebi Rift" with "Battle Royale" on BR)
        static const BYTE kNpcDlgUpdPat[] = {
            0x48, 0x89, 0x5C, 0x24, 0x08, 0x57,
            0x48, 0x81, 0xEC, 0x60, 0x06, 0x00, 0x00,
            0x48, 0x8B, 0xF9,
            0x48, 0x8B, 0x89, 0x00, 0x05, 0x00, 0x00,
            0x48, 0x85, 0xC9, 0x74, 0x1A,
            0x48, 0x8D, 0x97, 0x68
        };
        static const char kNpcDlgUpdMask[] = "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx";
        static_assert(sizeof(kNpcDlgUpdMask) - 1 == sizeof(kNpcDlgUpdPat), "kNpcDlgUpdPat mask");
        BYTE* npcDlgUpdFn = QunaFindUnique(base, nt, kNpcDlgUpdPat, kNpcDlgUpdMask, sizeof(kNpcDlgUpdPat));

        s_brUiCleanupReady = true;

        if (chatInitFn || invInitFn || pinfoInitFn || startBarUpdFn || sysMenuRebuildFn || invCoinShowFn || pinfoAccFn || npcDlgUpdFn) {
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
                if (err == NO_ERROR && startBarUpdFn) {
                    s_origStartBarUpdateBtns = (StartBarUpdateBtnsFn)startBarUpdFn;
                    err = DetourAttach(&(PVOID&)s_origStartBarUpdateBtns, HookStartBarUpdateBtns);
                }
                if (err == NO_ERROR && sysMenuRebuildFn) {
                    s_origSysMenuRebuildBtns = (SysMenuRebuildBtnsFn)sysMenuRebuildFn;
                    err = DetourAttach(&(PVOID&)s_origSysMenuRebuildBtns, HookSysMenuRebuildBtns);
                }
                if (err == NO_ERROR && invCoinShowFn) {
                    s_origInvCoinOnShow = (InvCoinOnShowFn)invCoinShowFn;
                    err = DetourAttach(&(PVOID&)s_origInvCoinOnShow, HookBrInvCoinOnShow);
                }
                if (err == NO_ERROR && pinfoAccFn) {
                    s_origPlayerInfoUpdateAcc = (PlayerInfoUpdateAccTabFn)pinfoAccFn;
                    err = DetourAttach(&(PVOID&)s_origPlayerInfoUpdateAcc, HookBrPlayerInfoUpdateAcc);
                }
                if (err == NO_ERROR && npcDlgUpdFn) {
                    s_origNpcDialogUpdateDisp = (NpcDialogUpdateDisplayFn)npcDlgUpdFn;
                    err = DetourAttach(&(PVOID&)s_origNpcDialogUpdateDisp, HookNpcDialogUpdateDisplay);
                }
                if (err == NO_ERROR) err = DetourTransactionCommit();
                else DetourTransactionAbort();
            } else {
                s_brUiCleanupReady = false;
            }
        }
        OutputDebugStringA("[UI-Cleanup] Global + BR UI cleanup, zero-gap reflow, Extra Cube/Account Tab & chat lock installed.\n");
    } __finally {
        ReleaseSRWLockExclusive(&s_brUiCleanupLock);
    }
}

struct BrNativeMapRect {
    int   visible;
    float x, y, w, h;
};

// Queries exact live screen-space rectangles of Aion's native Radar (0x0E), Full Map M (0xBB),
// and Transparent Map N (0xBC) directly from Game.dll's UIManager so BR overlays align pixel-perfectly!
extern "C" void BrQueryNativeMapRects(
    BrNativeMapRect* outRadar,
    BrNativeMapRect* outMapM,
    BrNativeMapRect* outMapN,
    int* outIsFullMapN
) {
    if (outRadar)      *outRadar      = {};
    if (outMapM)       *outMapM       = {};
    if (outMapN)       *outMapN       = {};
    if (outIsFullMapN) *outIsFullMapN = 0;

    __try {
        if (outRadar) {
            void* dlg = BrUiGetDialog(kDlgIdRadar);
            if (dlg && BrUiIsVisible(dlg)) {
                void* w = BrUiFindChild(dlg, "radar_wnd");
                BrUiRectD r = {};
                if (w && BrUiIsVisible(w) && BrUiGetScreenRect(w, &r) && r.w > 40.0 && r.h > 40.0) {
                    outRadar->visible = 1;
                    outRadar->x = (float)r.x; outRadar->y = (float)r.y;
                    outRadar->w = (float)r.w; outRadar->h = (float)r.h;
                }
            }
        }
        if (outMapM) {
            void* dlg = BrUiGetDialog(kDlgIdNewMap);
            if (dlg && BrUiIsVisible(dlg)) {
                void* w = BrUiFindChild(dlg, "mapctrl");
                BrUiRectD r = {};
                if (w && BrUiIsVisible(w) && BrUiGetScreenRect(w, &r) && r.w > 100.0 && r.h > 100.0) {
                    outMapM->visible = 1;
                    outMapM->x = (float)r.x; outMapM->y = (float)r.y;
                    outMapM->w = (float)r.w; outMapM->h = (float)r.h;
                }
            }
        }
        if (outMapN) {
            void* dlg = BrUiGetDialog(kDlgIdTransparentMap);
            if (dlg && BrUiIsVisible(dlg)) {
                void* fullW = BrUiFindChild(dlg, "full_mapctrl");
                void* miniW = BrUiFindChild(dlg, "mapctrl");
                BrUiRectD r = {};
                if (fullW && BrUiIsVisible(fullW) && BrUiGetScreenRect(fullW, &r) && r.w > 100.0 && r.h > 100.0) {
                    outMapN->visible = 1;
                    outMapN->x = (float)r.x; outMapN->y = (float)r.y;
                    outMapN->w = (float)r.w; outMapN->h = (float)r.h;
                    if (outIsFullMapN) *outIsFullMapN = 1;
                } else if (miniW && BrUiIsVisible(miniW) && BrUiGetScreenRect(miniW, &r) && r.w > 80.0 && r.h > 80.0) {
                    outMapN->visible = 1;
                    outMapN->x = (float)r.x; outMapN->y = (float)r.y;
                    outMapN->w = (float)r.w; outMapN->h = (float)r.h;
                    if (outIsFullMapN) *outIsFullMapN = 0;
                }
            }
        }
    } __except (EXCEPTION_EXECUTE_HANDLER) {}
}
#else
struct BrNativeMapRect {
    int   visible;
    float x, y, w, h;
};
extern "C" void BrQueryNativeMapRects(BrNativeMapRect* r, BrNativeMapRect* m, BrNativeMapRect* n, int* f) {
    if (r) *r = {};
    if (m) *m = {};
    if (n) *n = {};
    if (f) *f = 0;
}
static void GlobalApplyUiCleanupNow() {}
static void BrApplyUiCleanupNow() {}
static void BrRestoreUiCleanupNow() {}
static void InstallBrUiCleanup(HMODULE) {}
#endif
