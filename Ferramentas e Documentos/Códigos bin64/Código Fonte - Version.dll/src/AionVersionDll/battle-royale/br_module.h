#pragma once
// =========================================================================
//  Unified Multi-Server & Battle Royale Coordinator (version.dll)
// =========================================================================
//  Centralizes ALL shared 3-server enhancements (Global UI cleanup, FreeFly,
//  Unified 5-Tab DB Aion Look Shop, L10n Template Sync, DB Daeva Pass Sync,
//  Global Packet Suppression) AND strictly BR-isolated features (22-feature
//  BR HUD cleanup, Chat lock, Follow lock, BR Packet Suppression, Lv1 item
//  override, BR Lobby HUD, and hiding Bard class_14 on GSID == 3).
// =========================================================================

#include <stdint.h>
#include <windows.h>

// Client launch language detection (-lang:BRA vs -lang:ENG)
static bool BrIsClientLanguagePtBr() {
    static int s_cached = -1;
    if (s_cached >= 0) return s_cached == 1;
    const wchar_t* cmd = GetCommandLineW();
    if (cmd) {
        for (const wchar_t* p = cmd; *p; ++p) {
            if ((p[0] == L'-' || p[0] == L'/') &&
                (p[1] == L'l' || p[1] == L'L') &&
                (p[2] == L'a' || p[2] == L'A') &&
                (p[3] == L'n' || p[3] == L'N') &&
                (p[4] == L'g' || p[4] == L'G') &&
                p[5] == L':') {
                const wchar_t* v = p + 6;
                if ((v[0] == L'B' || v[0] == L'b') &&
                    (v[1] == L'R' || v[1] == L'r') &&
                    (v[2] == L'A' || v[2] == L'a')) {
                    s_cached = 1;
                    return true;
                }
                if ((v[0] == L'E' || v[0] == L'e') &&
                    (v[1] == L'N' || v[1] == L'n')) {
                    s_cached = 0;
                    return false;
                }
            }
        }
    }
    s_cached = 0; // Default ENG
    return false;
}

// Global Battle Royale active flag (0 = GameForge / Remake / Login, 1 = Battle Royale GS)
static volatile LONG s_brServerActive = 0;
static volatile LONG s_brCapabilityFlags = 0;

static inline bool BrIsServerActive() {
    return InterlockedCompareExchange(&s_brServerActive, 0, 0) != 0;
}

// Cross-TU hooks into battle-royale/hud/battleroyale_hud.h (compiled in shader_fix.cpp)
extern void BrHudSetServerActive(bool active);
extern void BrHudUpdateLobbyState(
    bool inLobby, bool isPtBr, int onlinePlayers, int pingMs, int queuedModeIdx,
    const int* counts, const int* targets, const int* statuses);
extern void BrHudClearLobbyState();

static inline void BrSetServerActive(bool active) {
    InterlockedExchange(&s_brServerActive, active ? 1 : 0);
    BrHudSetServerActive(active);
}

// Forward declarations for session lifecycle callbacks
static void BrOnServerActivated();
static void BrResetServerSession();

// Submodules in clean dependency order
#include "restrictions/br_restrictions_fix.h"
#include "restrictions/br_packet_suppress.h"
#include "hud/aion_today_fix.h"
#include "hud/br_ui_cleanup.h"
#include "sync/br_template_sync.h"
#include "sync/daevapass_sync.h"
#include "shop/aionlook_shop_fix.h"

static void BrOnServerActivated() {
    bool wasActive = BrIsServerActive();
    BrSetServerActive(true);
    if (!wasActive) {
        BrApplyUiCleanupNow();
    }
}

static void BrResetServerSession() {
    BrSetServerActive(false);
    BrApplyServerCapabilities(0);
    BrRestoreAllDescBackups();
#if defined(_M_AMD64)
    AcquireSRWLockExclusive(&s_brSyncDataLock);
    DpClearActionTextOverridesLocked();
    ReleaseSRWLockExclusive(&s_brSyncDataLock);
#endif
    BrRestoreUiCleanupNow();
    BrHudClearLobbyState();
#if defined(_M_AMD64)
    InterlockedExchange(&s_shopActive, 0);
#endif
}

static void OnGameServerIdChanged(int gsid) {
    // Update Bard (class_14) visibility on Character Creation screen immediately upon SM_VERSION_CHECK!
    HarpUpdateBardVisibility();
    if (gsid != 3) {
        BrSetServerActive(false);
        BrHudClearLobbyState();
    }
}

static void InstallBattleRoyaleModules(HMODULE hGame) {
    if (!hGame) return;
#if defined(_M_AMD64)
    s_onGameServerIdDetected = &OnGameServerIdChanged;
#endif
    InstallAionTodayFix(hGame);
    InstallBrRestrictionsFix(hGame);
    InstallBrPacketSuppress(hGame);
    InstallBrUiCleanup(hGame);
    InstallBrTemplateSync(hGame);
    InstallDaevaPassSync(hGame);
    InstallAionLookShopFix(hGame);
}
