#pragma once
// =========================================================================
//  Aion Classic 5.0 (x64) — Unified Static-Data AION Look [SHIFT+R] -> SHOP Bridge
// =========================================================================
//  Drives native DlgAionLook / AionLookShopPage directly from GameServer
//  /data/static_data/aion_look_shop/ XML definitions with deterministic 12h
//  America/Sao_Paulo rotation and dynamic 3-month Daeva Pass exclusivity,
//  with ZERO external web/STS or database catalog dependencies:
//
//  - 5 distinct tabs:
//      1. Skins            (15/12h rotated fashion/skins/wings + 3D preview + top filters)
//      2. Stigmas          (ALL class stigmas, full-width 4-col style + top filters)
//      3. Candies          (5/12h rotated candies, full-width 4-col style + top filter bar)
//      4. Pets             (5/12h rotated pets, full-width 4-col style + top filter bar)
//      5. Foods & Scrolls  (combat foods & scrolls, full-width 4-col style + top filters)
//  - Immediate Quna balance refresh in DlgAionLook (my_money) on every S 0x11B!
//  - Global UI cleanup: hides Home (defaults straight to SHOP), Class/Faction
//    Change, AION Shop, bulk purchase, and purple '+' charge button.
//  - Keeps Modify Appearance & Change Gender visible and enabled (free, 5h CD).
//  - Active uniformly across GameForge, Remake & Battle Royale (ENG & BRA).
//
//  Zero C++ exceptions (_HAS_EXCEPTIONS=0).
// =========================================================================

#if defined(_M_AMD64)

static constexpr WORD kAionLookListWire = 0x272; // (0x1E2 + 0xC4) ^ 0xD4
static constexpr WORD kAionLookReqWire  = 0x493; // (0x3E1 + 0xC4) ^ 0x36
static constexpr WORD kAionLookBuyWire  = 0x490; // (0x3E2 + 0xC4) ^ 0x36
static constexpr int  kAionLookMaxItems = 2048;

#pragma pack(push, 1)
struct AionLookSubItemRaw {
    uint8_t  pad00[0x02];
    uint16_t countShort;   // +0x02
    uint8_t  pad04[0x04];
    double   price;        // +0x08
    uint32_t itemCount;    // +0x10
    uint8_t  pad14[0x08];
    uint32_t itemId;       // +0x1C
    uint8_t  pad20[0x08];
    uint32_t maxQuantity;  // +0x28
    uint8_t  pad2C[0x170 - 0x2C];
};
static_assert(sizeof(AionLookSubItemRaw) == 0x170, "SubItem must be 0x170 bytes");

struct AionLookGoodsEntryRaw {
    uint32_t goodsId;               // +0x000
    uint8_t  pad004[0x08];
    uint16_t labelType;             // +0x00C (0=none, 1=TIME, 2=NEW, 3=HOT, ...)
    uint16_t pad00E;
    int64_t  saleStart;             // +0x010
    int64_t  saleEnd;               // +0x018
    uint8_t  pad020[0x08];
    double   totalPrice;            // +0x028
    uint32_t currencyType;          // +0x030 (0 = Quna)
    uint8_t  pad034[0x13C - 0x034];
    char     goodsNameUtf8[256];    // +0x13C
    uint8_t  pad23C[0x33C - 0x23C];
    char     searchNameUtf8[256];   // +0x33C
    uint8_t  pad43C[0xBD0 - 0x43C];
    void*    discountBegin;         // +0xBD0
    void*    discountEnd;           // +0xBD8
    void*    discountCap;           // +0xBE0
    AionLookSubItemRaw* subBegin;   // +0xBE8
    AionLookSubItemRaw* subEnd;     // +0xBF0
    AionLookSubItemRaw* subCap;     // +0xBF8
};
static_assert(sizeof(AionLookGoodsEntryRaw) == 0xC00, "GoodsEntry must be 0xC00 bytes");

struct AionLookPurchaseItem {
    uint32_t goodsId;    // +0x00
    uint32_t quantity;   // +0x04
    double   price;      // +0x08
    uint16_t categoryId; // +0x10
    uint16_t pad[3];     // +0x12..+0x17
};
static_assert(sizeof(AionLookPurchaseItem) == 0x18, "PurchaseItem must be 0x18 bytes");

struct AionLookPurchaseRequest {
    double                totalPrice; // +0x00
    AionLookPurchaseItem* begin;      // +0x08
    AionLookPurchaseItem* end;        // +0x10
    AionLookPurchaseItem* cap;        // +0x18
};
#pragma pack(pop)

struct AionLookGoodsPtrVec {
    const AionLookGoodsEntryRaw** begin;
    const AionLookGoodsEntryRaw** end;
    const AionLookGoodsEntryRaw** cap;
};

static SRWLOCK                s_shopDataLock       = SRWLOCK_INIT;
static SRWLOCK                s_shopInitLock       = SRWLOCK_INIT;
static bool                   s_shopHooksReady     = false;
static volatile LONG          s_shopActive         = 0;
static volatile LONG64        s_shopRotationEndSec = 0;
static AionLookGoodsEntryRaw* s_shopEntries        = nullptr;
static AionLookSubItemRaw*    s_shopSubItems       = nullptr;
static uint8_t                s_shopCategories[kAionLookMaxItems] = {};
static uint8_t                s_shopLabels[kAionLookMaxItems]     = {};
static int                    s_shopCount          = 0;

// Live DlgAionLook & 5-tab / top-filter state
static BYTE* s_aionLookDialogPtr      = nullptr;
static BYTE* s_aionLookShopPagePtr    = nullptr;
static BYTE* s_aionLookPopupPtr       = nullptr;
static void* s_brFoodsTabBtn          = nullptr; // 5th tab button ("buy_foods_btn") inside sub_tab
static void* s_brStigmaFilterBtns[3]  = {};      // br_stigma_all, br_stigma_normal, br_stigma_greater
static void* s_brFsFilterBtns[3]      = {};      // br_fs_all, br_fs_food, br_fs_scroll
static void* s_brFsFilterContainer    = nullptr;
static void* s_brPetsFilterContainer  = nullptr;
static int   s_brActivePage3Cat       = 4;       // 4 = Pets (buy_actionCard_btn), 5 = Foods & Scrolls (buy_foods_btn)
static int   s_brStigmaFilter         = 0;       // 0=All, 1=Normal (label==0), 2=Greater (label==1)
static int   s_brFsFilter             = 0;       // 0=All, 1=Food (label==0), 2=Scroll (label==1)

// 300ms identical-purchase dedup state
static ULONGLONG s_lastBuyTickMs      = 0;
static uint32_t  s_lastBuyFirstId     = 0;
static uint16_t  s_lastBuyFirstQty    = 0;
static uint16_t  s_lastBuyLineCount   = 0;

using AionLookBuildTabsFn      = void (__fastcall*)(BYTE*);
using AionLookSlot7Fn          = void (__fastcall*)(BYTE*, AionLookGoodsPtrVec*);
using AionLookFindGoodsFn      = const AionLookGoodsEntryRaw* (__fastcall*)(void*, uint32_t);
using AionLookNpPurchaseFn     = int (__fastcall*)(void*, const AionLookPurchaseRequest*, uint8_t, int, void*);
using AionLookSwitchMainTabFn  = void (__fastcall*)(BYTE*, int*);
using AionLookUpdateMoneyFn    = void (__fastcall*)(BYTE*);
using AionLookOnTabSelectedFn  = void (__fastcall*)(BYTE*, int*);
using AionLookOnWidgetEventFn  = int (__fastcall*)(BYTE*, void**);
using AionLookDlgOnShowFn      = void (__fastcall*)(BYTE*);
using AionLookTopBarLayoutFn   = void (__fastcall*)(BYTE*);
using AionLookTileSetItemFn    = void (__fastcall*)(BYTE*, void*, uint8_t);
using AionLookPopupSetItemFn   = void (__fastcall*)(BYTE*, void*, void*);
using QunaChargePopupAFn       = void (__fastcall*)(void*);
using QunaChargePopupBFn       = void (__fastcall*)();
using GameDisplayChatMsgFn     = void (__fastcall*)(void*, int, int, const wchar_t*, void*, void*);

using AionLookClearMapFn       = void (__fastcall*)(BYTE*);
using AionLookAllocNodeFn      = void* (__fastcall*)(BYTE*, const int*, const uint16_t*);
using AionLookInsertNodeFn     = void (__fastcall*)(BYTE*, void*, uint8_t, void*, void*);
using AionLookVecPushFn        = void (__fastcall*)(AionLookGoodsPtrVec*, const AionLookGoodsEntryRaw**, const AionLookGoodsEntryRaw**);

