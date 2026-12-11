#pragma once
// =========================================================================
//  Battle Royale Live Server->Client Item Stats/Level & Localized String Sync
// =========================================================================
//  Hooks CItemTable::GetItemDesc (0x2012A0) and StringTable::GetStringById
//  (0xA34F00) strictly when BrIsServerActive() is true:
//
//  1. Guarantees hovering/previewing ANY item BEFORE acquisition (Aion Look
//     Shop, ground loot, wardrobe, chat link) displays the exact GameServer
//     XML combat stats, bonus_attr1..12, level (1), and localized name
//     (name_en for -lang:ENG, name_pt for -lang:BRA).
//  2. Overrides NPC & title strings (including NPC 801743: "Battle Royale" /
//     "Lost Academy Group") purely in memory for Battle Royale.
//  3. Backs up original CItemDesc bytes before patching and restores 100% of
//     them on server switch (SM_ENTER_WORLD_CHECK) so GameForge & Remake
//     always render completely untouched native data.
//
//  Protocol:
//    S 0x1E3 (wire 0x273) SM_BR_TEMPLATE_SYNC
//    C 0x3E3 (wire 0x491) CM_BR_CLIENT_INFO   [C langCode: 0=ENG, 1=BRA]
//    C 0x3E4 (wire 0x49E) CM_BR_ITEM_QUERY    [H count][D itemId]...
//
//  Zero C++ exceptions (_HAS_EXCEPTIONS=0).
// =========================================================================

#if defined(_M_AMD64)

static constexpr WORD kBrTemplateSyncWire  = 0x273; // (0x1E3 + 0xC4) ^ 0xD4
static constexpr WORD kBrLobbyHudWire      = 0x27C; // (0x1E4 + 0xC4) ^ 0xD4
static constexpr WORD kBrClientInfoWire    = 0x491; // (0x3E3 + 0xC4) ^ 0x36
static constexpr WORD kBrItemQueryWire     = 0x49E; // (0x3E4 + 0xC4) ^ 0x36
static constexpr WORD kEnterWorldCheckWire = 0x123; // (0x133 + 0xC4) ^ 0xD4
static constexpr WORD kCharacterListWire   = 0x15F; // (0x0C7 + 0xC4) ^ 0xD4
static constexpr WORD kQuitResponseWire    = 0x1F1; // (0x061 + 0xC4) ^ 0xD4
static constexpr WORD kReconnectKeyWire    = 0x117; // (0x0FF + 0xC4) ^ 0xD4

static constexpr uint32_t kBrMaxSyncedItems   = 4096;
static constexpr uint32_t kBrMaxStringOvrs    = 8192;
static constexpr uint32_t kDpMaxStringOvrs    = 1024;
static constexpr uint32_t kBrMaxDescBackups   = 4096;
static constexpr uint32_t kBrMaxQueriedIds    = 4096;

struct BrSyncedBonusAttr {
    uint8_t  statId;
    uint16_t encodedVal;
};

struct BrSyncedItem {
    uint32_t itemId;
    uint32_t nameId;
    uint8_t  level;
    uint16_t minDamage;
    uint16_t maxDamage;
    uint16_t attackRange;
    uint16_t attackDelay;
    int16_t  hitAccuracy;
    int16_t  critical;
    int16_t  parry;
    int16_t  dodge;
    int16_t  magicalSkillBoost;
    int16_t  magicalSkillBoostResist;
    int16_t  magicalHitAccuracy;
    uint16_t criticalDamageBoost;
    uint16_t magicalCritical;
    uint16_t physicalCritical;
    uint16_t block;
    uint16_t physicalDefend;
    uint16_t magicalResist;
    uint8_t  damageReduce;
    uint8_t  bonusCount;
    BrSyncedBonusAttr bonus[12];
};

struct BrStringOverride {
    uint32_t stringId;
    wchar_t  text[160];
};

// Backup of the exact CItemDesc regions modified by BR so server switch restores 100% original client data
struct BrDescBackup {
    BYTE*    descPtr;
    uint8_t  origBonusTypes[12];   // +0x0B4..+0x0BF
    uint16_t origBonusVals[12];    // +0x0C0..+0x0D7
    uint8_t  origCombatBlock[36];  // +0x18C..+0x1AF
    uint8_t  origLevel;            // +0x1D4
    uint8_t  origDmgReduce;        // +0x1D5
    uint16_t origRestrict[32];     // +0x1FC..+0x23B
    bool     appliedSynced;        // true once full server XML stats applied
};

using BrGetItemDescFn   = BYTE* (__fastcall*)(void* pTable, const int* pItemId);
using BrGetStringByIdFn = const wchar_t* (__fastcall*)(void* pStringTable, uint32_t stringId);

static BrGetItemDescFn   s_origGetItemDesc   = nullptr;
static BrGetStringByIdFn s_origGetStringById = nullptr;
static SRWLOCK           s_brSyncInitLock    = SRWLOCK_INIT;
static SRWLOCK           s_brSyncDataLock    = SRWLOCK_INIT;
static bool              s_brSyncHooksReady  = false;
static volatile LONG     s_brClientInfoSent  = 0;
static volatile LONG     s_brLastPingMs      = 0;
static volatile LONG     s_brLastPingProbe   = 0;
static volatile LONG     s_templateSyncActive = 0; // Active across ALL 3 GameServers (GF, Remake & BR)
static volatile LONG     s_forceItemLv1       = 0; // Strictly Battle Royale ONLY (flags & 0x02)

// Open-addressed hash tables (power-of-two sizes, allocated once via VirtualAlloc)
static BrSyncedItem*     s_syncedItems   = nullptr; // size kBrMaxSyncedItems
static BrStringOverride* s_stringOvrs    = nullptr; // size kBrMaxStringOvrs (item/NPC template sync)
static BrStringOverride* s_dpStringOvrs  = nullptr; // size kDpMaxStringOvrs (Daeva Pass - isolated from template resets)
static BrDescBackup*     s_descBackups   = nullptr; // size kBrMaxDescBackups
static uint32_t*         s_queriedIds    = nullptr; // size kBrMaxQueriedIds
static volatile LONG     s_stringOvrCnt  = 0;
static volatile LONG     s_dpStringOvrCnt = 0;

static bool BrSyncEnsureTables() {
    if (s_syncedItems && s_stringOvrs && s_dpStringOvrs && s_descBackups && s_queriedIds) return true;
    if (!s_syncedItems) {
        s_syncedItems = (BrSyncedItem*)VirtualAlloc(
            nullptr, sizeof(BrSyncedItem) * kBrMaxSyncedItems,
            MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);
    }
    if (!s_stringOvrs) {
        s_stringOvrs = (BrStringOverride*)VirtualAlloc(
            nullptr, sizeof(BrStringOverride) * kBrMaxStringOvrs,
            MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);
    }
    if (!s_dpStringOvrs) {
        s_dpStringOvrs = (BrStringOverride*)VirtualAlloc(
            nullptr, sizeof(BrStringOverride) * kDpMaxStringOvrs,
            MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);
    }
    if (!s_descBackups) {
        s_descBackups = (BrDescBackup*)VirtualAlloc(
            nullptr, sizeof(BrDescBackup) * kBrMaxDescBackups,
            MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);
    }
    if (!s_queriedIds) {
        s_queriedIds = (uint32_t*)VirtualAlloc(
            nullptr, sizeof(uint32_t) * kBrMaxQueriedIds,
            MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);
    }
    return s_syncedItems && s_stringOvrs && s_dpStringOvrs && s_descBackups && s_queriedIds;
}

static inline uint32_t BrHashU32(uint32_t x) {
    x ^= x >> 16;
    x *= 0x7FEB352Du;
    x ^= x >> 15;
    x *= 0x846CA68Bu;
    x ^= x >> 16;
    return x;
}

static inline uint32_t BrHashPtr(const void* p) {
    uint64_t v = (uint64_t)(uintptr_t)p;
    v ^= v >> 33;
    v *= 0xFF51AFD7ED558CCDULL;
    v ^= v >> 33;
    return (uint32_t)v;
}

// Caller holds s_brSyncDataLock (exclusive) — dedicated Daeva Pass override table (immune to SM_BR_TEMPLATE_SYNC flags&0x01 reset)
static void DpPutStringOverrideWLocked(uint32_t stringId, const wchar_t* wstr) {
    if (!s_dpStringOvrs || stringId == 0 || !wstr || wstr[0] == 0) return;
    uint32_t mask = kDpMaxStringOvrs - 1;
    uint32_t idx = BrHashU32(stringId) & mask;
    for (uint32_t probe = 0; probe < 128; ++probe) {
        BrStringOverride& slot = s_dpStringOvrs[(idx + probe) & mask];
        if (slot.stringId == 0 || slot.stringId == stringId) {
            bool isNew = (slot.stringId == 0);
            wcsncpy_s(slot.text, 160, wstr, 159);
            slot.text[159] = L'\0';
            slot.stringId = stringId;
            if (isNew) InterlockedIncrement(&s_dpStringOvrCnt);
            return;
        }
    }
}

static void DpClearStringOverridesLocked() {
    if (s_dpStringOvrs) memset(s_dpStringOvrs, 0, sizeof(BrStringOverride) * kDpMaxStringOvrs);
    InterlockedExchange(&s_dpStringOvrCnt, 0);
}

// Caller holds s_brSyncDataLock (shared)
static const wchar_t* DpFindStringOverrideLocked(uint32_t stringId) {
    if (!s_dpStringOvrs || stringId == 0) return nullptr;
    uint32_t mask = kDpMaxStringOvrs - 1;
    uint32_t idx = BrHashU32(stringId) & mask;
    for (uint32_t probe = 0; probe < 128; ++probe) {
        const BrStringOverride& slot = s_dpStringOvrs[(idx + probe) & mask];
        if (slot.stringId == 0) return nullptr;
        if (slot.stringId == stringId) return slot.text;
    }
    return nullptr;
}