static AionLookBuildTabsFn     s_origBuildTabs      = nullptr;
static AionLookSlot7Fn         s_origApparelSlot7   = nullptr;
static AionLookSlot7Fn         s_origOtherSlot7     = nullptr;
static AionLookFindGoodsFn     s_origFindGoods      = nullptr;
static AionLookNpPurchaseFn    s_origNpPurchase     = nullptr;
static AionLookSwitchMainTabFn s_origSwitchMainTab  = nullptr;
static AionLookUpdateMoneyFn   s_origUpdateMoney    = nullptr;
static AionLookOnTabSelectedFn s_origOnTabSelected  = nullptr;
static AionLookOnWidgetEventFn s_origOnWidgetEvent  = nullptr;
static AionLookDlgOnShowFn     s_origDlgOnShow      = nullptr;
static AionLookTopBarLayoutFn  s_origTopBarLayout   = nullptr;
static AionLookTileSetItemFn   s_origTile1SetItem   = nullptr;
static AionLookTileSetItemFn   s_origTile2SetItem   = nullptr;
static AionLookPopupSetItemFn  s_origPopupSetItem   = nullptr;
static QunaChargePopupAFn      s_origQunaPopupA     = nullptr;
static QunaChargePopupBFn      s_origQunaPopupB     = nullptr;
static GameDisplayChatMsgFn    s_fnDisplayChatMsg   = nullptr;

static void ShowInsufficientQunaWhiteCenter() {
    if (!s_fnDisplayChatMsg) return;
    __try {
        // ChatType::WHITE_CENTER = 34 (0x22), displayType = 0x02 (centered white screen notice, zero popup!)
        s_fnDisplayChatMsg(nullptr, 0x22, 0x02,
            L"Voc\u00EA n\u00E3o possui Quna suficiente para esta compra.",
            nullptr, nullptr);
    } __except (EXCEPTION_EXECUTE_HANDLER) {}
}

static void __fastcall HookShowQunaChargePopupA(void*) {
    // Suppress recharge popup completely across ALL 3 GameServers and display WHITE_CENTER notice.
    ShowInsufficientQunaWhiteCenter();
}

static void __fastcall HookShowQunaChargePopupB() {
    // Suppress recharge popup completely across ALL 3 GameServers and display WHITE_CENTER notice.
    ShowInsufficientQunaWhiteCenter();
}

static AionLookClearMapFn      s_fnClearTabMap      = nullptr;
static AionLookAllocNodeFn     s_fnAllocTabNode     = nullptr;
static AionLookInsertNodeFn    s_fnInsertTabNode    = nullptr;
static AionLookVecPushFn       s_fnVecPushBack      = nullptr;

// Helper UI vtable calls (verified from Game.dll DlgAionLook & UIWidget)
static inline void AionLookWidgetShow(void* w, bool show) {
    if (!w) return;
    __try {
        void** vt = *(void***)w;
        using VisFn = void (__fastcall*)(void*, int, int);
        ((VisFn)vt[(show ? 0xD8 : 0xE0) / 8])(w, 1, 0);
    } __except (EXCEPTION_EXECUTE_HANDLER) {}
}

static inline void AionLookWidgetEnable(void* w, bool enable) {
    if (!w) return;
    __try {
        void** vt = *(void***)w;
        using EnableFn = void (__fastcall*)(void*, int, int);
        ((EnableFn)vt[(enable ? 0xD8 : 0xE0) / 8])(w, 2, 0);
    } __except (EXCEPTION_EXECUTE_HANDLER) {}
}

static inline void AionLookWidgetSetSelected(void* w, bool sel) {
    if (!w) return;
    __try {
        void** vt = *(void***)w;
        using SelFn = void (__fastcall*)(void*, int);
        ((SelFn)vt[0x610 / 8])(w, sel ? 1 : 0);
    } __except (EXCEPTION_EXECUTE_HANDLER) {}
}

static inline void AionLookWidgetSetText(void* w, const wchar_t* text) {
    if (!w || !text) return;
    __try {
        void** vt = *(void***)w;
        using SetTextFn = void (__fastcall*)(void*, const wchar_t*);
        ((SetTextFn)vt[0x288 / 8])(w, text);
    } __except (EXCEPTION_EXECUTE_HANDLER) {}
}

static inline void* AionLookFindChild(void* parent, const char* name) {
    if (!parent || !name) return nullptr;
    __try {
        void** vt = *(void***)parent;
        using FindFn = void* (__fastcall*)(void*, const char*);
        return ((FindFn)vt[0x370 / 8])(parent, name);
    } __except (EXCEPTION_EXECUTE_HANDLER) {
        return nullptr;
    }
}

static inline void AionLookWidgetSetX(void* w, double newX) {
    if (!w) return;
    __try {
        void** vt = *(void***)w;
        using GetFrameFn = const double* (__fastcall*)(void*);
        using SetFrameFn = void (__fastcall*)(void*, const double*);
        double frame[4];
        memcpy(frame, ((GetFrameFn)vt[0x198 / 8])(w), sizeof(frame));
        if (frame[0] != newX) {
            frame[0] = newX;
            ((SetFrameFn)vt[0x178 / 8])(w, frame);
        }
    } __except (EXCEPTION_EXECUTE_HANDLER) {}
}

static bool AionLookEnsureBuffers() {
    if (s_shopEntries && s_shopSubItems) return true;
    if (!s_shopEntries) {
        s_shopEntries = (AionLookGoodsEntryRaw*)VirtualAlloc(
            nullptr, sizeof(AionLookGoodsEntryRaw) * kAionLookMaxItems,
            MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);
    }
    if (!s_shopSubItems) {
        s_shopSubItems = (AionLookSubItemRaw*)VirtualAlloc(
            nullptr, sizeof(AionLookSubItemRaw) * kAionLookMaxItems,
            MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);
    }
    return s_shopEntries != nullptr && s_shopSubItems != nullptr;
}

static void AionLookSendRequestPacket() {
    if (!s_chargeSend || !s_chargeConnection) return;
    BYTE pkt[8];
    *(WORD*)(pkt + 0) = sizeof(pkt);
    *(WORD*)(pkt + 2) = kAionLookReqWire;
    pkt[4] = kChargeStaticByte;
    *(WORD*)(pkt + 5) = (WORD)~kAionLookReqWire;
    pkt[7] = BrIsClientLanguagePtBr() ? 1 : 0; // Piggyback client lang (0=ENG, 1=BRA)
    s_chargeSend(s_chargeConnection, pkt, sizeof(pkt));
}

// Fired directly from quna_fix.h whenever S 0x11B updates Quna balance!
static void AionLookOnQunaBalanceUpdated(LONG64) {
    BYTE* dlg = s_aionLookDialogPtr;
    if (!dlg || !s_origUpdateMoney) return;
    __try {
        if (*(void**)(dlg + 0x568) != nullptr) {
            s_origUpdateMoney(dlg);
        }
    } __except (EXCEPTION_EXECUTE_HANDLER) {
    }
}

static inline bool AionLookIsUnifiedShopActive() {
    return InterlockedCompareExchange(&s_shopActive, 0, 0) != 0;
}

static int64_t AionLookNowEpochSec() {
    FILETIME ft = {};
    GetSystemTimeAsFileTime(&ft);
    ULARGE_INTEGER u = {};
    u.LowPart = ft.dwLowDateTime;
    u.HighPart = ft.dwHighDateTime;
    constexpr uint64_t kEpochDiff100ns = 116444736000000000ULL;
    if (u.QuadPart <= kEpochDiff100ns) return 0;
    return (int64_t)((u.QuadPart - kEpochDiff100ns) / 10000000ULL);
}

static void AionLookFormatCountdown(wchar_t* outBuf, size_t outCap) {
    if (!outBuf || outCap < 32) return;
    int64_t rotEnd = InterlockedCompareExchange64(&s_shopRotationEndSec, 0, 0);
    int64_t rem = 0;
    if (rotEnd > 0) {
        int64_t now = AionLookNowEpochSec();
        rem = (rotEnd > now) ? (rotEnd - now) : 0;
    }
    uint32_t hours = (uint32_t)(rem / 3600);
    uint32_t mins  = (uint32_t)((rem % 3600) / 60);
    uint32_t secs  = (uint32_t)(rem % 60);
    if (BrIsClientLanguagePtBr()) {
        swprintf_s(outBuf, outCap, L"%u %ls %02u %ls e %02u %ls",
            hours, (hours == 1 ? L"hora" : L"horas"),
            mins,  (mins  == 1 ? L"minuto" : L"minutos"),
            secs,  (secs  == 1 ? L"segundo" : L"segundos"));
    } else {
        swprintf_s(outBuf, outCap, L"%u %ls %02u %ls and %02u %ls",
            hours, (hours == 1 ? L"hour" : L"hours"),
            mins,  (mins  == 1 ? L"minute" : L"minutes"),
            secs,  (secs  == 1 ? L"second" : L"seconds"));
    }
}

static void AionLookRefreshDateTxtRecursive(void* widget, const wchar_t* text, int depth) {
    if (!widget || !text || depth > 8) return;
    __try {
        const char* nm = BrUiGetName(widget);
        if (nm && strcmp(nm, "date_txt") == 0) {
            AionLookWidgetShow(widget, true);
            AionLookWidgetSetText(widget, text);
            return;
        }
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
                AionLookRefreshDateTxtRecursive(child, text, depth + 1);
            }
            node = *(void**)node;
            ++guard;
        }
    } __except (EXCEPTION_EXECUTE_HANDLER) {}
}