// Caller holds s_brSyncDataLock (exclusive)
static void BrPutStringOverrideWLocked(uint32_t stringId, const wchar_t* wstr) {
    if (!s_stringOvrs || stringId == 0 || !wstr || wstr[0] == 0) return;
    uint32_t mask = kBrMaxStringOvrs - 1;
    uint32_t idx = BrHashU32(stringId) & mask;
    for (uint32_t probe = 0; probe < 128; ++probe) {
        BrStringOverride& slot = s_stringOvrs[(idx + probe) & mask];
        if (slot.stringId == 0 || slot.stringId == stringId) {
            bool isNew = (slot.stringId == 0);
            wcsncpy_s(slot.text, 160, wstr, 159);
            slot.text[159] = L'\0';
            slot.stringId = stringId;
            if (isNew) InterlockedIncrement(&s_stringOvrCnt);
            return;
        }
    }
}

// Caller holds s_brSyncDataLock (exclusive)
static void BrPutStringOverrideLocked(uint32_t stringId, const char* utf8, size_t utf8Len) {
    if (!s_stringOvrs || stringId == 0 || !utf8 || utf8Len == 0) return;
    uint32_t mask = kBrMaxStringOvrs - 1;
    uint32_t idx = BrHashU32(stringId) & mask;
    for (uint32_t probe = 0; probe < 128; ++probe) {
        BrStringOverride& slot = s_stringOvrs[(idx + probe) & mask];
        if (slot.stringId == 0 || slot.stringId == stringId) {
            bool isNew = (slot.stringId == 0);
            int wlen = MultiByteToWideChar(CP_UTF8, 0, utf8, (int)utf8Len, slot.text, 159);
            if (wlen <= 0) return;
            slot.text[wlen] = L'\0';
            slot.stringId = stringId;
            if (isNew) InterlockedIncrement(&s_stringOvrCnt);
            return;
        }
    }
}

// Caller holds s_brSyncDataLock (shared)
static const wchar_t* BrFindStringOverrideLocked(uint32_t stringId) {
    if (!s_stringOvrs || stringId == 0) return nullptr;
    uint32_t mask = kBrMaxStringOvrs - 1;
    uint32_t idx = BrHashU32(stringId) & mask;
    for (uint32_t probe = 0; probe < 128; ++probe) {
        const BrStringOverride& slot = s_stringOvrs[(idx + probe) & mask];
        if (slot.stringId == 0) return nullptr;
        if (slot.stringId == stringId) return slot.text;
    }
    return nullptr;
}

// Caller holds s_brSyncDataLock (exclusive)
static void BrPutSyncedItemLocked(const BrSyncedItem& it) {
    if (!s_syncedItems || it.itemId == 0) return;
    uint32_t mask = kBrMaxSyncedItems - 1;
    uint32_t idx = BrHashU32(it.itemId) & mask;
    for (uint32_t probe = 0; probe < 128; ++probe) {
        BrSyncedItem& slot = s_syncedItems[(idx + probe) & mask];
        if (slot.itemId == 0 || slot.itemId == it.itemId) {
            slot = it;
            return;
        }
    }
}

// Caller holds s_brSyncDataLock (shared or exclusive)
static const BrSyncedItem* BrFindSyncedItemLocked(uint32_t itemId) {
    if (!s_syncedItems || itemId == 0) return nullptr;
    uint32_t mask = kBrMaxSyncedItems - 1;
    uint32_t idx = BrHashU32(itemId) & mask;
    for (uint32_t probe = 0; probe < 128; ++probe) {
        const BrSyncedItem& slot = s_syncedItems[(idx + probe) & mask];
        if (slot.itemId == 0) return nullptr;
        if (slot.itemId == itemId) return &slot;
    }
    return nullptr;
}

// Caller holds s_brSyncDataLock (exclusive)
static BrDescBackup* BrEnsureDescBackupLocked(BYTE* descPtr) {
    if (!s_descBackups || !descPtr) return nullptr;
    uint32_t mask = kBrMaxDescBackups - 1;
    uint32_t idx = BrHashPtr(descPtr) & mask;
    for (uint32_t probe = 0; probe < 128; ++probe) {
        BrDescBackup& slot = s_descBackups[(idx + probe) & mask];
        if (slot.descPtr == descPtr) return &slot;
        if (slot.descPtr == nullptr) {
            slot.descPtr = descPtr;
            memcpy(slot.origBonusTypes,  descPtr + 0x0B4, 12);
            memcpy(slot.origBonusVals,   descPtr + 0x0C0, 24);
            memcpy(slot.origCombatBlock, descPtr + 0x18C, 36);
            slot.origLevel     = descPtr[0x1D4];
            slot.origDmgReduce = descPtr[0x1D5];
            memcpy(slot.origRestrict,    descPtr + 0x1FC, 64);
            slot.appliedSynced = false;
            return &slot;
        }
    }
    return nullptr;
}

// Caller holds s_brSyncDataLock (exclusive)
static bool BrMarkQueriedLocked(uint32_t itemId) {
    if (!s_queriedIds || itemId == 0) return false;
    uint32_t mask = kBrMaxQueriedIds - 1;
    uint32_t idx = BrHashU32(itemId) & mask;
    for (uint32_t probe = 0; probe < 128; ++probe) {
        uint32_t& slot = s_queriedIds[(idx + probe) & mask];
        if (slot == itemId) return false; // already queried
        if (slot == 0) {
            slot = itemId;
            return true;
        }
    }
    return false;
}

static void BrApplyStatsToDesc(BYTE* desc, const BrSyncedItem* synced) {
    if (!desc) return;
    const bool forceLv1 = InterlockedCompareExchange(&s_forceItemLv1, 0, 0) != 0;
    if (forceLv1) {
        // Strictly Battle Royale: enforce Level 1 in tooltips & equip checks
        if (desc[0x1D4] > 1) desc[0x1D4] = 1;
        uint16_t* restr = (uint16_t*)(desc + 0x1FC);
        for (int i = 0; i < 32; ++i) {
            if (restr[i] > 1 && restr[i] <= 100) restr[i] = 1;
        }
    }

    if (!synced) return;

    if (forceLv1 || synced->level > 0) {
        desc[0x1D4] = forceLv1 ? 1 : synced->level;
    }
    *(uint16_t*)(desc + 0x18C) = synced->minDamage;
    *(uint16_t*)(desc + 0x18E) = synced->maxDamage;
    *(uint16_t*)(desc + 0x190) = synced->attackRange;
    *(uint16_t*)(desc + 0x192) = synced->attackDelay;
    *(int16_t*) (desc + 0x196) = synced->hitAccuracy;
    *(int16_t*) (desc + 0x198) = synced->critical;
    *(int16_t*) (desc + 0x19A) = synced->parry;
    *(int16_t*) (desc + 0x19C) = synced->dodge;
    *(int16_t*) (desc + 0x19E) = synced->magicalSkillBoost;
    *(int16_t*) (desc + 0x1A0) = synced->magicalSkillBoostResist;
    *(int16_t*) (desc + 0x1A2) = synced->magicalHitAccuracy;
    *(uint16_t*)(desc + 0x1A4) = synced->criticalDamageBoost;
    *(uint16_t*)(desc + 0x1A6) = synced->magicalCritical;
    *(uint16_t*)(desc + 0x1A8) = synced->physicalCritical;
    *(uint16_t*)(desc + 0x1AA) = synced->block;
    *(uint16_t*)(desc + 0x1AC) = synced->physicalDefend;
    *(uint16_t*)(desc + 0x1AE) = synced->magicalResist;
    desc[0x1D5]                = synced->damageReduce;

    // Overwrite bonus_attr1..12 cleanly with server XML bonus modifiers
    memset(desc + 0x0B4, 0, 12);
    memset(desc + 0x0C0, 0, 24);
    const uint8_t bc = synced->bonusCount <= 12 ? synced->bonusCount : 12;
    for (uint8_t i = 0; i < bc; ++i) {
        desc[0x0B4 + i]                 = synced->bonus[i].statId;
        *(uint16_t*)(desc + 0x0C0 + i*2) = synced->bonus[i].encodedVal;
    }
}

static void BrRestoreAllDescBackups() {
    AcquireSRWLockExclusive(&s_brSyncDataLock);
    __try {
        if (s_descBackups) {
            for (uint32_t i = 0; i < kBrMaxDescBackups; ++i) {
                BrDescBackup& b = s_descBackups[i];
                if (b.descPtr) {
                    memcpy(b.descPtr + 0x0B4, b.origBonusTypes,  12);
                    memcpy(b.descPtr + 0x0C0, b.origBonusVals,   24);
                    memcpy(b.descPtr + 0x18C, b.origCombatBlock, 36);
                    b.descPtr[0x1D4] = b.origLevel;
                    b.descPtr[0x1D5] = b.origDmgReduce;
                    memcpy(b.descPtr + 0x1FC, b.origRestrict,    64);
                    b.descPtr = nullptr;
                    b.appliedSynced = false;
                }
            }
        }
        if (s_syncedItems)  memset(s_syncedItems,  0, sizeof(BrSyncedItem) * kBrMaxSyncedItems);
        if (s_stringOvrs)   memset(s_stringOvrs,   0, sizeof(BrStringOverride) * kBrMaxStringOvrs);
        if (s_dpStringOvrs) memset(s_dpStringOvrs, 0, sizeof(BrStringOverride) * kDpMaxStringOvrs);
        if (s_queriedIds)   memset(s_queriedIds,   0, sizeof(uint32_t) * kBrMaxQueriedIds);
        InterlockedExchange(&s_stringOvrCnt, 0);
        InterlockedExchange(&s_dpStringOvrCnt, 0);
        InterlockedExchange(&s_brClientInfoSent, 0);
        InterlockedExchange(&s_templateSyncActive, 0);
        InterlockedExchange(&s_forceItemLv1, 0);
    } __except (EXCEPTION_EXECUTE_HANDLER) {
    }
    ReleaseSRWLockExclusive(&s_brSyncDataLock);
}