// Called safely on the main UI render thread (from HookUiBegin2DRender) to tick countdown live once/second
extern "C" void AionLookTickLiveCountdown() {
    if (!AionLookIsUnifiedShopActive()) return;
    static ULONGLONG s_lastTickMs = 0;
    ULONGLONG nowMs = GetTickCount64();
    if (nowMs - s_lastTickMs < 1000ULL) return;
    s_lastTickMs = nowMs;

    BYTE* dlg = s_aionLookDialogPtr;
    if (!dlg || !BrUiIsVisible(dlg)) return;

    wchar_t countdown[128] = {};
    AionLookFormatCountdown(countdown, 128);
    AionLookRefreshDateTxtRecursive(dlg, countdown, 0);

    BYTE* popup = s_aionLookPopupPtr;
    if (popup && BrUiIsVisible(popup)) {
        void* dt = AionLookFindChild(popup, "date_txt");
        if (dt) {
            AionLookWidgetShow(dt, true);
            AionLookWidgetSetText(dt, countdown);
        }
    }
}

static void AionLookApplyBrDialogCleanup(BYTE* dlg) {
    if (!dlg) return;
    // GLOBAL across ALL 3 GameServers (GameForge, Remake & Battle Royale):
    // Hide Home tab, AION Shop button, and purple '+' Buy Quna button; shift Shop & Wardrobe cleanly left.
    AionLookWidgetShow(*(void**)(dlg + 0x508), false); // home_btn
    AionLookWidgetEnable(*(void**)(dlg + 0x508), false);
    AionLookWidgetShow(*(void**)(dlg + 0x550), false); // web_shop_btn
    AionLookWidgetEnable(*(void**)(dlg + 0x550), false);
    AionLookWidgetShow(*(void**)(dlg + 0x560), false); // charge_btn (purple '+')
    AionLookWidgetEnable(*(void**)(dlg + 0x560), false);
    AionLookWidgetSetX(*(void**)(dlg + 0x510), -3.0);  // shop_btn
    AionLookWidgetSetX(*(void**)(dlg + 0x518), 156.0); // wardrobe_btn
    // Keep Modify Appearance & Change Gender visible and enabled everywhere (all 3 GameServers!)
    AionLookWidgetShow(*(void**)(dlg + 0x538), true);  // change_beauty_btn
    AionLookWidgetEnable(*(void**)(dlg + 0x538), true);
    AionLookWidgetShow(*(void**)(dlg + 0x540), true);  // change_gender_btn
    AionLookWidgetEnable(*(void**)(dlg + 0x540), true);
    // Class/Faction Change: hidden strictly on Battle Royale, kept visible on GameForge & Remake
    const bool showCharChange = !BrIsServerActive();
    AionLookWidgetShow(*(void**)(dlg + 0x530), showCharChange); // character_change_btn
    AionLookWidgetEnable(*(void**)(dlg + 0x530), showCharChange);
}

static void AionLookDiscoverCustomWidgets(BYTE* shopPage) {
    if (!shopPage) return;
    void* tabSheet = *(void**)(shopPage + 0x10);
    if (!tabSheet) return;
    void* subTab = AionLookFindChild(tabSheet, "sub_tab");
    if (subTab) {
        s_brFoodsTabBtn = AionLookFindChild(subTab, "buy_foods_btn");
    }
    void* specialPage = AionLookFindChild(tabSheet, "buy_special_page");
    if (specialPage) {
        void* sf = AionLookFindChild(specialPage, "special_filter");
        if (sf) {
            s_brStigmaFilterBtns[0] = AionLookFindChild(sf, "br_stigma_all");
            s_brStigmaFilterBtns[1] = AionLookFindChild(sf, "br_stigma_normal");
            s_brStigmaFilterBtns[2] = AionLookFindChild(sf, "br_stigma_greater");
        }
    }
    void* actionPage = AionLookFindChild(tabSheet, "buy_actionCard_page");
    if (actionPage) {
        s_brFsFilterContainer = AionLookFindChild(actionPage, "br_fs_filter");
        if (s_brFsFilterContainer) {
            s_brFsFilterBtns[0] = AionLookFindChild(s_brFsFilterContainer, "br_fs_all");
            s_brFsFilterBtns[1] = AionLookFindChild(s_brFsFilterContainer, "br_fs_food");
            s_brFsFilterBtns[2] = AionLookFindChild(s_brFsFilterContainer, "br_fs_scroll");
        }
        s_brPetsFilterContainer = AionLookFindChild(actionPage, "br_pets_filter");
    }
    // Hide Hat filter button on Skins tab when DB Shop is active (Skins are strictly Chest/Torso, Wings, Shield)
    void* appearPage = AionLookFindChild(tabSheet, "buy_appearance_page");
    if (appearPage) {
        void* af = AionLookFindChild(appearPage, "appear_tab_sheet");
        if (af) {
            void* afc = AionLookFindChild(af, "appear_filter");
            if (afc) {
                void* hatBtn = AionLookFindChild(afc, "appear_hat_btn");
                if (hatBtn) AionLookWidgetShow(hatBtn, !AionLookIsUnifiedShopActive());
            }
        }
    }
}

static bool AionLookOnServerPacket(const BYTE* body, int length) {
    if (!body || length < 5) return false;
    const WORD wire = *(const WORD*)body;
    if (wire != kAionLookListWire || *(const WORD*)(body + 3) != (WORD)~wire) return false;

    // Header: [C chunkIdx][C totalChunks][C capFlags][D rotationEnd][H count] = 9 bytes after 5-byte packet header
    if (length < 5 + 9) return true;
    const BYTE* p = body + 5;
    const BYTE* end = body + length;

    const uint8_t  chunkIdx    = p[0];
    const uint8_t  totalChunks = p[1];
    const uint8_t  brCapFlags  = p[2];
    const uint32_t rotEndSec   = *(const uint32_t*)(p + 3);
    const uint16_t count       = *(const uint16_t*)(p + 7);
    p += 9;
    (void)totalChunks;
    InterlockedExchange64(&s_shopRotationEndSec, (LONG64)rotEndSec);

    // ONLY activate full Battle Royale restrictions when bit 0x08 (BR full restrictions) is set!
    // GameForge & Remake send capFlags = 0x31 (FreeFly 0x01 | Unified AionLook 0x10 | L10n Sync 0x20).
    BrApplyServerCapabilities(brCapFlags);
    if (brCapFlags & 0x08) {
        BrOnServerActivated();
        BrApplyUiCleanupNow();
        BrApplyChatInputLock((brCapFlags & 0x04) != 0);
    } else {
        GlobalApplyUiCleanupNow();
    }
    if (InterlockedCompareExchange(&s_brClientInfoSent, 1, 0) == 0) {
        BrSendClientInfoPacket();
    }

    AcquireSRWLockExclusive(&s_shopDataLock);
    if (AionLookEnsureBuffers()) {
        if (chunkIdx == 0) {
            s_shopCount = 0;
        }
        for (uint16_t i = 0; i < count; ++i) {
            if (p + 20 > end) break;
            const uint32_t goodsId   = *(const uint32_t*)(p + 0);
            const uint32_t itemId    = *(const uint32_t*)(p + 4);
            const uint32_t itemCount = *(const uint32_t*)(p + 8);
            const uint32_t price     = *(const uint32_t*)(p + 12);
            const uint8_t  catId     = p[16];
            const uint8_t  labelType = p[17];
            const uint16_t nameLen   = *(const uint16_t*)(p + 18);
            p += 20;
            if (p + nameLen > end) break;

            if (s_shopCount < kAionLookMaxItems) {
                const int idx = s_shopCount++;
                AionLookGoodsEntryRaw& g = s_shopEntries[idx];
                AionLookSubItemRaw& sub = s_shopSubItems[idx];
                memset(&g, 0, sizeof(g));
                memset(&sub, 0, sizeof(sub));

                sub.countShort  = (uint16_t)(itemCount > 0xFFFF ? 0xFFFF : itemCount);
                sub.price       = (double)price;
                sub.itemCount   = itemCount;
                sub.itemId      = itemId;
                sub.maxQuantity = 100;

                g.goodsId      = goodsId;
                g.labelType    = (catId == 2 || catId == 5) ? 0 : labelType;
                g.saleStart    = 0;
                g.saleEnd      = (int64_t)rotEndSec;
                g.totalPrice   = (double)price;
                g.currencyType = 0; // Quna
                const size_t copyLen = nameLen < 255 ? nameLen : 255;
                if (copyLen > 0) {
                    memcpy(g.goodsNameUtf8, p, copyLen);
                    memcpy(g.searchNameUtf8, p, copyLen);
                }
                g.goodsNameUtf8[copyLen]  = '\0';
                g.searchNameUtf8[copyLen] = '\0';
                g.subBegin = &sub;
                g.subEnd   = &sub + 1;
                g.subCap   = &sub + 1;
                s_shopCategories[idx] = catId;
                s_shopLabels[idx]     = labelType;
            }
            p += nameLen;
        }
        InterlockedExchange(&s_shopActive, 1);
    }
    ReleaseSRWLockExclusive(&s_shopDataLock);
    return true;
}