static void BrSendClientInfoPacket(uint32_t pingTick = 0) {
    void* conn = InterlockedCompareExchangePointer(&s_chargeConnection, nullptr, nullptr);
    if (!s_chargeSend || !conn) return;
    __try {
        BYTE pkt[12];
        *(WORD*)(pkt + 0)     = sizeof(pkt);
        *(WORD*)(pkt + 2)     = kBrClientInfoWire;
        pkt[4]                = kChargeStaticByte;
        *(WORD*)(pkt + 5)     = (WORD)~kBrClientInfoWire;
        pkt[7]                = BrIsClientLanguagePtBr() ? 1 : 0; // 0=ENG, 1=BRA
        *(uint32_t*)(pkt + 8) = pingTick;
        s_chargeSend(conn, pkt, sizeof(pkt));
    } __except (EXCEPTION_EXECUTE_HANDLER) {
    }
}

static bool BrHandleLobbyHudPacket(const BYTE* p, const BYTE* end) {
    // Layout: [C inLobby][C lang][C brFlags][D echoedTick][H online][C queuedIdx][C count] + count * [H cur][H tgt][C status]
    if (p + 11 > end) return true;
    const bool     inLobby    = p[0] != 0;
    const bool     isPtBr     = p[1] != 0;
    const uint8_t  brFlags    = p[2];
    const uint32_t echoedTick = *(const uint32_t*)(p + 3);
    const int      onlineCnt  = (int)*(const uint16_t*)(p + 7);
    const int      queuedIdx  = (int)p[9];
    const int      modeCount  = (int)p[10];
    p += 11;

    BrApplyServerCapabilities(brFlags);
    BrOnServerActivated();
    BrApplyChatInputLock((brFlags & 0x04) != 0);

    DWORD now = GetTickCount();
    int pingMs = (int)InterlockedCompareExchange(&s_brLastPingMs, 0, 0);
    if (echoedTick != 0) {
        DWORD diff = now - echoedTick;
        if (diff <= 5000) {
            int measured = (int)diff;
            if (measured < 1) measured = 1;
            if (measured > 999) measured = 999;
            pingMs = (pingMs > 0) ? ((pingMs * 2 + measured) / 3) : measured;
            InterlockedExchange(&s_brLastPingMs, (LONG)pingMs);
        }
    }

    int counts[4]   = { 0, 0, 0, 0 };
    int targets[4]  = { 0, 0, 0, 0 };
    int statuses[4] = { 0, 0, 0, 0 };
    int n = modeCount < 4 ? modeCount : 4;
    for (int i = 0; i < n; ++i) {
        if (p + 5 > end) break;
        counts[i]   = (int)*(const uint16_t*)(p + 0);
        targets[i]  = (int)*(const uint16_t*)(p + 2);
        statuses[i] = (int)p[4];
        p += 5;
    }

    BrHudUpdateLobbyState(inLobby, isPtBr, onlineCnt, pingMs, queuedIdx, counts, targets, statuses);

    // Send a silent RTT ping probe every ~3s while in lobby so Ping (ms) stays live with 0 chat spam
    if (inLobby) {
        DWORD prevProbe = (DWORD)InterlockedCompareExchange(&s_brLastPingProbe, 0, 0);
        if (prevProbe == 0 || (now - prevProbe) >= 3000) {
            InterlockedExchange(&s_brLastPingProbe, (LONG)now);
            BrSendClientInfoPacket(now != 0 ? now : 1u);
        }
    }
    return true;
}

static void BrSendSingleItemQuery(uint32_t itemId) {
    if (InterlockedCompareExchange(&s_templateSyncActive, 0, 0) == 0) return;
    void* conn = InterlockedCompareExchangePointer(&s_chargeConnection, nullptr, nullptr);
    if (!s_chargeSend || !conn || itemId == 0) return;
    __try {
        BYTE pkt[13];
        *(WORD*)(pkt + 0)     = sizeof(pkt);
        *(WORD*)(pkt + 2)     = kBrItemQueryWire;
        pkt[4]                = kChargeStaticByte;
        *(WORD*)(pkt + 5)     = (WORD)~kBrItemQueryWire;
        *(uint16_t*)(pkt + 7) = 1;
        *(uint32_t*)(pkt + 9) = itemId;
        s_chargeSend(conn, pkt, sizeof(pkt));
    } __except (EXCEPTION_EXECUTE_HANDLER) {
    }
}

// Forward declaration for full BR session reset on SM_ENTER_WORLD_CHECK
static void BrResetServerSession();

static bool BrTemplateSyncOnServerPacket(const BYTE* body, int length) {
    if (!body || length < 5) return false;
    const WORD wire = *(const WORD*)body;
    if (*(const WORD*)(body + 3) != (WORD)~wire) return false;

    // Any server switch, enter world, or return to Character Select/Login resets template sync active state
    // so CItemTable::GetItemDesc on the Character Select screen NEVER sends CM_BR_ITEM_QUERY in State.AUTHED!
    if (wire == kEnterWorldCheckWire || wire == kCharacterListWire || wire == kQuitResponseWire || wire == kReconnectKeyWire) {
        if (wire == kQuitResponseWire || wire == kReconnectKeyWire) {
            InterlockedExchangePointer(&s_chargeConnection, nullptr);
        }
        InterlockedExchange(&s_brLastPingMs, 0);
        InterlockedExchange(&s_brLastPingProbe, 0);
        BrResetServerSession();
        return false; // NEVER consume native server lifecycle packets!
    }

    if (wire == kBrLobbyHudWire) {
        return BrHandleLobbyHudPacket(body + 5, body + length);
    }

    if (wire != kBrTemplateSyncWire) return false;

    // Unified template & L10n sync works across ALL 3 GameServers (GameForge, Remake & BR).
    // Only BR sets bit 0x02 (forceLv1); GF & Remake keep authentic XML item levels & restrictions!
    InterlockedExchange(&s_templateSyncActive, 1);
    if (InterlockedCompareExchange(&s_brClientInfoSent, 1, 0) == 0) {
        DWORD now = GetTickCount();
        InterlockedExchange(&s_brLastPingProbe, (LONG)now);
        BrSendClientInfoPacket(now != 0 ? now : 1u);
    }

    if (length < 5 + 3) return true;
    const BYTE* p = body + 5;
    const BYTE* end = body + length;

    const uint8_t  flags     = p[0];
    const uint16_t itemCount = *(const uint16_t*)(p + 1);
    p += 3;

    if (flags & 0x02) {
        InterlockedExchange(&s_forceItemLv1, 1);
    }

    if (flags & 0x01) {
        // Reset cached synced items/strings on language switch without deactivating BR
        AcquireSRWLockExclusive(&s_brSyncDataLock);
        if (s_syncedItems) memset(s_syncedItems, 0, sizeof(BrSyncedItem) * kBrMaxSyncedItems);
        if (s_stringOvrs)  memset(s_stringOvrs,  0, sizeof(BrStringOverride) * kBrMaxStringOvrs);
        if (s_queriedIds)  memset(s_queriedIds,  0, sizeof(uint32_t) * kBrMaxQueriedIds);
        if (s_descBackups) {
            for (uint32_t i = 0; i < kBrMaxDescBackups; ++i) {
                s_descBackups[i].appliedSynced = false;
            }
        }
        InterlockedExchange(&s_stringOvrCnt, 0);
        ReleaseSRWLockExclusive(&s_brSyncDataLock);
    }

    AcquireSRWLockExclusive(&s_brSyncDataLock);
    __try {
        if (!BrSyncEnsureTables()) __leave;

        for (uint16_t i = 0; i < itemCount; ++i) {
            // Fixed header per item: 4+4+1 + 17*2 + 1 + 1 = 45 bytes
            if (p + 45 > end) break;
            BrSyncedItem it;
            memset(&it, 0, sizeof(it));
            it.itemId                  = *(const uint32_t*)(p + 0);
            it.nameId                  = *(const uint32_t*)(p + 4);
            it.level                   = p[8];
            it.minDamage               = *(const uint16_t*)(p + 9);
            it.maxDamage               = *(const uint16_t*)(p + 11);
            it.attackRange             = *(const uint16_t*)(p + 13);
            it.attackDelay             = *(const uint16_t*)(p + 15);
            it.hitAccuracy             = *(const int16_t*) (p + 17);
            it.critical                = *(const int16_t*) (p + 19);
            it.parry                   = *(const int16_t*) (p + 21);
            it.dodge                   = *(const int16_t*) (p + 23);
            it.magicalSkillBoost       = *(const int16_t*) (p + 25);
            it.magicalSkillBoostResist = *(const int16_t*) (p + 27);
            it.magicalHitAccuracy      = *(const int16_t*) (p + 29);
            it.criticalDamageBoost     = *(const uint16_t*)(p + 31);
            it.magicalCritical         = *(const uint16_t*)(p + 33);
            it.physicalCritical        = *(const uint16_t*)(p + 35);
            it.block                   = *(const uint16_t*)(p + 37);
            it.physicalDefend          = *(const uint16_t*)(p + 39);
            it.magicalResist           = *(const uint16_t*)(p + 41);
            it.damageReduce            = p[43];
            it.bonusCount              = p[44];
            p += 45;

            uint8_t bc = it.bonusCount;
            if (p + (size_t)bc * 3 > end) break;
            if (bc > 12) it.bonusCount = 12;
            for (uint8_t b = 0; b < bc; ++b) {
                uint8_t  sid  = p[0];
                uint16_t eval = *(const uint16_t*)(p + 1);
                p += 3;
                if (b < 12) {
                    it.bonus[b].statId     = sid;
                    it.bonus[b].encodedVal = eval;
                }
            }

            if (p + 2 > end) break;
            uint16_t nameLen = *(const uint16_t*)p;
            p += 2;
            if (p + nameLen > end) break;
            if (nameLen > 0 && it.nameId > 0) {
                BrPutStringOverrideLocked(it.nameId, (const char*)p, nameLen);
            }
            p += nameLen;

            BrPutSyncedItemLocked(it);
            // If this CItemDesc was already seen earlier, mark its backup dirty so next GetItemDesc re-applies
            if (s_descBackups) {
                for (uint32_t k = 0; k < kBrMaxDescBackups; ++k) {
                    if (s_descBackups[k].descPtr && *(uint32_t*)(s_descBackups[k].descPtr) == it.itemId) {
                        BrApplyStatsToDesc(s_descBackups[k].descPtr, &it);
                        s_descBackups[k].appliedSynced = true;
                        break;
                    }
                }
            }
        }

        if (p + 2 <= end) {
            uint16_t strCount = *(const uint16_t*)p;
            p += 2;
            for (uint16_t i = 0; i < strCount; ++i) {
                if (p + 6 > end) break;
                uint32_t sid  = *(const uint32_t*)(p + 0);
                uint16_t slen = *(const uint16_t*)(p + 4);
                p += 6;
                if (p + slen > end) break;
                if (slen > 0 && sid > 0) {
                    BrPutStringOverrideLocked(sid, (const char*)p, slen);
                }
                p += slen;
            }
        }
    } __except (EXCEPTION_EXECUTE_HANDLER) {
    }
    ReleaseSRWLockExclusive(&s_brSyncDataLock);
    return true; // Consumed custom BR packet
}