static bool AionLookMatchesApparelFilter(uint32_t itemId, int filter) {
    switch (filter) {
        case 0: return true; // All
        case 1: return (itemId - 125000000u) <= 399999u; // Hats (hidden in BR)
        case 2: // Chest / Outfits / Uniforms (excludes shields & wings)
            if ((itemId - 115000000u) <= 99999u) return false;
            if ((itemId - 187000000u) <= 99999u) return false;
            return ((itemId - 110000000u) <= 5099999u) || ((itemId - 120000000u) <= 5399999u);
        case 3: return (itemId - 187000000u) <= 99999u; // Wings
        case 4: return ((itemId - 115000000u) <= 99999u) || ((itemId - 100000000u) <= 3099999u); // Shields
        default: return true;
    }
}

static void AionLookVecAppend(AionLookGoodsPtrVec* vec, const AionLookGoodsEntryRaw* ptr) {
    if (!vec || !ptr) return;
    if (vec->end != vec->cap) {
        *vec->end = ptr;
        vec->end++;
    } else if (s_fnVecPushBack) {
        const AionLookGoodsEntryRaw* tmp = ptr;
        s_fnVecPushBack(vec, vec->end, &tmp);
    }
}

static void __fastcall HookDlgAionLookUpdateMoney(BYTE* dlg) {
    s_aionLookDialogPtr = dlg;
    if (s_origUpdateMoney) s_origUpdateMoney(dlg);
}

static void __fastcall HookDlgAionLookOnShow(BYTE* dlg) {
    s_aionLookDialogPtr = dlg;
    if (s_origDlgOnShow) s_origDlgOnShow(dlg);
    AionLookApplyBrDialogCleanup(dlg);
    // Never stay on removed HOME tab (0): jump straight to SHOP (1) immediately on open!
    if (dlg && *(int*)(dlg + 0x580) == 0 && s_origSwitchMainTab) {
        int forcedShop = 1;
        s_origSwitchMainTab(dlg, &forcedShop);
        AionLookApplyBrDialogCleanup(dlg);
    }
    if (s_origUpdateMoney) {
        s_origUpdateMoney(dlg);
    }
}

static void __fastcall HookDlgAionLookTopBarLayout(BYTE* dlg) {
    s_aionLookDialogPtr = dlg;
    if (s_origTopBarLayout) s_origTopBarLayout(dlg);
    AionLookApplyBrDialogCleanup(dlg);
}

static void __fastcall HookAionLookTile1SetItem(BYTE* tile, void* itemInfo, uint8_t flag) {
    if (s_origTile1SetItem) s_origTile1SetItem(tile, itemInfo, flag);
    if (!AionLookIsUnifiedShopActive() || !tile) return;
    __try {
        void* dateTxt = *(void**)(tile + 0x38);
        if (dateTxt) {
            wchar_t countdown[128] = {};
            AionLookFormatCountdown(countdown, 128);
            AionLookWidgetShow(dateTxt, true);
            AionLookWidgetSetText(dateTxt, countdown);
        }
    } __except (EXCEPTION_EXECUTE_HANDLER) {}
}

static void __fastcall HookAionLookTile2SetItem(BYTE* tile, void* itemInfo, uint8_t flag) {
    if (s_origTile2SetItem) s_origTile2SetItem(tile, itemInfo, flag);
    if (!AionLookIsUnifiedShopActive() || !tile) return;
    __try {
        void* dateTxt = *(void**)(tile + 0x20);
        if (dateTxt) {
            wchar_t countdown[128] = {};
            AionLookFormatCountdown(countdown, 128);
            AionLookWidgetShow(dateTxt, true);
            AionLookWidgetSetText(dateTxt, countdown);
        }
    } __except (EXCEPTION_EXECUTE_HANDLER) {}
}

static void __fastcall HookAionLookPopupSetItem(BYTE* popup, void* a2, void* a3) {
    s_aionLookPopupPtr = popup;
    if (s_origPopupSetItem) s_origPopupSetItem(popup, a2, a3);
    if (!AionLookIsUnifiedShopActive() || !popup) return;
    __try {
        void* dateTxt = AionLookFindChild(popup, "date_txt");
        if (dateTxt) {
            wchar_t countdown[128] = {};
            AionLookFormatCountdown(countdown, 128);
            AionLookWidgetShow(dateTxt, true);
            AionLookWidgetSetText(dateTxt, countdown);
        }
    } __except (EXCEPTION_EXECUTE_HANDLER) {}
}

static void __fastcall HookDlgAionLookSwitchMainTab(BYTE* dlg, int* pTabIndex) {
    s_aionLookDialogPtr = dlg;
    AionLookApplyBrDialogCleanup(dlg);
    int forcedShop = 1;
    if (pTabIndex && *pTabIndex == 0) {
        // HOME tab is removed across ALL 3 GameServers — always default straight to SHOP!
        pTabIndex = &forcedShop;
    }
    if (s_origSwitchMainTab) s_origSwitchMainTab(dlg, pTabIndex);
    AionLookApplyBrDialogCleanup(dlg);
    if (s_origUpdateMoney) {
        s_origUpdateMoney(dlg);
    }
}

static void __fastcall HookAionLookBuildTabs(BYTE* shopPage) {
    s_aionLookShopPagePtr = shopPage;
    if (InterlockedCompareExchange(&s_shopActive, 0, 0) == 0 ||
        !s_fnClearTabMap || !s_fnAllocTabNode || !s_fnInsertTabNode) {
        if (s_origBuildTabs) s_origBuildTabs(shopPage);
        return;
    }

    __try {
        AionLookDiscoverCustomWidgets(shopPage);
        s_fnClearTabMap(shopPage);

        for (int i = 0; i < 4; ++i) {
            AionLookWidgetShow(*(void**)(shopPage + 0x18 + i * 8), false);
        }

        const bool pt = BrIsClientLanguagePtBr();
        const wchar_t* kTabNames[4] = {
            L"Skins",
            L"Stigmas",
            pt ? L"Candys" : L"Candies",
            L"Pets"
        };

        static const double kBrTabX[4] = { 0.0, 144.0, 288.0, 432.0 };
        for (int i = 0; i < 4; ++i) {
            const int tabIdx = i;
            const uint16_t catId = (uint16_t)(i + 1);
            void* node = s_fnAllocTabNode(shopPage, &tabIdx, &catId);
            if (node) {
                BYTE outPair[32] = {};
                s_fnInsertTabNode(shopPage, outPair, 0, (BYTE*)node + 0x1C, node);
            }
            void* btn = *(void**)(shopPage + 0x18 + i * 8);
            if (btn) {
                void** vt = *(void***)btn;
                using SetCatFn = void (__fastcall*)(void*, INT_PTR);
                AionLookWidgetShow(btn, true);
                AionLookWidgetSetX(btn, kBrTabX[i]);
                AionLookWidgetSetText(btn, kTabNames[i]);
                ((SetCatFn)vt[0x2A8 / 8])(btn, (INT_PTR)(int16_t)catId);
            }
        }

        // Configure 5th tab button ("Foods & Scrolls") if present in BR aionlook_dialog.xml
        if (s_brFoodsTabBtn) {
            AionLookWidgetShow(s_brFoodsTabBtn, true);
            AionLookWidgetSetX(s_brFoodsTabBtn, 576.0);
            AionLookWidgetSetText(s_brFoodsTabBtn, pt ? L"Comidas & Scrolls" : L"Foods & Scrolls");
            AionLookWidgetSetSelected(s_brFoodsTabBtn, false);
        }

        if (s_shopCount == 0) {
            AionLookSendRequestPacket();
        }
    } __except (EXCEPTION_EXECUTE_HANDLER) {
    }
}

static void AionLookRefreshFilterButtons() {
    const bool shopActive = AionLookIsUnifiedShopActive();
    for (int i = 0; i < 3; ++i) {
        if (s_brStigmaFilterBtns[i]) {
            AionLookWidgetShow(s_brStigmaFilterBtns[i], shopActive);
            AionLookWidgetSetSelected(s_brStigmaFilterBtns[i], s_brStigmaFilter == i);
        }
        if (s_brFsFilterBtns[i]) {
            AionLookWidgetShow(s_brFsFilterBtns[i], shopActive && s_brActivePage3Cat == 5);
            AionLookWidgetSetSelected(s_brFsFilterBtns[i], s_brFsFilter == i);
        }
    }
    if (s_brFsFilterContainer)   AionLookWidgetShow(s_brFsFilterContainer,   shopActive && s_brActivePage3Cat == 5);
    if (s_brPetsFilterContainer) AionLookWidgetShow(s_brPetsFilterContainer, shopActive && s_brActivePage3Cat == 4);
}

static void __fastcall HookAionLookOnTabSelected(BYTE* shopPage, int* pTabIdx) {
    s_aionLookShopPagePtr = shopPage;
    if (s_origOnTabSelected) s_origOnTabSelected(shopPage, pTabIdx);
    if (!AionLookIsUnifiedShopActive() || !shopPage || !pTabIdx) return;

    __try {
        const int tabIdx = *pTabIdx;
        BYTE* previewCtrl = *(BYTE**)(shopPage + 0x60);
        if (previewCtrl) {
            // Always hide 'bulk purchase' (all_buy_btn at previewCtrl + 0x230) in unified DB shop
            AionLookWidgetShow(*(void**)(previewCtrl + 0x230), false);
            // ONLY Tab 0 (Skins) displays the 3D character preview; all others use full-width 4-col layout.
            if (tabIdx != 0) {
                AionLookWidgetShow(*(void**)(previewCtrl + 0x218), false);
            }
        }

        // Update 4th vs 5th tab button highlight when viewing Pets (cat 4) vs Foods & Scrolls (cat 5)
        if (s_brFoodsTabBtn) {
            void* petsBtn = *(void**)(shopPage + 0x18 + 3 * 8);
            if (tabIdx == 3) {
                AionLookWidgetSetSelected(petsBtn,         s_brActivePage3Cat == 4);
                AionLookWidgetSetSelected(s_brFoodsTabBtn, s_brActivePage3Cat == 5);
            } else {
                AionLookWidgetSetSelected(s_brFoodsTabBtn, false);
            }
        }
        AionLookRefreshFilterButtons();
    } __except (EXCEPTION_EXECUTE_HANDLER) {
    }
}

static int __fastcall HookDlgAionLookOnWidgetEvent(BYTE* dlg, void** eventObj) {
    s_aionLookDialogPtr = dlg;
    if (AionLookIsUnifiedShopActive() && dlg && eventObj && *eventObj) {
        void* clicked = *eventObj;
        BYTE* shopPage = *(BYTE**)(dlg + 0x570);
        if (shopPage && *(int*)(dlg + 0x580) == 1 && s_origOnTabSelected) {
            // 1. Clicked 5th tab button ("Foods & Scrolls")
            if (s_brFoodsTabBtn && clicked == s_brFoodsTabBtn) {
                s_brActivePage3Cat = 5;
                *(int*)(shopPage + 0x58) = 4; // force refresh of buy_actionCard_page
                int tab3 = 3;
                HookAionLookOnTabSelected(shopPage, &tab3);
                return 1;
            }
            // 2. Clicked 4th tab button ("Pets") while already on Foods & Scrolls
            void* petsBtn = *(void**)(shopPage + 0x18 + 3 * 8);
            if (petsBtn && clicked == petsBtn) {
                s_brActivePage3Cat = 4;
                *(int*)(shopPage + 0x58) = 4; // force refresh of buy_actionCard_page
                int tab3 = 3;
                HookAionLookOnTabSelected(shopPage, &tab3);
                return 1;
            }
            // 3. Stigma top filter buttons (All / Normal / Greater)
            for (int f = 0; f < 3; ++f) {
                if (s_brStigmaFilterBtns[f] && clicked == s_brStigmaFilterBtns[f]) {
                    s_brStigmaFilter = f;
                    *(int*)(shopPage + 0x58) = 4;
                    int tab1 = 1;
                    HookAionLookOnTabSelected(shopPage, &tab1);
                    return 1;
                }
            }
            // 4. Foods & Scrolls top filter buttons (All / Foods / Scrolls)
            for (int f = 0; f < 3; ++f) {
                if (s_brFsFilterBtns[f] && clicked == s_brFsFilterBtns[f]) {
                    s_brFsFilter = f;
                    s_brActivePage3Cat = 5;
                    *(int*)(shopPage + 0x58) = 4;
                    int tab3 = 3;
                    HookAionLookOnTabSelected(shopPage, &tab3);
                    return 1;
                }
            }
        }
    }
    return s_origOnWidgetEvent ? s_origOnWidgetEvent(dlg, eventObj) : 0;
}

static void __fastcall HookAionLookApparelSlot7(BYTE* page, AionLookGoodsPtrVec* outVec) {
    if (InterlockedCompareExchange(&s_shopActive, 0, 0) == 0) {
        if (s_origApparelSlot7) s_origApparelSlot7(page, outVec);
        return;
    }
    __try {
        if (!outVec) return;
        outVec->end = outVec->begin;
        const uint16_t catId = *(const uint16_t*)(page + 8);
        const int filter = *(const int*)(page + 0xC0);

        AcquireSRWLockShared(&s_shopDataLock);
        if (s_shopEntries && s_shopSubItems) {
            for (int i = 0; i < s_shopCount; ++i) {
                if (s_shopCategories[i] != (uint8_t)catId) continue;
                if (!AionLookMatchesApparelFilter(s_shopSubItems[i].itemId, filter)) continue;
                AionLookVecAppend(outVec, &s_shopEntries[i]);
            }
        }
        ReleaseSRWLockShared(&s_shopDataLock);
    } __except (EXCEPTION_EXECUTE_HANDLER) {
    }
}

static void __fastcall HookAionLookOtherSlot7(BYTE* page, AionLookGoodsPtrVec* outVec) {
    if (InterlockedCompareExchange(&s_shopActive, 0, 0) == 0) {
        if (s_origOtherSlot7) s_origOtherSlot7(page, outVec);
        return;
    }
    __try {
        if (!outVec) return;
        outVec->end = outVec->begin;
        uint16_t catId = *(const uint16_t*)(page + 8);
        // Page 3 (buy_actionCard_page) hosts BOTH Tab 4 (Pets, cat 4) and Tab 5 (Foods & Scrolls, cat 5)
        if (catId == 4) {
            catId = (uint16_t)s_brActivePage3Cat;
        }

        AcquireSRWLockShared(&s_shopDataLock);
        if (s_shopEntries) {
            for (int i = 0; i < s_shopCount; ++i) {
                if (s_shopCategories[i] != (uint8_t)catId) continue;
                // Apply Stigma top filter (0=All, 1=Normal [label==0], 2=Greater [label==1])
                if (catId == 2) {
                    if (s_brStigmaFilter == 1 && s_shopLabels[i] != 0) continue;
                    if (s_brStigmaFilter == 2 && s_shopLabels[i] != 1) continue;
                }
                // Apply Foods & Scrolls top filter (0=All, 1=Food [label==0], 2=Scroll [label==1])
                if (catId == 5) {
                    if (s_brFsFilter == 1 && s_shopLabels[i] != 0) continue;
                    if (s_brFsFilter == 2 && s_shopLabels[i] != 1) continue;
                }
                AionLookVecAppend(outVec, &s_shopEntries[i]);
            }
        }
        ReleaseSRWLockShared(&s_shopDataLock);
    } __except (EXCEPTION_EXECUTE_HANDLER) {
    }
}

static const AionLookGoodsEntryRaw* __fastcall HookAionLookFindGoods(void* mgr, uint32_t goodsId) {
    if (InterlockedCompareExchange(&s_shopActive, 0, 0) != 0) {
        const AionLookGoodsEntryRaw* found = nullptr;
        AcquireSRWLockShared(&s_shopDataLock);
        if (s_shopEntries) {
            for (int i = 0; i < s_shopCount; ++i) {
                if (s_shopEntries[i].goodsId == goodsId) {
                    found = &s_shopEntries[i];
                    break;
                }
            }
        }
        ReleaseSRWLockShared(&s_shopDataLock);
        if (found) return found;
    }
    return s_origFindGoods ? s_origFindGoods(mgr, goodsId) : nullptr;
}

static int __fastcall HookAionLookNpPurchase(void* npClient, const AionLookPurchaseRequest* req,
                                             uint8_t a3, int a4, void* a5) {
    if (InterlockedCompareExchange(&s_shopActive, 0, 0) == 0) {
        return s_origNpPurchase ? s_origNpPurchase(npClient, req, a3, a4, a5) : -1;
    }
    __try {
        if (!req || !req->begin || req->end <= req->begin || !s_chargeSend || !s_chargeConnection) {
            return 0;
        }
        size_t count = (size_t)(req->end - req->begin);
        if (count > 32) count = 32;

        // 300ms dedup guard: prevent accidental double-fire of identical purchase packets
        const uint32_t firstId  = req->begin[0].goodsId;
        const uint16_t firstQty = (uint16_t)(req->begin[0].quantity > 100 ? 100 : (req->begin[0].quantity == 0 ? 1 : req->begin[0].quantity));
        const ULONGLONG nowTick = GetTickCount64();
        if (nowTick - s_lastBuyTickMs < 300ULL &&
            s_lastBuyLineCount == (uint16_t)count &&
            s_lastBuyFirstId == firstId &&
            s_lastBuyFirstQty == firstQty) {
            return 0;
        }
        s_lastBuyTickMs    = nowTick;
        s_lastBuyLineCount = (uint16_t)count;
        s_lastBuyFirstId   = firstId;
        s_lastBuyFirstQty  = firstQty;

        // Packet: [H len][H wire][C 0x6F][H ~wire][H count] + count * ([D goodsId][H quantity])
        BYTE buf[7 + 2 + 32 * 6];
        const WORD totalLen = (WORD)(7 + 2 + count * 6);
        *(WORD*)(buf + 0) = totalLen;
        *(WORD*)(buf + 2) = kAionLookBuyWire;
        buf[4] = kChargeStaticByte;
        *(WORD*)(buf + 5) = (WORD)~kAionLookBuyWire;
        *(WORD*)(buf + 7) = (WORD)count;

        BYTE* out = buf + 9;
        for (size_t i = 0; i < count; ++i) {
            const AionLookPurchaseItem& item = req->begin[i];
            *(uint32_t*)(out + 0) = item.goodsId;
            *(uint16_t*)(out + 4) = (uint16_t)(item.quantity > 100 ? 100 : (item.quantity == 0 ? 1 : item.quantity));
            out += 6;
        }
        s_chargeSend(s_chargeConnection, buf, totalLen);
        return 0;
    } __except (EXCEPTION_EXECUTE_HANDLER) {
        return 0;
    }
}