static BYTE* __fastcall HookBrGetItemDesc(void* pTable, const int* pItemId) {
    BYTE* desc = s_origGetItemDesc ? s_origGetItemDesc(pTable, pItemId) : nullptr;
    if (!desc || !pItemId || InterlockedCompareExchange(&s_templateSyncActive, 0, 0) == 0) return desc;

    const uint32_t itemId = (uint32_t)(*pItemId);
    if (itemId < 100000000u || itemId > 299999999u) return desc;

    bool needQuery = false;
    AcquireSRWLockExclusive(&s_brSyncDataLock);
    __try {
        if (BrSyncEnsureTables()) {
            BrDescBackup* bkp = BrEnsureDescBackupLocked(desc);
            const BrSyncedItem* synced = BrFindSyncedItemLocked(itemId);
            if (synced) {
                if (!bkp || !bkp->appliedSynced) {
                    BrApplyStatsToDesc(desc, synced);
                    if (bkp) bkp->appliedSynced = true;
                }
            } else {
                // On BR immediately force Level 1 display while querying authoritative XML stats; on GF/Remake query L10n & stats
                if (InterlockedCompareExchange(&s_forceItemLv1, 0, 0) != 0) {
                    BrApplyStatsToDesc(desc, nullptr);
                }
                if (BrMarkQueriedLocked(itemId)) {
                    needQuery = true;
                }
            }
        }
    } __except (EXCEPTION_EXECUTE_HANDLER) {
    }
    ReleaseSRWLockExclusive(&s_brSyncDataLock);

    if (needQuery) {
        BrSendSingleItemQuery(itemId);
    }
    return desc;
}

static const wchar_t* __fastcall HookBrGetStringById(void* pStringTable, uint32_t stringId) {
    if (stringId != 0 &&
        (InterlockedCompareExchange(&s_dpStringOvrCnt, 0, 0) > 0 ||
         InterlockedCompareExchange(&s_stringOvrCnt, 0, 0) > 0)) {
        const wchar_t* ovr = nullptr;
        AcquireSRWLockShared(&s_brSyncDataLock);
        __try {
            ovr = DpFindStringOverrideLocked(stringId);
            if (!ovr) ovr = BrFindStringOverrideLocked(stringId);
        } __except (EXCEPTION_EXECUTE_HANDLER) {
            ovr = nullptr;
        }
        ReleaseSRWLockShared(&s_brSyncDataLock);
        if (ovr) return ovr;
    }
    return s_origGetStringById ? s_origGetStringById(pStringTable, stringId) : L"";
}