static void InstallAionLookShopFix(HMODULE hGame) {
    if (!hGame) return;
    if (!TryAcquireSRWLockExclusive(&s_shopInitLock)) return;
    __try {
        if (s_shopHooksReady) __leave;
        BYTE* base = (BYTE*)hGame;
        auto dos = (PIMAGE_DOS_HEADER)base;
        if (dos->e_magic != IMAGE_DOS_SIGNATURE || dos->e_lfanew <= 0 || dos->e_lfanew > 0x10000000) __leave;
        auto nt = (PIMAGE_NT_HEADERS)(base + dos->e_lfanew);
        if (nt->Signature != IMAGE_NT_SIGNATURE || nt->FileHeader.Machine != IMAGE_FILE_MACHINE_AMD64) __leave;

        // 1. AionLookShopPage::BuildTabs (0x315ED0)
        static const BYTE kBuildTabsPat[] = {
            0x48, 0x89, 0x5C, 0x24, 0x18,
            0x48, 0x89, 0x4C, 0x24, 0x08,
            0x55, 0x56, 0x57, 0x41, 0x54, 0x41, 0x55, 0x41, 0x56, 0x41, 0x57,
            0x48, 0x81, 0xEC, 0x60, 0x02, 0x00, 0x00,
            0x4C, 0x8B, 0xF1, 0xE8
        };
        static const char kBuildTabsMask[] = "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx";
        static_assert(sizeof(kBuildTabsMask) - 1 == sizeof(kBuildTabsPat), "kBuildTabsPat mask");

        // 2. AionLookShop_ApparelPage::slot7 (0x3174D0)
        static const BYTE kApparelPat[] = {
            0x40, 0x56, 0x57,
            0x48, 0x81, 0xEC, 0xE8, 0x00, 0x00, 0x00,
            0x48, 0x8B, 0x02, 0x48, 0x8B, 0xFA, 0x48, 0x89, 0x42, 0x08,
            0x48, 0x8B, 0xF1, 0x4C, 0x8B, 0x15
        };
        static const char kApparelMask[] = "xxxxxxxxxxxxxxxxxxxxxxxxxx";
        static_assert(sizeof(kApparelMask) - 1 == sizeof(kApparelPat), "kApparelPat mask");

        // 3. AionLookShop_OtherPages::slot7 (0x317010)
        static const BYTE kOtherPat[] = {
            0x48, 0x89, 0x5C, 0x24, 0x18,
            0x57, 0x48, 0x83, 0xEC, 0x20,
            0x48, 0x8B, 0x02, 0x48, 0x8B, 0xFA, 0x48, 0x89, 0x42, 0x08,
            0x4C, 0x8B, 0x0D, 0, 0, 0, 0,
            0x49, 0x8B, 0xD1, 0x49, 0x8B, 0x41, 0x08
        };
        static const char kOtherMask[] = "xxxxxxxxxxxxxxxxxxxxxxx????xxxxxxx";
        static_assert(sizeof(kOtherMask) - 1 == sizeof(kOtherPat), "kOtherPat mask");

        // 4. FindGoodsById (0x8EE450)
        static const BYTE kFindPat[] = {
            0x48, 0x89, 0x5C, 0x24, 0x08,
            0x57, 0x48, 0x83, 0xEC, 0x20,
            0x48, 0x8B, 0x05, 0, 0, 0, 0,
            0x8B, 0xFA, 0x48, 0x8B, 0x18, 0x48, 0x3B, 0xD8, 0x74, 0x6D
        };
        static const char kFindMask[] = "xxxxxxxxxxxxx????xxxxxxxxxx";
        static_assert(sizeof(kFindMask) - 1 == sizeof(kFindPat), "kFindPat mask");

        // 5. NP_Purchase (0xA54530)
        static const BYTE kBuyPat[] = {
            0x48, 0x89, 0x54, 0x24, 0x10,
            0x48, 0x89, 0x4C, 0x24, 0x08,
            0x55, 0x41, 0x55, 0x41, 0x57,
            0x48, 0x8D, 0xAC, 0x24, 0x50, 0x00, 0xFF, 0xFF,
            0xB8, 0xB0, 0x00, 0x01, 0x00
        };
        static const char kBuyMask[] = "xxxxxxxxxxxxxxxxxxxxxxxxxxxx";
        static_assert(sizeof(kBuyMask) - 1 == sizeof(kBuyPat), "kBuyPat mask");

        // 6. DlgAionLook::SwitchMainTab (0x314D00)
        static const BYTE kMainTabPat[] = {
            0x40, 0x53, 0x57, 0x41, 0x57, 0x48, 0x83, 0xEC, 0x40,
            0x8B, 0x81, 0x80, 0x05, 0x00, 0x00,
            0x4C, 0x8B, 0xFA, 0x48, 0x89, 0x6C, 0x24, 0x78, 0x48, 0x8B, 0xE9, 0x3B, 0x02
        };
        static const char kMainTabMask[] = "xxxxxxxxxxxxxxxxxxxxxxxxxxxx";
        static_assert(sizeof(kMainTabMask) - 1 == sizeof(kMainTabPat), "kMainTabPat mask");

        // 7. DlgAionLook::UpdateMoneyText (0x314F20)
        static const BYTE kMoneyPat[] = {
            0x40, 0x53, 0x48, 0x81, 0xEC, 0xC0, 0x00, 0x00, 0x00,
            0x48, 0x83, 0xB9, 0x68, 0x05, 0x00, 0x00, 0x00,
            0x48, 0x8B, 0xD9, 0x74, 0x32, 0x4C, 0x8B, 0x05
        };
        static const char kMoneyMask[] = "xxxxxxxxxxxxxxxxxxxxxxxxx";
        static_assert(sizeof(kMoneyMask) - 1 == sizeof(kMoneyPat), "kMoneyPat mask");

        // 8. AionLookShopPage::OnTabSelected (0x316100)
        static const BYTE kTabSelPat[] = {
            0x48, 0x89, 0x5C, 0x24, 0x08, 0x48, 0x89, 0x74, 0x24, 0x10,
            0x48, 0x89, 0x7C, 0x24, 0x18, 0x41, 0x56, 0x48, 0x83, 0xEC, 0x20,
            0x4C, 0x8B, 0xF2, 0x48, 0x8D, 0x71, 0x18, 0x48, 0x8B, 0xF9, 0x33
        };
        static const char kTabSelMask[] = "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx";
        static_assert(sizeof(kTabSelMask) - 1 == sizeof(kTabSelPat), "kTabSelPat mask");

        // 9. DlgAionLook::OnWidgetEvent (0x313960)
        static const BYTE kEvtPat[] = {
            0x4C, 0x8B, 0xDC, 0x55, 0x53, 0x41, 0x56,
            0x49, 0x8D, 0xAB, 0x08, 0xFC, 0xFF, 0xFF,
            0x48, 0x81, 0xEC, 0xE0, 0x04, 0x00, 0x00,
            0x4C, 0x8B, 0xF2, 0x48, 0x8B, 0xD9, 0x48, 0x85, 0xD2
        };
        static const char kEvtMask[] = "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxx";
        static_assert(sizeof(kEvtMask) - 1 == sizeof(kEvtPat), "kEvtPat mask");

        // 10. DlgAionLook::OnShow (0x3146D0 — instant hide of Home/Shop/BR ClassChange on open!)
        static const BYTE kDlgShowPat[] = {
            0x48, 0x8B, 0xC4, 0x48, 0x81, 0xEC, 0x48, 0x04, 0x00, 0x00,
            0x48, 0x89, 0x58, 0x18, 0x48, 0x89, 0x70, 0x20, 0x33, 0xF6,
            0x48, 0x89, 0x78, 0xF8, 0x48, 0x8B, 0xF9,
            0x48, 0x8B, 0x89, 0x20, 0x05, 0x00, 0x00, 0x48, 0x85
        };
        static const char kDlgShowMask[] = "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx";
        static_assert(sizeof(kDlgShowMask) - 1 == sizeof(kDlgShowPat), "kDlgShowPat mask");

        // 11. DlgAionLook::UpdateTopBarLayout (0x314F80 — prevents re-showing Home/Shop!)
        static const BYTE kTopBarPat[] = {
            0x48, 0x83, 0xEC, 0x48, 0x48, 0x89, 0x5C, 0x24, 0x50,
            0xBA, 0x4A, 0x00, 0x00, 0x00, 0x48, 0x8B, 0xD9,
            0x48, 0x89, 0x7C, 0x24, 0x40,
            0x48, 0x8D, 0x0D, 0,0,0,0, 0xE8, 0,0,0,0, 0x84, 0xC0
        };
        static const char kTopBarMask[] = "xxxxxxxxxxxxxxxxxxxxxxxxx????x????xx";
        static_assert(sizeof(kTopBarMask) - 1 == sizeof(kTopBarPat), "kTopBarPat mask");

        // 12. DlgAionLook::OnShow Sanctum/Pandaemonium city check (0x31493C — unlock Modify Appearance & Change Gender EVERYWHERE!)
        static const BYTE kCityCheckPat[] = {
            0x8B, 0x05, 0,0,0,0,
            0x3D, 0x90, 0x9E, 0x8E, 0x06,
            0x0F, 0x84, 0,0,0,0,
            0x3D, 0x10, 0x35, 0x27, 0x07,
            0x0F, 0x84, 0,0,0,0
        };
        static const char kCityCheckMask[] = "xx????xxxxxxx????xxxxxxx????";
        static_assert(sizeof(kCityCheckMask) - 1 == sizeof(kCityCheckPat), "kCityCheckPat mask");

        // 13. AionLookTile1::SetItem (0x311BD0 — Skins 3D-preview tile date_txt @ +0x38)
        static const BYTE kTile1Pat[] = {
            0x48, 0x8B, 0xC4, 0x44, 0x88, 0x40, 0x18, 0x55, 0x56, 0x41, 0x55, 0x41, 0x57,
            0x48, 0x8D, 0xA8, 0xA8, 0xF5, 0xFF, 0xFF, 0x48, 0x81, 0xEC, 0x38, 0x0B, 0x00, 0x00,
            0x48, 0x89, 0x58, 0x10, 0x45, 0x33, 0xED, 0x48, 0x89, 0x78, 0xD8, 0x48, 0x8B, 0xF1,
            0x4C, 0x89, 0x60, 0xD0, 0x49, 0xBC, 0x6F, 0xF1, 0x3F, 0x93, 0x07, 0x00, 0x00, 0x00,
            0x4C, 0x89, 0x70, 0xC8, 0x4C, 0x8B, 0xF2, 0x0F, 0x29, 0x78, 0xA8,
            0x48, 0x8B, 0x42, 0x50, 0x48, 0x85, 0xC0, 0x79, 0x09,
            0x4C, 0x89, 0xAD, 0x60, 0x0A, 0x00, 0x00, 0xEB, 0x0E,
            0x49, 0x3B, 0xC4, 0x49, 0x0F, 0x4F, 0xC4, 0x48, 0x89, 0x85, 0x60, 0x0A, 0x00, 0x00,
            0x48, 0x8D, 0x8D, 0x60, 0x0A, 0x00, 0x00, 0xE8, 0,0,0,0, 0x90,
            0x48, 0x8B, 0x4E, 0x58, 0x48, 0x8B, 0xD8
        };
        static const char kTile1Mask[] = "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx????xxxxxxxx";
        static_assert(sizeof(kTile1Mask) - 1 == sizeof(kTile1Pat), "kTile1Pat mask");

        // 14. AionLookTile2::SetItem (0x68F690 — 4-col Stigmas/Candies/Pets/Foods tile date_txt @ +0x20)
        static const BYTE kTile2Pat[] = {
            0x48, 0x8B, 0xC4, 0x44, 0x88, 0x40, 0x18, 0x55, 0x56, 0x41, 0x55, 0x41, 0x57,
            0x48, 0x8D, 0xA8, 0xA8, 0xF5, 0xFF, 0xFF, 0x48, 0x81, 0xEC, 0x38, 0x0B, 0x00, 0x00,
            0x48, 0x89, 0x58, 0x10, 0x45, 0x33, 0xED, 0x48, 0x89, 0x78, 0xD8, 0x48, 0x8B, 0xF1,
            0x4C, 0x89, 0x60, 0xD0, 0x49, 0xBC, 0x6F, 0xF1, 0x3F, 0x93, 0x07, 0x00, 0x00, 0x00,
            0x4C, 0x89, 0x70, 0xC8, 0x4C, 0x8B, 0xF2, 0x0F, 0x29, 0x78, 0xA8,
            0x48, 0x8B, 0x42, 0x50, 0x48, 0x85, 0xC0, 0x79, 0x09,
            0x4C, 0x89, 0xAD, 0x60, 0x0A, 0x00, 0x00, 0xEB, 0x0E,
            0x49, 0x3B, 0xC4, 0x49, 0x0F, 0x4F, 0xC4, 0x48, 0x89, 0x85, 0x60, 0x0A, 0x00, 0x00,
            0x48, 0x8D, 0x8D, 0x60, 0x0A, 0x00, 0x00, 0xE8, 0,0,0,0, 0x90,
            0x48, 0x8B, 0x4E, 0x40, 0x48, 0x8B, 0xD8
        };
        static const char kTile2Mask[] = "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx????xxxxxxxx";
        static_assert(sizeof(kTile2Mask) - 1 == sizeof(kTile2Pat), "kTile2Pat mask");

        // 15. AionLookPurchasePopup::SetItem (0x692650 — popup confirmation date_txt)
        static const BYTE kPopupPat[] = {
            0x4D, 0x85, 0xC0, 0x0F, 0x84, 0x46, 0x05, 0x00, 0x00,
            0x55, 0x56, 0x57, 0x41, 0x57,
            0x48, 0x8D, 0xAC, 0x24, 0xD8, 0xF1, 0xFF, 0xFF,
            0x48, 0x81, 0xEC, 0x28, 0x0F, 0x00, 0x00,
            0x48, 0x8B, 0xF9, 0x48, 0x89, 0x9C, 0x24
        };
        static const char kPopupMask[] = "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx";
        static_assert(sizeof(kPopupMask) - 1 == sizeof(kPopupPat), "kPopupPat mask");

        // 16. ShowQunaChargePopup_A (0x71F850 — verified 100% unique in Game.dll x64)
        static const BYTE kQunaPopupAPat[] = {
            0x48, 0x8B, 0xC4, 0x48, 0x89, 0x48, 0x08, 0x41, 0x55, 0x41, 0x56,
            0x48, 0x81, 0xEC, 0x98, 0x00, 0x00, 0x00,
            0x48, 0x89, 0x68, 0xE0, 0x48, 0x89, 0x78, 0xD0,
            0x4C, 0x89, 0x60, 0xC8, 0x45, 0x33, 0xE4
        };
        static const char kQunaPopupAMask[] = "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx";
        static_assert(sizeof(kQunaPopupAMask) - 1 == sizeof(kQunaPopupAPat), "kQunaPopupAPat mask");

        // 17. ShowQunaChargePopup_B (0x71FAF0 — verified 100% unique in Game.dll x64, ends with 0xDBD19)
        static const BYTE kQunaPopupBPat[] = {
            0x48, 0x8B, 0xC4, 0x41, 0x55, 0x41, 0x56,
            0x48, 0x81, 0xEC, 0x98, 0x00, 0x00, 0x00,
            0x48, 0x89, 0x68, 0xE0, 0x48, 0x89, 0x78, 0xD0,
            0x4C, 0x89, 0x60, 0xC8, 0x45, 0x33, 0xE4,
            0x44, 0x89, 0x60, 0x08, 0x4C, 0x89, 0x78, 0xC0,
            0xE8, 0,0,0,0,
            0x48, 0x8D, 0x94, 0x24, 0xB0, 0x00, 0x00, 0x00,
            0x48, 0x8D, 0x48, 0x10,
            0xE8, 0,0,0,0,
            0x48, 0x8D, 0x94, 0x24, 0xB8, 0x00, 0x00, 0x00,
            0xC7, 0x84, 0x24, 0xB8, 0x00, 0x00, 0x00, 0x19, 0xBD, 0x0D, 0x00
        };
        static const char kQunaPopupBMask[] =
            "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx????xxxxxxxxxxxx????xxxxxxxxxxxxxxxxxxxx";
        static_assert(sizeof(kQunaPopupBMask) - 1 == sizeof(kQunaPopupBPat), "kQunaPopupBPat mask");

        // 18. DisplayChatMessage (0x180840 — native WHITE_CENTER screen notice, verified 100% unique)
        static const BYTE kDisplayChatMsgPat[] = {
            0x48, 0x8B, 0xC4, 0x48, 0x89, 0x58, 0x10, 0x48, 0x89, 0x48, 0x08,
            0x55, 0x56, 0x57, 0x48, 0x81, 0xEC, 0xD0, 0x08, 0x00, 0x00,
            0x0F, 0x29, 0x78, 0xC8, 0x49, 0x8B, 0xF9, 0x44, 0x0F, 0x29, 0x40, 0xB8
        };
        static const char kDisplayChatMsgMask[] = "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx";
        static_assert(sizeof(kDisplayChatMsgMask) - 1 == sizeof(kDisplayChatMsgPat), "kDisplayChatMsgPat mask");

        BYTE* buildTabsFn = QunaFindUnique(base, nt, kBuildTabsPat, kBuildTabsMask, sizeof(kBuildTabsPat));
        BYTE* apparelFn   = QunaFindUnique(base, nt, kApparelPat,   kApparelMask,   sizeof(kApparelPat));
        BYTE* otherFn     = QunaFindUnique(base, nt, kOtherPat,     kOtherMask,     sizeof(kOtherPat));
        BYTE* findFn      = QunaFindUnique(base, nt, kFindPat,      kFindMask,      sizeof(kFindPat));
        BYTE* buyFn       = QunaFindUnique(base, nt, kBuyPat,       kBuyMask,       sizeof(kBuyPat));
        BYTE* mainTabFn   = QunaFindUnique(base, nt, kMainTabPat,   kMainTabMask,   sizeof(kMainTabPat));
        BYTE* moneyFn     = QunaFindUnique(base, nt, kMoneyPat,     kMoneyMask,     sizeof(kMoneyPat));
        BYTE* tabSelFn    = QunaFindUnique(base, nt, kTabSelPat,    kTabSelMask,    sizeof(kTabSelPat));
        BYTE* evtFn       = QunaFindUnique(base, nt, kEvtPat,       kEvtMask,       sizeof(kEvtPat));
        BYTE* dlgShowFn   = QunaFindUnique(base, nt, kDlgShowPat,   kDlgShowMask,   sizeof(kDlgShowPat));
        BYTE* topBarFn    = QunaFindUnique(base, nt, kTopBarPat,    kTopBarMask,    sizeof(kTopBarPat));
        BYTE* cityCheck   = QunaFindUnique(base, nt, kCityCheckPat, kCityCheckMask, sizeof(kCityCheckPat));
        BYTE* tile1Fn     = QunaFindUnique(base, nt, kTile1Pat,     kTile1Mask,     sizeof(kTile1Pat));
        BYTE* tile2Fn     = QunaFindUnique(base, nt, kTile2Pat,     kTile2Mask,     sizeof(kTile2Pat));
        BYTE* popupFn     = QunaFindUnique(base, nt, kPopupPat,     kPopupMask,     sizeof(kPopupPat));
        BYTE* qunaPopupAFn = QunaFindUnique(base, nt, kQunaPopupAPat, kQunaPopupAMask, sizeof(kQunaPopupAPat));
        BYTE* qunaPopupBFn = QunaFindUnique(base, nt, kQunaPopupBPat, kQunaPopupBMask, sizeof(kQunaPopupBPat));
        BYTE* dispMsgFn    = QunaFindUnique(base, nt, kDisplayChatMsgPat, kDisplayChatMsgMask, sizeof(kDisplayChatMsgPat));
        if (dispMsgFn) s_fnDisplayChatMsg = (GameDisplayChatMsgFn)dispMsgFn;

        // Patch Sanctum/Pandaemonium city restriction globally across ALL 3 GameServers
        // Converts: je +rel32 (0F 84 xx xx xx xx) -> jmp +(rel32+1); nop (E9 xx xx xx xx 90)
        if (cityCheck && cityCheck[11] == 0x0F && cityCheck[12] == 0x84) {
            DWORD oldProt = 0;
            if (VirtualProtect(cityCheck + 11, 6, PAGE_EXECUTE_READWRITE, &oldProt)) {
                int32_t origRel = *(int32_t*)(cityCheck + 13);
                int32_t jmpRel  = origRel + 1;
                cityCheck[11] = 0xE9;
                *(int32_t*)(cityCheck + 12) = jmpRel;
                cityCheck[16] = 0x90;
                VirtualProtect(cityCheck + 11, 6, oldProt, &oldProt);
                FlushInstructionCache(GetCurrentProcess(), cityCheck + 11, 6);
                OutputDebugStringA("[AionLookShop] Patched Sanctum/Pandaemonium restriction: Modify Appearance & Change Gender enabled everywhere.\n");
            }
        }

        s_shopHooksReady = true;
        s_qunaServerPacketObserver2 = &AionLookOnServerPacket;
        s_qunaOnBalanceUpdated      = &AionLookOnQunaBalanceUpdated;

        if (!buildTabsFn || !apparelFn || !otherFn || !findFn || !buyFn) {
            OutputDebugStringA("[AionLookShop] One or more core signatures not matched; shop bridge dormant.\n");
            __leave;
        }

        if (buildTabsFn[0x1F] == 0xE8 && buildTabsFn[0x126] == 0xE8 && buildTabsFn[0x144] == 0xE8 && otherFn[0xA1] == 0xE8) {
            s_fnClearTabMap   = (AionLookClearMapFn)(buildTabsFn + 0x1F + 5 + *(int32_t*)(buildTabsFn + 0x20));
            s_fnAllocTabNode  = (AionLookAllocNodeFn)(buildTabsFn + 0x126 + 5 + *(int32_t*)(buildTabsFn + 0x127));
            s_fnInsertTabNode = (AionLookInsertNodeFn)(buildTabsFn + 0x144 + 5 + *(int32_t*)(buildTabsFn + 0x145));
            s_fnVecPushBack   = (AionLookVecPushFn)(otherFn + 0xA1 + 5 + *(int32_t*)(otherFn + 0xA2));
        } else {
            OutputDebugStringA("[AionLookShop] Helper call offsets mismatch; shop bridge dormant.\n");
            __leave;
        }

        s_origBuildTabs     = (AionLookBuildTabsFn)buildTabsFn;
        s_origApparelSlot7  = (AionLookSlot7Fn)apparelFn;
        s_origOtherSlot7    = (AionLookSlot7Fn)otherFn;
        s_origFindGoods     = (AionLookFindGoodsFn)findFn;
        s_origNpPurchase    = (AionLookNpPurchaseFn)buyFn;
        s_origSwitchMainTab = (AionLookSwitchMainTabFn)mainTabFn;
        s_origUpdateMoney   = (AionLookUpdateMoneyFn)moneyFn;
        s_origOnTabSelected = (AionLookOnTabSelectedFn)tabSelFn;
        s_origOnWidgetEvent = (AionLookOnWidgetEventFn)evtFn;
        s_origDlgOnShow     = (AionLookDlgOnShowFn)dlgShowFn;
        s_origTopBarLayout  = (AionLookTopBarLayoutFn)topBarFn;
        s_origTile1SetItem  = (AionLookTileSetItemFn)tile1Fn;
        s_origTile2SetItem  = (AionLookTileSetItemFn)tile2Fn;
        s_origPopupSetItem  = (AionLookPopupSetItemFn)popupFn;
        s_origQunaPopupA    = (QunaChargePopupAFn)qunaPopupAFn;
        s_origQunaPopupB    = (QunaChargePopupBFn)qunaPopupBFn;

        LONG err = DetourTransactionBegin();
        if (err == NO_ERROR) {
            err = DetourUpdateThread(GetCurrentThread());
            if (err == NO_ERROR) err = DetourAttach(&(PVOID&)s_origBuildTabs,    HookAionLookBuildTabs);
            if (err == NO_ERROR) err = DetourAttach(&(PVOID&)s_origApparelSlot7, HookAionLookApparelSlot7);
            if (err == NO_ERROR) err = DetourAttach(&(PVOID&)s_origOtherSlot7,   HookAionLookOtherSlot7);
            if (err == NO_ERROR) err = DetourAttach(&(PVOID&)s_origFindGoods,    HookAionLookFindGoods);
            if (err == NO_ERROR) err = DetourAttach(&(PVOID&)s_origNpPurchase,   HookAionLookNpPurchase);
            if (err == NO_ERROR && s_origSwitchMainTab) err = DetourAttach(&(PVOID&)s_origSwitchMainTab, HookDlgAionLookSwitchMainTab);
            if (err == NO_ERROR && s_origUpdateMoney)   err = DetourAttach(&(PVOID&)s_origUpdateMoney,   HookDlgAionLookUpdateMoney);
            if (err == NO_ERROR && s_origOnTabSelected) err = DetourAttach(&(PVOID&)s_origOnTabSelected, HookAionLookOnTabSelected);
            if (err == NO_ERROR && s_origOnWidgetEvent) err = DetourAttach(&(PVOID&)s_origOnWidgetEvent, HookDlgAionLookOnWidgetEvent);
            if (err == NO_ERROR && s_origDlgOnShow)     err = DetourAttach(&(PVOID&)s_origDlgOnShow,     HookDlgAionLookOnShow);
            if (err == NO_ERROR && s_origTopBarLayout)  err = DetourAttach(&(PVOID&)s_origTopBarLayout,  HookDlgAionLookTopBarLayout);
            if (err == NO_ERROR && s_origTile1SetItem)  err = DetourAttach(&(PVOID&)s_origTile1SetItem,  HookAionLookTile1SetItem);
            if (err == NO_ERROR && s_origTile2SetItem)  err = DetourAttach(&(PVOID&)s_origTile2SetItem,  HookAionLookTile2SetItem);
            if (err == NO_ERROR && s_origPopupSetItem)  err = DetourAttach(&(PVOID&)s_origPopupSetItem,  HookAionLookPopupSetItem);
            if (err == NO_ERROR && s_origQunaPopupA)    err = DetourAttach(&(PVOID&)s_origQunaPopupA,    HookShowQunaChargePopupA);
            if (err == NO_ERROR && s_origQunaPopupB)    err = DetourAttach(&(PVOID&)s_origQunaPopupB,    HookShowQunaChargePopupB);
            if (err == NO_ERROR) err = DetourTransactionCommit();
            else DetourTransactionAbort();
        } else {
            s_shopHooksReady = false;
        }
        OutputDebugStringA(err == NO_ERROR ? "[AionLookShop] 5-tab DB shop + city unlock + live countdown + instant tab cleanup installed.\n"
                                           : "[AionLookShop] Detour installation failed.\n");
    } __finally {
        ReleaseSRWLockExclusive(&s_shopInitLock);
    }
}
#else
extern "C" void AionLookTickLiveCountdown() {}
static void InstallAionLookShopFix(HMODULE) {}
#endif