// Find all matching caller sites of CItemTable::GetItemDesc and ensure they all resolve to the same target
static BYTE* BrFindGetItemDescTarget(BYTE* base, PIMAGE_NT_HEADERS nt) {
    // 0x318251: mov dword ptr [rbp+0x108], 0xB; call GetDataMgr; lea rdx,[rbp+0x108]; lea rcx,[rax+0x10];
    //           call GetTable; lea rdx,[rsp+0x50]; mov [rsp+0x50],ebx; mov rcx,[rax]; call GetItemDesc
    static const BYTE pat[] = {
        0xC7, 0x85, 0x08, 0x01, 0x00, 0x00, 0x0B, 0x00, 0x00, 0x00,
        0xE8, 0x00, 0x00, 0x00, 0x00,
        0x48, 0x8D, 0x95, 0x08, 0x01, 0x00, 0x00,
        0x48, 0x8D, 0x48, 0x10,
        0xE8, 0x00, 0x00, 0x00, 0x00,
        0x48, 0x8D, 0x54, 0x24, 0x50,
        0x89, 0x5C, 0x24, 0x50,
        0x48, 0x8B, 0x08,
        0xE8, 0x00, 0x00, 0x00, 0x00
    };
    static const char mask[] =
        "xxxxxxxxxx"
        "x????"
        "xxxxxxx"
        "xxxx"
        "x????"
        "xxxxx"
        "xxxx"
        "xxx"
        "x????";
    static_assert(sizeof(mask) - 1 == sizeof(pat), "GetItemDesc caller mask");

    BYTE* resolved = nullptr;
    PIMAGE_SECTION_HEADER sec = IMAGE_FIRST_SECTION(nt);
    for (WORD i = 0; i < nt->FileHeader.NumberOfSections; ++i, ++sec) {
        if (!(sec->Characteristics & IMAGE_SCN_MEM_EXECUTE)) continue;
        const DWORD start = sec->VirtualAddress;
        const DWORD len   = sec->Misc.VirtualSize;
        if (start >= nt->OptionalHeader.SizeOfImage || len > nt->OptionalHeader.SizeOfImage - start || len < sizeof(pat)) continue;
        for (size_t off = 0; off <= len - sizeof(pat); ++off) {
            BYTE* c = base + start + off;
            if (c[0] != pat[0]) continue;
            size_t j = 1;
            for (; j < sizeof(pat); ++j) {
                if (mask[j] != '?' && c[j] != pat[j]) break;
            }
            if (j == sizeof(pat)) {
                int32_t rel = *(int32_t*)(c + 44);
                BYTE* tgt = c + 48 + rel;
                if (!resolved) resolved = tgt;
                else if (resolved != tgt) return nullptr; // Conflicting targets -> abort safely
            }
        }
    }
    return resolved;
}

static void InstallBrTemplateSync(HMODULE hGame) {
    if (!hGame) return;
    if (!TryAcquireSRWLockExclusive(&s_brSyncInitLock)) return;
    __try {
        if (s_brSyncHooksReady) __leave;
        BYTE* base = (BYTE*)hGame;
        auto dos = (PIMAGE_DOS_HEADER)base;
        if (dos->e_magic != IMAGE_DOS_SIGNATURE || dos->e_lfanew <= 0 || dos->e_lfanew > 0x10000000) __leave;
        auto nt = (PIMAGE_NT_HEADERS)(base + dos->e_lfanew);
        if (nt->Signature != IMAGE_NT_SIGNATURE || nt->FileHeader.Machine != IMAGE_FILE_MACHINE_AMD64) __leave;

        // 1. Resolve CItemTable::GetItemDesc (0x2012A0)
        BYTE* fnGetItemDesc = BrFindGetItemDescTarget(base, nt);

        // 2. Locate StringTable::GetStringById (0xA34F00) — unique_hits == 1
        static const BYTE kStrPat[] = {
            0x89, 0x54, 0x24, 0x10,
            0x48, 0x83, 0xEC, 0x28,
            0x85, 0xD2,
            0x75, 0x0C,
            0x48, 0x8D, 0x05, 0x00, 0x00, 0x00, 0x00,
            0x48, 0x83, 0xC4, 0x28,
            0xC3,
            0x48, 0x8D, 0x54, 0x24, 0x38,
            0xE8, 0x00, 0x00, 0x00, 0x00
        };
        static const char kStrMask[] = "xxxxxxxxxxxxxxx????xxxxxxxxxxx????";
        static_assert(sizeof(kStrMask) - 1 == sizeof(kStrPat), "GetStringById mask");
        BYTE* fnGetStringById = QunaFindUnique(base, nt, kStrPat, kStrMask, sizeof(kStrPat));

        s_brSyncHooksReady = true;
        s_qunaServerPacketObserver3 = BrTemplateSyncOnServerPacket;

        if (fnGetItemDesc || fnGetStringById) {
            LONG err = DetourTransactionBegin();
            if (err == NO_ERROR) {
                err = DetourUpdateThread(GetCurrentThread());
                if (err == NO_ERROR && fnGetItemDesc) {
                    s_origGetItemDesc = (BrGetItemDescFn)fnGetItemDesc;
                    err = DetourAttach(&(PVOID&)s_origGetItemDesc, HookBrGetItemDesc);
                }
                if (err == NO_ERROR && fnGetStringById) {
                    s_origGetStringById = (BrGetStringByIdFn)fnGetStringById;
                    err = DetourAttach(&(PVOID&)s_origGetStringById, HookBrGetStringById);
                }
                if (err == NO_ERROR) err = DetourTransactionCommit();
                else DetourTransactionAbort();
            } else {
                s_brSyncHooksReady = false;
            }
        }
        OutputDebugStringA("[BR-Sync] CItemDesc + StringTable live sync hooks installed.\n");
    } __finally {
        ReleaseSRWLockExclusive(&s_brSyncInitLock);
    }
}

#else
static void BrRestoreAllDescBackups() {}
static void BrSendClientInfoPacket() {}
static void InstallBrTemplateSync(HMODULE) {}
#endif
