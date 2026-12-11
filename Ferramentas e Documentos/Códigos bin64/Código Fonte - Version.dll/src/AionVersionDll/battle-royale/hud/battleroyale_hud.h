#pragma once

// =========================================================================
//  Aion Classic 5.0 Battle Royale — D3D9 Minimap, Full Map (M) & HUD Overlay
// =========================================================================
//  - Zero external dependencies (pure Win32 + WinSock2 + D3D9 DrawPrimitiveUP).
//  - Zero C++ exceptions (_HAS_EXCEPTIONS=0 compliant).
//  - Connects asynchronously to LostSocket (127.0.0.1:2132, X-Token: LostAcademyGroup).
//  - Strictly dormant (0 draw calls, 0 state changes) unless an active BR match
//    streams BR_STATE with active=true, keeping GameForge/Remake 100% untouched.
// =========================================================================

#include <winsock2.h>
#include <ws2tcpip.h>
#include <windows.h>
#include <d3d9.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <math.h>
#include "br_black_smoke_tex.h"

struct BrNativeMapRect {
    int   visible;
    float x, y, w, h;
};
extern "C" void BrQueryNativeMapRects(
    BrNativeMapRect* outRadar,
    BrNativeMapRect* outMapM,
    BrNativeMapRect* outMapN,
    int* outIsFullMapN
);

namespace BrHud {

struct Vertex2D {
    float x, y, z, rhw;
    DWORD color;
};

struct Vertex2DTex {
    float x, y, z, rhw;
    DWORD color;
    float u, v;
};

struct Vertex3DTex {
    float x, y, z;
    DWORD color;
    float u, v;
};

static constexpr DWORD BR_FVF     = D3DFVF_XYZRHW | D3DFVF_DIFFUSE;
static constexpr DWORD BR_FVF_TEX = D3DFVF_XYZRHW | D3DFVF_DIFFUSE | D3DFVF_TEX1;
static constexpr DWORD BR_FVF_3D  = D3DFVF_XYZ | D3DFVF_DIFFUSE | D3DFVF_TEX1;
static constexpr float BR_PI      = 3.14159265358979323846f;

struct TelemetryState {
    bool active = false;
    int phase = 1;
    int totalPhases = 8;
    char phaseState[24] = "WAITING";
    char mode[24] = "Solo";
    float worldSize = 3072.0f;

    // Target values received from server
    float curX = 1536.0f, curY = 1536.0f, curR = 1350.0f;
    float prevCurX = 1536.0f, prevCurY = 1536.0f, prevCurR = 1350.0f;
    float nxtX = 1536.0f, nxtY = 1536.0f, nxtR = 950.0f;
    float shrinkProgress = 0.0f;
    int phaseRem = 0;
    int matchRem = 2400;
    int stormDps = 35;

    float px = 1536.0f, py = 1536.0f, pz = 200.0f;
    int ph = 0;
    bool inStorm = false;
    bool onboardBus = false;
    float distToEdge = -500.0f;
    float exposureSec = 0.0f;

    int alive = 0;
    int total = 0;
    int kills = 0;
    int squadKills = 0;

    bool busActive = false;
    float busSX = 0.0f, busSY = 0.0f, busEX = 0.0f, busEY = 0.0f;
    float busCX = 0.0f, busCY = 0.0f, busCZ = 520.0f;

    char banner[160] = { 0 };
    DWORD lastUpdateTick = 0;
    DWORD prevUpdateTick = 0;
};

struct LobbyHudState {
    bool inLobby = false;
    bool isPtBr = false;
    int onlinePlayers = 0;
    int pingMs = 0;
    int queuedModeIdx = 0; // 0=none, 1=Solo, 2=Duo, 3=Trio, 4=Squad
    int counts[4] = { 0, 0, 0, 0 };
    int targets[4] = { 0, 0, 0, 0 };
    int statuses[4] = { 0, 0, 0, 0 }; // 0=EMPTY, 1=WAITING, 2=STARTING, 3=FULL
    DWORD lastUpdateTick = 0;
};

static CRITICAL_SECTION s_lock;
static LONG s_initialized = 0;
static volatile LONG s_activeFlag = 0;
static volatile LONG s_lobbyActiveFlag = 0;
static TelemetryState s_state;
static LobbyHudState s_lobby;

// -------------------------------------------------------------------------
// Lightweight zero-exception JSON value extractors
// -------------------------------------------------------------------------
static const char* FindJsonValue(const char* json, const char* key) {
    char pattern[64];
    int n = _snprintf_s(pattern, sizeof(pattern), _TRUNCATE, "\"%s\":", key);
    if (n <= 0) return nullptr;
    const char* p = strstr(json, pattern);
    if (!p) return nullptr;
    p += n;
    while (*p == ' ' || *p == '\t') p++;
    return p;
}

static bool JsonBool(const char* json, const char* key, bool fallback) {
    const char* p = FindJsonValue(json, key);
    if (!p) return fallback;
    if (strncmp(p, "true", 4) == 0) return true;
    if (strncmp(p, "false", 5) == 0) return false;
    return fallback;
}

static int JsonInt(const char* json, const char* key, int fallback) {
    const char* p = FindJsonValue(json, key);
    if (!p) return fallback;
    char* end = nullptr;
    long v = strtol(p, &end, 10);
    return (end != p) ? (int)v : fallback;
}

static float JsonFloat(const char* json, const char* key, float fallback) {
    const char* p = FindJsonValue(json, key);
    if (!p) return fallback;
    char* end = nullptr;
    float v = strtof(p, &end);
    return (end != p) ? v : fallback;
}

static void JsonString(const char* json, const char* key, char* out, size_t outSize) {
    if (!out || outSize == 0) return;
    const char* p = FindJsonValue(json, key);
    if (!p || *p != '"') return;
    p++;
    size_t i = 0;
    while (*p && *p != '"' && i + 1 < outSize) {
        if (*p == '\\' && *(p + 1)) {
            p++;
        }
        out[i++] = *p++;
    }
    out[i] = '\0';
}

static void ParseBrJsonPayload(const char* payload) {
    if (!payload || !strstr(payload, "\"BR_STATE\"")) return;

    bool active = JsonBool(payload, "active", false);
    EnterCriticalSection(&s_lock);
    if (!active) {
        s_state.active = false;
        s_state.banner[0] = '\0';
        InterlockedExchange(&s_activeFlag, 0);
        LeaveCriticalSection(&s_lock);
        return;
    }

    DWORD now = GetTickCount();
    s_state.prevCurX = s_state.active ? s_state.curX : JsonFloat(payload, "curX", 1536.0f);
    s_state.prevCurY = s_state.active ? s_state.curY : JsonFloat(payload, "curY", 1536.0f);
    s_state.prevCurR = s_state.active ? s_state.curR : JsonFloat(payload, "curR", 1350.0f);
    s_state.prevUpdateTick = s_state.lastUpdateTick;

    s_state.active = true;
    s_state.phase = JsonInt(payload, "phase", s_state.phase);
    s_state.totalPhases = JsonInt(payload, "totalPhases", s_state.totalPhases);
    JsonString(payload, "phaseState", s_state.phaseState, sizeof(s_state.phaseState));
    JsonString(payload, "mode", s_state.mode, sizeof(s_state.mode));
    s_state.worldSize = JsonFloat(payload, "worldSize", 3072.0f);

    s_state.curX = JsonFloat(payload, "curX", s_state.curX);
    s_state.curY = JsonFloat(payload, "curY", s_state.curY);
    s_state.curR = JsonFloat(payload, "curR", s_state.curR);
    s_state.nxtX = JsonFloat(payload, "nxtX", s_state.nxtX);
    s_state.nxtY = JsonFloat(payload, "nxtY", s_state.nxtY);
    s_state.nxtR = JsonFloat(payload, "nxtR", s_state.nxtR);
    s_state.shrinkProgress = JsonFloat(payload, "shrinkProgress", s_state.shrinkProgress);
    s_state.phaseRem = JsonInt(payload, "phaseRem", s_state.phaseRem);
    s_state.matchRem = JsonInt(payload, "matchRem", s_state.matchRem);
    s_state.stormDps = JsonInt(payload, "stormDps", s_state.stormDps);

    s_state.px = JsonFloat(payload, "px", s_state.px);
    s_state.py = JsonFloat(payload, "py", s_state.py);
    s_state.pz = JsonFloat(payload, "pz", s_state.pz);
    s_state.ph = JsonInt(payload, "ph", s_state.ph);
    s_state.inStorm = JsonBool(payload, "inStorm", false);
    s_state.onboardBus = JsonBool(payload, "onboardBus", false);
    s_state.distToEdge = JsonFloat(payload, "distToEdge", s_state.distToEdge);
    s_state.exposureSec = JsonFloat(payload, "exposureSec", 0.0f);

    s_state.alive = JsonInt(payload, "alive", s_state.alive);
    s_state.total = JsonInt(payload, "total", s_state.total);
    s_state.kills = JsonInt(payload, "kills", s_state.kills);
    s_state.squadKills = JsonInt(payload, "squadKills", s_state.squadKills);

    s_state.busActive = JsonBool(payload, "busActive", false);
    s_state.busSX = JsonFloat(payload, "busSX", s_state.busSX);
    s_state.busSY = JsonFloat(payload, "busSY", s_state.busSY);
    s_state.busEX = JsonFloat(payload, "busEX", s_state.busEX);
    s_state.busEY = JsonFloat(payload, "busEY", s_state.busEY);
    s_state.busCX = JsonFloat(payload, "busCX", s_state.busCX);
    s_state.busCY = JsonFloat(payload, "busCY", s_state.busCY);
    s_state.busCZ = JsonFloat(payload, "busCZ", s_state.busCZ);

    s_state.banner[0] = '\0';
    JsonString(payload, "banner", s_state.banner, sizeof(s_state.banner));
    s_state.lastUpdateTick = now;

    InterlockedExchange(&s_activeFlag, 1);
    LeaveCriticalSection(&s_lock);
}

// -------------------------------------------------------------------------
// Background RFC 6455 WebSocket receiver (127.0.0.1:2132)
// -------------------------------------------------------------------------
static bool RecvExact(SOCKET s, uint8_t* buf, size_t len, bool* timedOut = nullptr) {
    if (timedOut) *timedOut = false;
    size_t got = 0;
    while (got < len) {
        int r = recv(s, (char*)(buf + got), (int)(len - got), 0);
        if (r == SOCKET_ERROR) {
            int err = WSAGetLastError();
            if (err == WSAETIMEDOUT && got == 0 && timedOut) {
                *timedOut = true;
            }
            return false;
        }
        if (r <= 0) return false;
        got += (size_t)r;
    }
    return true;
}

static volatile LONG s_brServerActiveHud = 0;

static DWORD WINAPI TelemetryClientThread(LPVOID) {
    WSADATA wsa;
    WSAStartup(MAKEWORD(2, 2), &wsa);

    static char payloadBuf[8192];
    for (;;) {
        // Only connect to the Battle Royale telemetry WebSocket (127.0.0.1:2132) while actively connected to GS-BattleRoyale (GSID 3).
        if (InterlockedCompareExchange(&s_brServerActiveHud, 0, 0) == 0) {
            Sleep(1000);
            continue;
        }

        SOCKET sock = socket(AF_INET, SOCK_STREAM, IPPROTO_TCP);
        if (sock == INVALID_SOCKET) {
            Sleep(3000);
            continue;
        }

        DWORD timeoutMs = 4000;
        setsockopt(sock, SOL_SOCKET, SO_RCVTIMEO, (const char*)&timeoutMs, sizeof(timeoutMs));
        setsockopt(sock, SOL_SOCKET, SO_SNDTIMEO, (const char*)&timeoutMs, sizeof(timeoutMs));

        sockaddr_in addr = {};
        addr.sin_family = AF_INET;
        addr.sin_port = htons(2132);
        inet_pton(AF_INET, "127.0.0.1", &addr.sin_addr);

        if (connect(sock, (sockaddr*)&addr, sizeof(addr)) != 0) {
            closesocket(sock);
            Sleep(3000);
            continue;
        }

        const char* handshake =
            "GET / HTTP/1.1\r\n"
            "Host: 127.0.0.1:2132\r\n"
            "Upgrade: websocket\r\n"
            "Connection: Upgrade\r\n"
            "X-Token: LostAcademyGroup\r\n"
            "Sec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\n"
            "Sec-WebSocket-Version: 13\r\n\r\n";

        if (send(sock, handshake, (int)strlen(handshake), 0) <= 0) {
            closesocket(sock);
            Sleep(3000);
            continue;
        }

        char resp[1024] = { 0 };
        int respLen = 0;
        bool upgraded = false;
        while (respLen < (int)sizeof(resp) - 1) {
            char ch = 0;
            int r = recv(sock, &ch, 1, 0);
            if (r <= 0) break;
            resp[respLen++] = ch;
            if (respLen >= 4 &&
                resp[respLen - 4] == '\r' && resp[respLen - 3] == '\n' &&
                resp[respLen - 2] == '\r' && resp[respLen - 1] == '\n') {
                upgraded = (strstr(resp, "101") != nullptr);
                break;
            }
        }

        if (!upgraded) {
            closesocket(sock);
            Sleep(3000);
            continue;
        }

        // Connected: read RFC 6455 frames continuously; send keepalive Ping on idle timeout (zero reconnect spam)
        DWORD streamTimeout = 5000;
        setsockopt(sock, SOL_SOCKET, SO_RCVTIMEO, (const char*)&streamTimeout, sizeof(streamTimeout));

        while (InterlockedCompareExchange(&s_brServerActiveHud, 0, 0) != 0) {
            uint8_t hdr[2];
            bool idleTimeout = false;
            if (!RecvExact(sock, hdr, 2, &idleTimeout)) {
                if (idleTimeout) {
                    if (InterlockedCompareExchange(&s_brServerActiveHud, 0, 0) == 0) {
                        break;
                    }
                    // Send masked RFC 6455 Ping keepalive to verify connection is still alive
                    uint8_t ping[6] = { 0x89, 0x80, 0x00, 0x00, 0x00, 0x00 };
                    if (send(sock, (const char*)ping, 6, 0) == 6) {
                        continue;
                    }
                }
                break;
            }

            uint8_t opcode = hdr[0] & 0x0F;
            bool masked = (hdr[1] & 0x80) != 0;
            uint64_t payloadLen = hdr[1] & 0x7F;
            if (payloadLen == 126) {
                uint8_t ext[2];
                if (!RecvExact(sock, ext, 2)) break;
                payloadLen = ((uint64_t)ext[0] << 8) | ext[1];
            } else if (payloadLen == 127) {
                uint8_t ext[8];
                if (!RecvExact(sock, ext, 8)) break;
                payloadLen = 0;
                for (int i = 0; i < 8; i++) payloadLen = (payloadLen << 8) | ext[i];
            }

            uint8_t maskKey[4] = { 0 };
            if (masked && !RecvExact(sock, maskKey, 4)) break;

            if (payloadLen >= sizeof(payloadBuf)) {
                // Drain oversized frame safely
                uint8_t sink[256];
                uint64_t left = payloadLen;
                bool ok = true;
                while (left > 0) {
                    size_t chunk = (left > sizeof(sink)) ? sizeof(sink) : (size_t)left;
                    if (!RecvExact(sock, sink, chunk)) { ok = false; break; }
                    left -= chunk;
                }
                if (!ok) break;
                continue;
            }

            if (payloadLen > 0 && !RecvExact(sock, (uint8_t*)payloadBuf, (size_t)payloadLen)) break;
            if (masked) {
                for (uint64_t i = 0; i < payloadLen; i++) {
                    payloadBuf[i] ^= (char)maskKey[i & 3];
                }
            }
            payloadBuf[payloadLen] = '\0';

            if (opcode == 0x8) {
                break; // Close frame
            } else if (opcode == 0x9) {
                // Ping -> masked Pong (RFC 6455 client frame)
                uint8_t pong[6] = { 0x8A, 0x80, 0x00, 0x00, 0x00, 0x00 };
                send(sock, (const char*)pong, 6, 0);
            } else if (opcode == 0x1) {
                ParseBrJsonPayload(payloadBuf);
            }
        }

        closesocket(sock);
        EnterCriticalSection(&s_lock);
        s_state.active = false;
        InterlockedExchange(&s_activeFlag, 0);
        LeaveCriticalSection(&s_lock);
        Sleep(2000);
    }
    return 0;
}

static inline void InstallBattleRoyaleHud() {
    if (InterlockedCompareExchange(&s_initialized, 1, 0) != 0) return;
    InitializeCriticalSection(&s_lock);
    HANDLE hThread = CreateThread(nullptr, 0, TelemetryClientThread, nullptr, 0, nullptr);
    if (hThread) {
        CloseHandle(hThread);
    }
}

// -------------------------------------------------------------------------
// Pure D3D9 2D Vector Drawing Primitives (No D3DX / No GDI GetDC)
// -------------------------------------------------------------------------
static void DrawFilledRect(IDirect3DDevice9* dev, float x, float y, float w, float h, DWORD col) {
    Vertex2D v[4] = {
        { x,     y,     0.0f, 1.0f, col },
        { x + w, y,     0.0f, 1.0f, col },
        { x,     y + h, 0.0f, 1.0f, col },
        { x + w, y + h, 0.0f, 1.0f, col }
    };
    dev->DrawPrimitiveUP(D3DPT_TRIANGLESTRIP, 2, v, sizeof(Vertex2D));
}

static void DrawLine(IDirect3DDevice9* dev, float x1, float y1, float x2, float y2, DWORD col) {
    Vertex2D v[2] = {
        { x1, y1, 0.0f, 1.0f, col },
        { x2, y2, 0.0f, 1.0f, col }
    };
    dev->DrawPrimitiveUP(D3DPT_LINELIST, 1, v, sizeof(Vertex2D));
}

static void DrawThickLine(IDirect3DDevice9* dev, float x1, float y1, float x2, float y2, float thickness, DWORD col) {
    float dx = x2 - x1;
    float dy = y2 - y1;
    float len = sqrtf(dx * dx + dy * dy);
    if (len < 0.001f) return;
    float nx = (-dy / len) * (thickness * 0.5f);
    float ny = (dx / len) * (thickness * 0.5f);
    Vertex2D v[4] = {
        { x1 + nx, y1 + ny, 0.0f, 1.0f, col },
        { x1 - nx, y1 - ny, 0.0f, 1.0f, col },
        { x2 + nx, y2 + ny, 0.0f, 1.0f, col },
        { x2 - nx, y2 - ny, 0.0f, 1.0f, col }
    };
    dev->DrawPrimitiveUP(D3DPT_TRIANGLESTRIP, 2, v, sizeof(Vertex2D));
}

static void DrawCircleSolid(IDirect3DDevice9* dev, float cx, float cy, float r, float thickness, DWORD col, int segments) {
    if (r <= 1.0f) return;
    if (segments > 96) segments = 96;
    float step = (2.0f * BR_PI) / (float)segments;
    for (int i = 0; i < segments; i++) {
        float a0 = i * step;
        float a1 = (i + 1) * step;
        DrawThickLine(
            dev,
            cx + cosf(a0) * r, cy + sinf(a0) * r,
            cx + cosf(a1) * r, cy + sinf(a1) * r,
            thickness, col
        );
    }
}

static void DrawCircleDashed(IDirect3DDevice9* dev, float cx, float cy, float r, float thickness, DWORD col, int dashes, float phaseAngle) {
    if (r <= 1.0f) return;
    if (dashes < 8) dashes = 8;
    float fullStep = (2.0f * BR_PI) / (float)dashes;
    float dashArc = fullStep * 0.58f;
    for (int i = 0; i < dashes; i++) {
        float a0 = phaseAngle + i * fullStep;
        float a1 = a0 + dashArc;
        float am = a0 + dashArc * 0.5f;
        DrawThickLine(dev, cx + cosf(a0) * r, cy + sinf(a0) * r, cx + cosf(am) * r, cy + sinf(am) * r, thickness, col);
        DrawThickLine(dev, cx + cosf(am) * r, cy + sinf(am) * r, cx + cosf(a1) * r, cy + sinf(a1) * r, thickness, col);
    }
}

static void DrawDashedLine(IDirect3DDevice9* dev, float x1, float y1, float x2, float y2, float dashLen, float gapLen, float thickness, DWORD col) {
    float dx = x2 - x1;
    float dy = y2 - y1;
    float dist = sqrtf(dx * dx + dy * dy);
    if (dist < 1.0f) return;
    float ux = dx / dist;
    float uy = dy / dist;
    float pos = 0.0f;
    while (pos < dist) {
        float end = pos + dashLen;
        if (end > dist) end = dist;
        DrawThickLine(dev, x1 + ux * pos, y1 + uy * pos, x1 + ux * end, y1 + uy * end, thickness, col);
        pos += dashLen + gapLen;
    }
}

static void DrawStormExteriorRing(IDirect3DDevice9* dev, float cx, float cy, float innerR, float outerR, DWORD col, int segments) {
    if (outerR <= innerR + 1.0f) return;
    if (segments > 64) segments = 64;
    Vertex2D strip[130];
    float step = (2.0f * BR_PI) / (float)segments;
    for (int i = 0; i <= segments; i++) {
        float a = i * step;
        float ca = cosf(a), sa = sinf(a);
        strip[i * 2]     = { cx + ca * innerR, cy + sa * innerR, 0.0f, 1.0f, col };
        strip[i * 2 + 1] = { cx + ca * outerR, cy + sa * outerR, 0.0f, 1.0f, col };
    }
    dev->DrawPrimitiveUP(D3DPT_TRIANGLESTRIP, segments * 2, strip, sizeof(Vertex2D));
}

// Minimal 5x7 uppercase bitmap font (A-Z, 0-9, punctuation) rendered via D3D9 quads
static void GetGlyph5x7(char c, uint8_t rows[7]) {
    memset(rows, 0, 7);
    if (c >= 'a' && c <= 'z') c = (char)(c - 'a' + 'A');
    switch (c) {
        case 'A': { uint8_t g[7]={0x0E,0x11,0x11,0x1F,0x11,0x11,0x11}; memcpy(rows,g,7); break; }
        case 'B': { uint8_t g[7]={0x1E,0x11,0x11,0x1E,0x11,0x11,0x1E}; memcpy(rows,g,7); break; }
        case 'C': { uint8_t g[7]={0x0E,0x11,0x10,0x10,0x10,0x11,0x0E}; memcpy(rows,g,7); break; }
        case 'D': { uint8_t g[7]={0x1C,0x12,0x11,0x11,0x11,0x12,0x1C}; memcpy(rows,g,7); break; }
        case 'E': { uint8_t g[7]={0x1F,0x10,0x10,0x1E,0x10,0x10,0x1F}; memcpy(rows,g,7); break; }
        case 'F': { uint8_t g[7]={0x1F,0x10,0x10,0x1E,0x10,0x10,0x10}; memcpy(rows,g,7); break; }
        case 'G': { uint8_t g[7]={0x0E,0x11,0x10,0x17,0x11,0x11,0x0F}; memcpy(rows,g,7); break; }
        case 'H': { uint8_t g[7]={0x11,0x11,0x11,0x1F,0x11,0x11,0x11}; memcpy(rows,g,7); break; }
        case 'I': { uint8_t g[7]={0x0E,0x04,0x04,0x04,0x04,0x04,0x0E}; memcpy(rows,g,7); break; }
        case 'J': { uint8_t g[7]={0x07,0x02,0x02,0x02,0x12,0x12,0x0C}; memcpy(rows,g,7); break; }
        case 'K': { uint8_t g[7]={0x11,0x12,0x14,0x18,0x14,0x12,0x11}; memcpy(rows,g,7); break; }
        case 'L': { uint8_t g[7]={0x10,0x10,0x10,0x10,0x10,0x10,0x1F}; memcpy(rows,g,7); break; }
        case 'M': { uint8_t g[7]={0x11,0x1B,0x15,0x15,0x11,0x11,0x11}; memcpy(rows,g,7); break; }
        case 'N': { uint8_t g[7]={0x11,0x19,0x15,0x13,0x11,0x11,0x11}; memcpy(rows,g,7); break; }
        case 'O': { uint8_t g[7]={0x0E,0x11,0x11,0x11,0x11,0x11,0x0E}; memcpy(rows,g,7); break; }
        case 'P': { uint8_t g[7]={0x1E,0x11,0x11,0x1E,0x10,0x10,0x10}; memcpy(rows,g,7); break; }
        case 'Q': { uint8_t g[7]={0x0E,0x11,0x11,0x11,0x15,0x12,0x0D}; memcpy(rows,g,7); break; }
        case 'R': { uint8_t g[7]={0x1E,0x11,0x11,0x1E,0x14,0x12,0x11}; memcpy(rows,g,7); break; }
        case 'S': { uint8_t g[7]={0x0F,0x10,0x10,0x0E,0x01,0x01,0x1E}; memcpy(rows,g,7); break; }
        case 'T': { uint8_t g[7]={0x1F,0x04,0x04,0x04,0x04,0x04,0x04}; memcpy(rows,g,7); break; }
        case 'U': { uint8_t g[7]={0x11,0x11,0x11,0x11,0x11,0x11,0x0E}; memcpy(rows,g,7); break; }
        case 'V': { uint8_t g[7]={0x11,0x11,0x11,0x11,0x11,0x0A,0x04}; memcpy(rows,g,7); break; }
        case 'W': { uint8_t g[7]={0x11,0x11,0x11,0x15,0x15,0x1B,0x11}; memcpy(rows,g,7); break; }
        case 'X': { uint8_t g[7]={0x11,0x11,0x0A,0x04,0x0A,0x11,0x11}; memcpy(rows,g,7); break; }
        case 'Y': { uint8_t g[7]={0x11,0x11,0x0A,0x04,0x04,0x04,0x04}; memcpy(rows,g,7); break; }
        case 'Z': { uint8_t g[7]={0x1F,0x01,0x02,0x04,0x08,0x10,0x1F}; memcpy(rows,g,7); break; }
        case '0': { uint8_t g[7]={0x0E,0x11,0x13,0x15,0x19,0x11,0x0E}; memcpy(rows,g,7); break; }
        case '1': { uint8_t g[7]={0x04,0x0C,0x04,0x04,0x04,0x04,0x0E}; memcpy(rows,g,7); break; }
        case '2': { uint8_t g[7]={0x0E,0x11,0x01,0x06,0x08,0x10,0x1F}; memcpy(rows,g,7); break; }
        case '3': { uint8_t g[7]={0x1E,0x01,0x01,0x0E,0x01,0x01,0x1E}; memcpy(rows,g,7); break; }
        case '4': { uint8_t g[7]={0x02,0x06,0x0A,0x12,0x1F,0x02,0x02}; memcpy(rows,g,7); break; }
        case '5': { uint8_t g[7]={0x1F,0x10,0x1E,0x01,0x01,0x11,0x0E}; memcpy(rows,g,7); break; }
        case '6': { uint8_t g[7]={0x06,0x08,0x10,0x1E,0x11,0x11,0x0E}; memcpy(rows,g,7); break; }
        case '7': { uint8_t g[7]={0x1F,0x01,0x02,0x04,0x08,0x08,0x08}; memcpy(rows,g,7); break; }
        case '8': { uint8_t g[7]={0x0E,0x11,0x11,0x0E,0x11,0x11,0x0E}; memcpy(rows,g,7); break; }
        case '9': { uint8_t g[7]={0x0E,0x11,0x11,0x0F,0x01,0x02,0x0C}; memcpy(rows,g,7); break; }
        case ':': { uint8_t g[7]={0x00,0x04,0x04,0x00,0x04,0x04,0x00}; memcpy(rows,g,7); break; }
        case '/': { uint8_t g[7]={0x01,0x02,0x02,0x04,0x08,0x08,0x10}; memcpy(rows,g,7); break; }
        case '-': { uint8_t g[7]={0x00,0x00,0x00,0x1F,0x00,0x00,0x00}; memcpy(rows,g,7); break; }
        case '!': { uint8_t g[7]={0x04,0x04,0x04,0x04,0x04,0x00,0x04}; memcpy(rows,g,7); break; }
        case '.': { uint8_t g[7]={0x00,0x00,0x00,0x00,0x00,0x00,0x04}; memcpy(rows,g,7); break; }
        case '|': { uint8_t g[7]={0x04,0x04,0x04,0x04,0x04,0x04,0x04}; memcpy(rows,g,7); break; }
        case '(': { uint8_t g[7]={0x02,0x04,0x08,0x08,0x08,0x04,0x02}; memcpy(rows,g,7); break; }
        case ')': { uint8_t g[7]={0x08,0x04,0x02,0x02,0x02,0x04,0x08}; memcpy(rows,g,7); break; }
        case '>': { uint8_t g[7]={0x10,0x08,0x04,0x02,0x04,0x08,0x10}; memcpy(rows,g,7); break; }
        default: break;
    }
}

static void DrawHudText(IDirect3DDevice9* dev, float x, float y, float scale, DWORD col, const char* text) {
    if (!text) return;
    float cx = x;
    while (*text) {
        uint8_t rows[7];
        GetGlyph5x7(*text, rows);
        for (int r = 0; r < 7; r++) {
            uint8_t bits = rows[r];
            for (int c = 0; c < 5; c++) {
                if (bits & (1 << (4 - c))) {
                    DrawFilledRect(dev, cx + c * scale, y + r * scale, scale, scale, col);
                }
            }
        }
        cx += 6.0f * scale;
        text++;
    }
}

static void DrawHudTextShadow(IDirect3DDevice9* dev, float x, float y, float scale, DWORD col, const char* text) {
    if (!text) return;
    DrawHudText(dev, x + 1.0f, y + 1.0f, scale, D3DCOLOR_ARGB(200, 0, 0, 0), text);
    DrawHudText(dev, x, y, scale, col, text);
}

// -------------------------------------------------------------------------
// Battle Royale Lobby HUD — Native Game Font (CryFont GDI-registered TTF)
// Cached Anti-Aliased D3D9 Texture + Integrated Ping/Online Footer
// Rendered strictly BEFORE UI dialogs & tooltips (HookUiBegin2DRender)!
// -------------------------------------------------------------------------
static constexpr int kLobbyPanelW = 264;
static constexpr int kLobbyPanelH = 156;

static IDirect3DTexture9* s_lobbyDefTex = nullptr;
static IDirect3DTexture9* s_lobbySysTex = nullptr;
static IDirect3DDevice9*  s_lobbyTexDev = nullptr;
static LobbyHudState      s_cachedLobby = {};
static bool               s_hasCachedLobby = false;
static wchar_t            s_gameFontFace[64] = { 0 };
static bool               s_fontResolved = false;

static int CALLBACK EnumFontCheckProc(const LOGFONTW*, const TEXTMETRICW*, DWORD, LPARAM lParam) {
    *(bool*)lParam = true;
    return 0;
}

static bool IsFontAvailableInProcess(HDC hdc, const wchar_t* faceName) {
    if (!hdc || !faceName || !*faceName) return false;
    LOGFONTW lf = {};
    lf.lfCharSet = DEFAULT_CHARSET;
    wcsncpy_s(lf.lfFaceName, faceName, _TRUNCATE);
    bool found = false;
    EnumFontFamiliesExW(hdc, &lf, EnumFontCheckProc, (LPARAM)&found, 0);
    return found;
}

static void ResolveNativeGameFont(HDC hdc) {
    if (s_fontResolved) return;
    // CryFont.dll registers Aion Classic's exact TTF fonts via AddFontResourceExW(FR_PRIVATE) at startup!
    static const wchar_t* const kCandidates[] = {
        L"Noto Sans KR Medium",
        L"AsiaFontNHH-Unicode-NC14",
        L"AsiaFontNHH-AllHinting",
        L"Noto Sans",
        L"Segoe UI",
        L"Tahoma",
        L"Arial"
    };
    for (size_t i = 0; i < sizeof(kCandidates) / sizeof(kCandidates[0]); ++i) {
        if (IsFontAvailableInProcess(hdc, kCandidates[i])) {
            wcsncpy_s(s_gameFontFace, kCandidates[i], _TRUNCATE);
            s_fontResolved = true;
            return;
        }
    }
    wcsncpy_s(s_gameFontFace, L"Segoe UI", _TRUNCATE);
    s_fontResolved = true;
}

static inline void BlendPixelOver(uint32_t& dst, uint8_t sr, uint8_t sg, uint8_t sb, uint8_t sa) {
    if (sa == 0) return;
    uint32_t da = (dst >> 24) & 0xFF;
    uint32_t dr = (dst >> 16) & 0xFF;
    uint32_t dg = (dst >> 8)  & 0xFF;
    uint32_t db = (dst)       & 0xFF;
    uint32_t invA = 255 - sa;
    uint32_t outA = sa + ((da * invA + 127) / 255);
    if (outA == 0) {
        dst = 0;
        return;
    }
    // Straight alpha over (clean & accurate for GDI anti-aliased text over translucent dark glass)
    uint32_t outR = (sr * sa + dr * ((da * invA + 127) / 255)) / outA;
    uint32_t outG = (sg * sa + dg * ((da * invA + 127) / 255)) / outA;
    uint32_t outB = (sb * sa + db * ((da * invA + 127) / 255)) / outA;
    if (outR > 255) outR = 255;
    if (outG > 255) outG = 255;
    if (outB > 255) outB = 255;
    dst = (outA << 24) | (outR << 16) | (outG << 8) | outB;
}

static void FillPanelRectPx(uint32_t* buf, int W, int H, int rx, int ry, int rw, int rh,
                            uint8_t a, uint8_t r, uint8_t g, uint8_t b, bool overwrite) {
    int x0 = rx < 0 ? 0 : rx;
    int y0 = ry < 0 ? 0 : ry;
    int x1 = (rx + rw) > W ? W : (rx + rw);
    int y1 = (ry + rh) > H ? H : (ry + rh);
    uint32_t px = ((uint32_t)a << 24) | ((uint32_t)r << 16) | ((uint32_t)g << 8) | b;
    for (int y = y0; y < y1; ++y) {
        uint32_t* row = buf + y * W;
        if (overwrite) {
            for (int x = x0; x < x1; ++x) row[x] = px;
        } else {
            for (int x = x0; x < x1; ++x) BlendPixelOver(row[x], r, g, b, a);
        }
    }
}

static void DrawGdiTextToBuffer(
    uint32_t* dstBuf, int W, int H,
    HDC memDc, uint32_t* scratchBits, HFONT hFont,
    int x, int y, int w, int h, UINT drawFlags,
    uint8_t a, uint8_t r, uint8_t g, uint8_t b,
    const wchar_t* text
) {
    if (!dstBuf || !memDc || !scratchBits || !hFont || !text || !*text) return;
    memset(scratchBits, 0, (size_t)W * (size_t)H * 4);
    HGDIOBJ oldFont = SelectObject(memDc, hFont);
    SetBkMode(memDc, TRANSPARENT);
    SetTextColor(memDc, RGB(255, 255, 255));
    RECT rc = { x, y, x + w, y + h };
    DrawTextW(memDc, text, -1, &rc, drawFlags | DT_SINGLELINE | DT_NOPREFIX);
    SelectObject(memDc, oldFont);
    GdiFlush();

    int x0 = (x - 1) < 0 ? 0 : (x - 1);
    int y0 = (y - 1) < 0 ? 0 : (y - 1);
    int x1 = (x + w + 2) > W ? W : (x + w + 2);
    int y1 = (y + h + 2) > H ? H : (y + h + 2);

    // 1. Soft crisp 1px drop shadow at (+1, +1)
    for (int py = y0; py < y1; ++py) {
        int sy = py + 1;
        if (sy >= H) continue;
        const uint32_t* sRow = scratchBits + py * W;
        uint32_t* dRow = dstBuf + sy * W;
        for (int px = x0; px < x1; ++px) {
            int sx = px + 1;
            if (sx >= W) continue;
            uint8_t cov = (uint8_t)((sRow[px] >> 8) & 0xFF);
            if (cov > 8) {
                uint8_t shA = (uint8_t)((cov * 205u) / 255u);
                BlendPixelOver(dRow[sx], 0, 0, 0, shA);
            }
        }
    }
    // 2. Smooth anti-aliased foreground glyph
    for (int py = y0; py < y1; ++py) {
        const uint32_t* sRow = scratchBits + py * W;
        uint32_t* dRow = dstBuf + py * W;
        for (int px = x0; px < x1; ++px) {
            uint8_t cov = (uint8_t)((sRow[px] >> 8) & 0xFF);
            if (cov > 4) {
                uint8_t fgA = (uint8_t)((cov * (uint32_t)a) / 255u);
                BlendPixelOver(dRow[px], r, g, b, fgA);
            }
        }
    }
}

static bool LobbyStateChanged(const LobbyHudState& a, const LobbyHudState& b) {
    if (a.isPtBr != b.isPtBr || a.onlinePlayers != b.onlinePlayers ||
        a.pingMs != b.pingMs || a.queuedModeIdx != b.queuedModeIdx) {
        return true;
    }
    for (int i = 0; i < 4; ++i) {
        if (a.counts[i] != b.counts[i] || a.targets[i] != b.targets[i] || a.statuses[i] != b.statuses[i]) {
            return true;
        }
    }
    return false;
}

static IDirect3DTexture9* s_stormWallTex     = nullptr;
static IDirect3DTexture9* s_stormVignetteTex = nullptr;
static IDirect3DTexture9* s_busMarkerTex     = nullptr;
static IDirect3DDevice9*  s_brAssetsDev      = nullptr;
static bool               s_brAssetsAttempted = false;

static IDirect3DTexture9* LoadDdsTextureA8R8G8B8(IDirect3DDevice9* dev, const wchar_t* relFromRoot) {
    if (!dev || !relFromRoot) return nullptr;
    wchar_t path[MAX_PATH] = {};
    if (!GetModuleFileNameW(nullptr, path, MAX_PATH)) return nullptr;
    // Strip \bin64\aion.bin -> client root dir
    wchar_t* slash = wcsrchr(path, L'\\');
    if (slash) *slash = L'\0';
    slash = wcsrchr(path, L'\\');
    if (slash) *slash = L'\0';
    wcsncat_s(path, MAX_PATH, L"\\", _TRUNCATE);
    wcsncat_s(path, MAX_PATH, relFromRoot, _TRUNCATE);

    HANDLE hf = CreateFileW(path, GENERIC_READ, FILE_SHARE_READ, nullptr, OPEN_EXISTING, FILE_ATTRIBUTE_NORMAL, nullptr);
    if (hf == INVALID_HANDLE_VALUE) return nullptr;

    DWORD fileSize = GetFileSize(hf, nullptr);
    if (fileSize < 128 || fileSize > 8 * 1024 * 1024) {
        CloseHandle(hf);
        return nullptr;
    }

    BYTE* buf = (BYTE*)VirtualAlloc(nullptr, fileSize, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);
    if (!buf) {
        CloseHandle(hf);
        return nullptr;
    }
    DWORD bytesRead = 0;
    bool ok = ReadFile(hf, buf, fileSize, &bytesRead, nullptr) && bytesRead == fileSize;
    CloseHandle(hf);

    IDirect3DTexture9* defTex = nullptr;
    if (ok && memcmp(buf, "DDS ", 4) == 0) {
        DWORD h = *(const DWORD*)(buf + 12);
        DWORD w = *(const DWORD*)(buf + 16);
        DWORD bpp = *(const DWORD*)(buf + 88);
        if (w >= 16 && w <= 2048 && h >= 16 && h <= 2048 && bpp == 32 && fileSize >= 128 + w * h * 4) {
            IDirect3DTexture9* sysTex = nullptr;
            if (SUCCEEDED(dev->CreateTexture(w, h, 1, 0, D3DFMT_A8R8G8B8, D3DPOOL_SYSTEMMEM, &sysTex, nullptr)) && sysTex) {
                D3DLOCKED_RECT lr = {};
                if (SUCCEEDED(sysTex->LockRect(0, &lr, nullptr, 0))) {
                    const BYTE* src = buf + 128;
                    for (DWORD y = 0; y < h; ++y) {
                        memcpy((BYTE*)lr.pBits + y * lr.Pitch, src + y * w * 4, w * 4);
                    }
                    sysTex->UnlockRect(0);
                    if (SUCCEEDED(dev->CreateTexture(w, h, 1, 0, D3DFMT_A8R8G8B8, D3DPOOL_DEFAULT, &defTex, nullptr)) && defTex) {
                        dev->UpdateTexture(sysTex, defTex);
                    }
                }
                sysTex->Release();
            }
        }
    }
    VirtualFree(buf, 0, MEM_RELEASE);
    return defTex;
}

static IDirect3DTexture9* UploadArgb32Texture(IDirect3DDevice9* dev, uint32_t w, uint32_t h, const uint32_t* pixels) {
    if (!dev || !pixels || w < 16 || h < 16) return nullptr;
    IDirect3DTexture9* sysTex = nullptr;
    IDirect3DTexture9* defTex = nullptr;
    if (SUCCEEDED(dev->CreateTexture(w, h, 1, 0, D3DFMT_A8R8G8B8, D3DPOOL_SYSTEMMEM, &sysTex, nullptr)) && sysTex) {
        D3DLOCKED_RECT lr = {};
        if (SUCCEEDED(sysTex->LockRect(0, &lr, nullptr, 0))) {
            for (uint32_t y = 0; y < h; ++y) {
                memcpy((BYTE*)lr.pBits + y * lr.Pitch, pixels + y * w, w * 4);
            }
            sysTex->UnlockRect(0);
            if (SUCCEEDED(dev->CreateTexture(w, h, 1, 0, D3DFMT_A8R8G8B8, D3DPOOL_DEFAULT, &defTex, nullptr)) && defTex) {
                dev->UpdateTexture(sysTex, defTex);
            }
        }
        sysTex->Release();
    }
    return defTex;
}

static bool LoadOfficialBlackSmokeFromClientPak(IDirect3DDevice9* dev) {
    if (!dev) return false;
    wchar_t pakPath[MAX_PATH] = {};
    if (!GetModuleFileNameW(nullptr, pakPath, MAX_PATH)) return false;
    wchar_t* slash = wcsrchr(pakPath, L'\\');
    if (slash) *slash = L'\0';
    slash = wcsrchr(pakPath, L'\\');
    if (slash) *slash = L'\0';
    wcsncat_s(pakPath, MAX_PATH, L"\\Objects\\npc\\event_object\\deva\\deva_Textures.pak", _TRUNCATE);

    size_t ddsSize = 0;
    uint8_t* ddsBuf = BrSmokeAsset::ExtractEntryFromAionPak(pakPath, "deva_fountainwave01a.dds", &ddsSize);
    if (!ddsBuf) return false;

    static constexpr size_t kMaxPix = 512u * 512u;
    uint8_t*  lumBuf   = (uint8_t*) VirtualAlloc(nullptr, kMaxPix,     MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);
    uint32_t* smokeBuf = (uint32_t*)VirtualAlloc(nullptr, kMaxPix * 4, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);
    uint32_t* vigBuf   = (uint32_t*)VirtualAlloc(nullptr, kMaxPix * 4, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);
    bool ok = false;
    if (lumBuf && smokeBuf && vigBuf) {
        uint32_t w = 0, h = 0;
        if (BrSmokeAsset::DecodeDxt1DdsLuminance(ddsBuf, ddsSize, &w, &h, lumBuf, kMaxPix)) {
            BrSmokeAsset::BuildVolumetricBlackSmokeBuffers(lumBuf, w, h, smokeBuf, vigBuf);
            s_stormWallTex     = UploadArgb32Texture(dev, w, h, smokeBuf);
            s_stormVignetteTex = UploadArgb32Texture(dev, w, h, vigBuf);
            ok = (s_stormWallTex != nullptr);
        }
    }
    if (vigBuf)   VirtualFree(vigBuf,   0, MEM_RELEASE);
    if (smokeBuf) VirtualFree(smokeBuf, 0, MEM_RELEASE);
    if (lumBuf)   VirtualFree(lumBuf,   0, MEM_RELEASE);
    VirtualFree(ddsBuf, 0, MEM_RELEASE);
    return ok;
}

static void EnsureBrAssetTextures(IDirect3DDevice9* dev) {
    if (!dev) return;
    if (s_brAssetsDev && s_brAssetsDev != dev) {
        if (s_stormWallTex)     { s_stormWallTex->Release();     s_stormWallTex = nullptr; }
        if (s_stormVignetteTex) { s_stormVignetteTex->Release(); s_stormVignetteTex = nullptr; }
        if (s_busMarkerTex)     { s_busMarkerTex->Release();     s_busMarkerTex = nullptr; }
        s_brAssetsAttempted = false;
    }
    if (s_brAssetsAttempted) return;
    s_brAssetsAttempted = true;
    s_brAssetsDev = dev;
    // Prioritize official LC1a/DC1a Sanctum Gate black smoke texture (deva_fountainwave01a.dds from deva_Textures.pak)
    LoadOfficialBlackSmokeFromClientPak(dev);
    if (!s_stormWallTex) {
        s_stormWallTex = LoadDdsTextureA8R8G8B8(dev, L"BR_Assets\\Textures\\br_storm_wall.dds");
    }
    if (!s_stormVignetteTex) {
        s_stormVignetteTex = LoadDdsTextureA8R8G8B8(dev, L"BR_Assets\\Textures\\br_storm_vignette.dds");
    }
    s_busMarkerTex = LoadDdsTextureA8R8G8B8(dev, L"BR_Assets\\Textures\\br_bus_marker.dds");
}

static inline void OnDeviceReset() {
    if (s_lobbyDefTex)      { s_lobbyDefTex->Release();      s_lobbyDefTex = nullptr; }
    if (s_lobbySysTex)      { s_lobbySysTex->Release();      s_lobbySysTex = nullptr; }
    if (s_stormWallTex)     { s_stormWallTex->Release();     s_stormWallTex = nullptr; }
    if (s_stormVignetteTex) { s_stormVignetteTex->Release(); s_stormVignetteTex = nullptr; }
    if (s_busMarkerTex)     { s_busMarkerTex->Release();     s_busMarkerTex = nullptr; }
    s_lobbyTexDev = nullptr;
    s_brAssetsDev = nullptr;
    s_hasCachedLobby = false;
    s_brAssetsAttempted = false;
}

static bool RebuildLobbyPanelTexture(IDirect3DDevice9* dev, const LobbyHudState& lb) {
    if (!dev) return false;
    if (s_lobbyTexDev && s_lobbyTexDev != dev) {
        OnDeviceReset();
    }
    if (!s_lobbyDefTex) {
        if (FAILED(dev->CreateTexture(kLobbyPanelW, kLobbyPanelH, 1, 0, D3DFMT_A8R8G8B8, D3DPOOL_DEFAULT, &s_lobbyDefTex, nullptr))) {
            return false;
        }
        s_lobbyTexDev = dev;
    }
    if (!s_lobbySysTex) {
        if (FAILED(dev->CreateTexture(kLobbyPanelW, kLobbyPanelH, 1, 0, D3DFMT_A8R8G8B8, D3DPOOL_SYSTEMMEM, &s_lobbySysTex, nullptr))) {
            return false;
        }
    }

    static uint32_t s_panelPixels[kLobbyPanelW * kLobbyPanelH];
    // Translucent dark-glass borderless backdrop (zero frame borders)
    FillPanelRectPx(s_panelPixels, kLobbyPanelW, kLobbyPanelH, 0, 0, kLobbyPanelW, kLobbyPanelH, 118, 8, 13, 24, true);
    // Subtle 1px top cyan accent line
    FillPanelRectPx(s_panelPixels, kLobbyPanelW, kLobbyPanelH, 0, 0, kLobbyPanelW, 1, 175, 80, 210, 255, false);

    // Highlight active queued row behind text
    for (int i = 0; i < 4; ++i) {
        if (lb.queuedModeIdx == (i + 1)) {
            int rowY = 30 + i * 23;
            FillPanelRectPx(s_panelPixels, kLobbyPanelW, kLobbyPanelH, 6, rowY - 1, kLobbyPanelW - 12, 20, 72, 42, 180, 250, false);
        }
    }

    // Thin subtle horizontal divider above integrated Ping & Online footer
    FillPanelRectPx(s_panelPixels, kLobbyPanelW, kLobbyPanelH, 10, 125, kLobbyPanelW - 20, 1, 70, 165, 215, 255, false);

    // Create offscreen 32-bit DIB for crisp anti-aliased native game font rendering
    HDC screenDc = GetDC(nullptr);
    HDC memDc = CreateCompatibleDC(screenDc);
    if (screenDc) ReleaseDC(nullptr, screenDc);
    if (!memDc) return false;

    BITMAPINFO bmi = {};
    bmi.bmiHeader.biSize        = sizeof(BITMAPINFOHEADER);
    bmi.bmiHeader.biWidth       = kLobbyPanelW;
    bmi.bmiHeader.biHeight      = -kLobbyPanelH; // top-down
    bmi.bmiHeader.biPlanes      = 1;
    bmi.bmiHeader.biBitCount    = 32;
    bmi.bmiHeader.biCompression = BI_RGB;

    uint32_t* scratchBits = nullptr;
    HBITMAP hBmp = CreateDIBSection(memDc, &bmi, DIB_RGB_COLORS, (void**)&scratchBits, nullptr, 0);
    if (hBmp && scratchBits) {
        HGDIOBJ oldBmp = SelectObject(memDc, hBmp);
        ResolveNativeGameFont(memDc);

        HFONT titleFont = CreateFontW(-13, 0, 0, 0, FW_SEMIBOLD, FALSE, FALSE, FALSE,
            DEFAULT_CHARSET, OUT_DEFAULT_PRECIS, CLIP_DEFAULT_PRECIS, ANTIALIASED_QUALITY,
            DEFAULT_PITCH | FF_SWISS, s_gameFontFace);
        HFONT bodyFont = CreateFontW(-12, 0, 0, 0, FW_NORMAL, FALSE, FALSE, FALSE,
            DEFAULT_CHARSET, OUT_DEFAULT_PRECIS, CLIP_DEFAULT_PRECIS, ANTIALIASED_QUALITY,
            DEFAULT_PITCH | FF_SWISS, s_gameFontFace);
        HFONT footerFont = CreateFontW(-12, 0, 0, 0, FW_SEMIBOLD, FALSE, FALSE, FALSE,
            DEFAULT_CHARSET, OUT_DEFAULT_PRECIS, CLIP_DEFAULT_PRECIS, ANTIALIASED_QUALITY,
            DEFAULT_PITCH | FF_SWISS, s_gameFontFace);

        const wchar_t* title = lb.isPtBr ? L"Filas Battle Royale" : L"Battle Royale Queues";
        DrawGdiTextToBuffer(s_panelPixels, kLobbyPanelW, kLobbyPanelH, memDc, scratchBits, titleFont,
            12, 7, kLobbyPanelW - 24, 18, DT_LEFT | DT_VCENTER, 255, 118, 226, 255, title);

        static const wchar_t* const kModeEn[4] = { L"Solo", L"Duo",    L"Trio", L"Squad" };
        static const wchar_t* const kModePt[4] = { L"Solo", L"Duplas", L"Trio", L"Grupo" };
        static const wchar_t* const kStatEn[4] = { L"Empty", L"Open",   L"Starting",  L"Full"  };
        static const wchar_t* const kStatPt[4] = { L"Vazia", L"Aberta", L"Iniciando", L"Cheia" };
        static const uint8_t kStatRgb[4][3] = {
            { 175, 186, 204 }, // EMPTY
            { 104, 226, 255 }, // WAITING / OPEN
            { 255, 214,  88 }, // STARTING
            { 118, 250, 148 }  // FULL
        };

        for (int i = 0; i < 4; ++i) {
            int rowY = 30 + i * 23;
            bool isMyQueue = (lb.queuedModeIdx == (i + 1));
            const wchar_t* modeLabel = lb.isPtBr ? kModePt[i] : kModeEn[i];
            int stIdx = lb.statuses[i];
            if (stIdx < 0 || stIdx > 3) stIdx = 0;
            const wchar_t* stLabel = lb.isPtBr ? kStatPt[stIdx] : kStatEn[stIdx];

            wchar_t modeBuf[32] = {};
            swprintf_s(modeBuf, 32, L"%ls%ls", isMyQueue ? L"\x25B8 " : L"", modeLabel);
            wchar_t countBuf[32] = {};
            swprintf_s(countBuf, 32, L"%d / %d", lb.counts[i], lb.targets[i]);

            uint8_t lr = isMyQueue ? 255 : 236;
            uint8_t lg = isMyQueue ? 244 : 242;
            uint8_t lbC = isMyQueue ? 156 : 252;

            DrawGdiTextToBuffer(s_panelPixels, kLobbyPanelW, kLobbyPanelH, memDc, scratchBits,
                isMyQueue ? footerFont : bodyFont,
                12, rowY, 92, 18, DT_LEFT | DT_VCENTER, 255, lr, lg, lbC, modeBuf);
            DrawGdiTextToBuffer(s_panelPixels, kLobbyPanelW, kLobbyPanelH, memDc, scratchBits,
                bodyFont,
                98, rowY, 72, 18, DT_CENTER | DT_VCENTER, 245, 222, 232, 245, countBuf);
            DrawGdiTextToBuffer(s_panelPixels, kLobbyPanelW, kLobbyPanelH, memDc, scratchBits,
                bodyFont,
                172, rowY, 80, 18, DT_RIGHT | DT_VCENTER, 255,
                kStatRgb[stIdx][0], kStatRgb[stIdx][1], kStatRgb[stIdx][2], stLabel);
        }

        // Integrated Ping & Online inside the bottom footer of the exact same panel!
        wchar_t pingBuf[32] = {};
        if (lb.pingMs > 0) {
            swprintf_s(pingBuf, 32, L"Ping: %d ms", lb.pingMs);
        } else {
            swprintf_s(pingBuf, 32, L"Ping: -- ms");
        }
        wchar_t onlineBuf[32] = {};
        swprintf_s(onlineBuf, 32, L"Online: %d", lb.onlinePlayers);

        uint8_t pr = 115, pg = 248, pb = 148; // Green < 70ms
        if (lb.pingMs >= 140)      { pr = 255; pg = 108; pb = 108; }
        else if (lb.pingMs >= 70)  { pr = 255; pg = 215; pb = 96;  }

        DrawGdiTextToBuffer(s_panelPixels, kLobbyPanelW, kLobbyPanelH, memDc, scratchBits, footerFont,
            12, 131, 128, 18, DT_LEFT | DT_VCENTER, 255, pr, pg, pb, pingBuf);
        DrawGdiTextToBuffer(s_panelPixels, kLobbyPanelW, kLobbyPanelH, memDc, scratchBits, footerFont,
            134, 131, 118, 18, DT_RIGHT | DT_VCENTER, 250, 232, 242, 255, onlineBuf);

        if (titleFont)  DeleteObject(titleFont);
        if (bodyFont)   DeleteObject(bodyFont);
        if (footerFont) DeleteObject(footerFont);
        SelectObject(memDc, oldBmp);
    }
    if (hBmp) DeleteObject(hBmp);
    DeleteDC(memDc);

    D3DLOCKED_RECT lr = {};
    if (SUCCEEDED(s_lobbySysTex->LockRect(0, &lr, nullptr, 0))) {
        for (int y = 0; y < kLobbyPanelH; ++y) {
            memcpy((BYTE*)lr.pBits + y * lr.Pitch, s_panelPixels + y * kLobbyPanelW, kLobbyPanelW * 4);
        }
        s_lobbySysTex->UnlockRect(0);
        dev->UpdateTexture(s_lobbySysTex, s_lobbyDefTex);
        s_cachedLobby = lb;
        s_hasCachedLobby = true;
        return true;
    }
    return false;
}

static bool RenderLobbyHudOverlay(IDirect3DDevice9* dev, const LobbyHudState& lb, float W, float H) {
    if (!s_hasCachedLobby || !s_lobbyDefTex || s_lobbyTexDev != dev || LobbyStateChanged(s_cachedLobby, lb)) {
        if (!RebuildLobbyPanelTexture(dev, lb)) {
            return false;
        }
    }

    const float panelW = (float)kLobbyPanelW;
    const float panelH = (float)kLobbyPanelH;
    const float panelX = floorf(W - panelW - 14.0f) - 0.5f;
    const float panelY = floorf((H - panelH) * 0.5f) - 0.5f;

    dev->SetTexture(0, s_lobbyDefTex);
    dev->SetTexture(1, nullptr);
    dev->SetTextureStageState(0, D3DTSS_COLOROP,   D3DTOP_SELECTARG1);
    dev->SetTextureStageState(0, D3DTSS_COLORARG1, D3DTA_TEXTURE);
    dev->SetTextureStageState(0, D3DTSS_ALPHAOP,   D3DTOP_SELECTARG1);
    dev->SetTextureStageState(0, D3DTSS_ALPHAARG1, D3DTA_TEXTURE);
    dev->SetTextureStageState(0, D3DTSS_TEXCOORDINDEX, 0);
    dev->SetTextureStageState(0, D3DTSS_TEXTURETRANSFORMFLAGS, D3DTTFF_DISABLE);
    dev->SetTextureStageState(1, D3DTSS_COLOROP, D3DTOP_DISABLE);
    dev->SetTextureStageState(1, D3DTSS_ALPHAOP, D3DTOP_DISABLE);
    dev->SetSamplerState(0, D3DSAMP_MINFILTER, D3DTEXF_POINT);
    dev->SetSamplerState(0, D3DSAMP_MAGFILTER, D3DTEXF_POINT);
    dev->SetSamplerState(0, D3DSAMP_MIPFILTER, D3DTEXF_NONE);
    dev->SetSamplerState(0, D3DSAMP_ADDRESSU, D3DTADDRESS_CLAMP);
    dev->SetSamplerState(0, D3DSAMP_ADDRESSV, D3DTADDRESS_CLAMP);
    dev->SetFVF(BR_FVF_TEX);

    Vertex2DTex v[4] = {
        { panelX,          panelY,          0.0f, 1.0f, 0xFFFFFFFF, 0.0f, 0.0f },
        { panelX + panelW, panelY,          0.0f, 1.0f, 0xFFFFFFFF, 1.0f, 0.0f },
        { panelX,          panelY + panelH, 0.0f, 1.0f, 0xFFFFFFFF, 0.0f, 1.0f },
        { panelX + panelW, panelY + panelH, 0.0f, 1.0f, 0xFFFFFFFF, 1.0f, 1.0f }
    };
    dev->DrawPrimitiveUP(D3DPT_TRIANGLESTRIP, 2, v, sizeof(Vertex2DTex));
    dev->SetTexture(0, nullptr);
    return true;
}

// Called strictly BEFORE UI dialogs & tooltips inside CUIGraphic::Begin2D hook (on BackBuffer only!)
// so EVERY opened game window & tooltip renders ABOVE the Queue HUD, while closing any dialog
// (including Daeva Pass) NEVER disturbs the Lobby HUD lifecycle.
static inline bool RenderLobbyHudPreUi(IDirect3DDevice9* dev) {
    if (!dev) return false;
    if (InterlockedCompareExchange(&s_activeFlag, 0, 0) != 0) return false; // In active match
    if (InterlockedCompareExchange(&s_lobbyActiveFlag, 0, 0) == 0) return false;

    LobbyHudState lb;
    EnterCriticalSection(&s_lock);
    lb = s_lobby;
    LeaveCriticalSection(&s_lock);

    DWORD now = GetTickCount();
    if (!lb.inLobby || (now - lb.lastUpdateTick) > 30000) return false;

    D3DVIEWPORT9 vp = {};
    if (FAILED(dev->GetViewport(&vp)) || vp.Width < 320 || vp.Height < 240) return false;

    IDirect3DStateBlock9* stateBlock = nullptr;
    if (FAILED(dev->CreateStateBlock(D3DSBT_ALL, &stateBlock)) || !stateBlock) return false;
    stateBlock->Capture();

    dev->SetPixelShader(nullptr);
    dev->SetVertexShader(nullptr);
    dev->SetRenderState(D3DRS_ZENABLE, FALSE);
    dev->SetRenderState(D3DRS_ZWRITEENABLE, FALSE);
    dev->SetRenderState(D3DRS_LIGHTING, FALSE);
    dev->SetRenderState(D3DRS_FOGENABLE, FALSE);
    dev->SetRenderState(D3DRS_STENCILENABLE, FALSE);
    dev->SetRenderState(D3DRS_ALPHATESTENABLE, FALSE);
    dev->SetRenderState(D3DRS_CLIPPING, FALSE);
    dev->SetRenderState(D3DRS_CULLMODE, D3DCULL_NONE);
    dev->SetRenderState(D3DRS_COLORWRITEENABLE, 0x0000000Fu);
    dev->SetRenderState(D3DRS_ALPHABLENDENABLE, TRUE);
    dev->SetRenderState(D3DRS_SRCBLEND, D3DBLEND_SRCALPHA);
    dev->SetRenderState(D3DRS_DESTBLEND, D3DBLEND_INVSRCALPHA);
    dev->SetRenderState(D3DRS_SEPARATEALPHABLENDENABLE, FALSE);
    dev->SetRenderState(D3DRS_SCISSORTESTENABLE, FALSE);

    bool drew = RenderLobbyHudOverlay(dev, lb, (float)vp.Width, (float)vp.Height);

    stateBlock->Apply();
    stateBlock->Release();
    return drew;
}

// -------------------------------------------------------------------------
// True 3D In-World Volumetric Storm / Toxic Gas Wall & Environmental Haze
// Rendered inside HookUiBegin2D (AFTER 3D world, BEFORE 2D UI) with hardware
// Z-testing ENABLED (D3DRS_ZENABLE=TRUE, D3DRS_ZWRITEENABLE=FALSE) so
// terrain, cliffs, towers, and buildings naturally occlude the gas wall!
// -------------------------------------------------------------------------
static void Draw3DCylinderLayer(
    IDirect3DDevice9* dev,
    float cx, float cy, float radius,
    float zBottom, float zMid, float zTop,
    int segments,
    float uTiles, float vTiles,
    float uScroll, float vScroll,
    DWORD colBottom, DWORD colMid, DWORD colTop
) {
    if (radius < 1.0f || segments < 16) return;
    if (segments > 96) segments = 96;
    static Vertex3DTex strip[200];
    float step = (2.0f * BR_PI) / (float)segments;

    // Lower band: zBottom -> zMid (dense luminous plasma/toxic gas wall)
    for (int i = 0; i <= segments; ++i) {
        float frac = (float)i / (float)segments;
        float a = frac * 2.0f * BR_PI;
        float wx = cx + cosf(a) * radius;
        float wy = cy + sinf(a) * radius;
        float u  = frac * uTiles + uScroll;
        strip[i * 2]     = { wx, wy, zBottom, colBottom, u, vTiles + vScroll };
        strip[i * 2 + 1] = { wx, wy, zMid,    colMid,    u, vTiles * 0.45f + vScroll };
    }
    dev->DrawPrimitiveUP(D3DPT_TRIANGLESTRIP, segments * 2, strip, sizeof(Vertex3DTex));

    // Upper band: zMid -> zTop (soft volumetric atmospheric fade into sky)
    for (int i = 0; i <= segments; ++i) {
        float frac = (float)i / (float)segments;
        float a = frac * 2.0f * BR_PI;
        float wx = cx + cosf(a) * radius;
        float wy = cy + sinf(a) * radius;
        float u  = frac * uTiles + uScroll;
        strip[i * 2]     = { wx, wy, zMid, colMid, u, vTiles * 0.45f + vScroll };
        strip[i * 2 + 1] = { wx, wy, zTop, colTop, u, vScroll };
    }
    dev->DrawPrimitiveUP(D3DPT_TRIANGLESTRIP, segments * 2, strip, sizeof(Vertex3DTex));
}

static void Draw3DStormCanopySkirt(
    IDirect3DDevice9* dev,
    float cx, float cy, float innerR, float outerR,
    float zPlane, int segments,
    float uTiles, float vTiles,
    float uScroll, float vScroll,
    DWORD colInner, DWORD colOuter
) {
    if (outerR <= innerR + 5.0f || segments < 16) return;
    if (segments > 96) segments = 96;
    static Vertex3DTex strip[200];
    for (int i = 0; i <= segments; ++i) {
        float frac = (float)i / (float)segments;
        float a = frac * 2.0f * BR_PI;
        float ca = cosf(a), sa = sinf(a);
        float u = frac * uTiles + uScroll;
        strip[i * 2]     = { cx + ca * innerR, cy + sa * innerR, zPlane, colInner, u, vScroll };
        strip[i * 2 + 1] = { cx + ca * outerR, cy + sa * outerR, zPlane, colOuter, u, vTiles + vScroll };
    }
    dev->DrawPrimitiveUP(D3DPT_TRIANGLESTRIP, segments * 2, strip, sizeof(Vertex3DTex));
}

static void Draw3DStormOverheadDisc(
    IDirect3DDevice9* dev,
    float cx, float cy, float radius,
    float zPlane, int segments,
    float uScroll, float vScroll,
    DWORD colCenter, DWORD colEdge
) {
    if (radius < 4.0f || segments < 16) return;
    if (segments > 64) segments = 64;
    static Vertex3DTex fan[68];
    fan[0] = { cx, cy, zPlane, colCenter, 0.5f + uScroll, 0.5f + vScroll };
    for (int i = 0; i <= segments; ++i) {
        float a = ((float)i / (float)segments) * 2.0f * BR_PI;
        float ca = cosf(a), sa = sinf(a);
        fan[i + 1] = {
            cx + ca * radius,
            cy + sa * radius,
            zPlane,
            colEdge,
            0.5f + ca * 2.2f + uScroll,
            0.5f + sa * 2.2f + vScroll
        };
    }
    dev->DrawPrimitiveUP(D3DPT_TRIANGLEFAN, segments, fan, sizeof(Vertex3DTex));
}

static inline void RenderVolumetricStormWorld3D(
    IDirect3DDevice9* dev,
    const D3DMATRIX& viewMat,
    const D3DMATRIX& projMat,
    bool hasMatrices
) {
    if (!dev || !hasMatrices) return;
    if (InterlockedCompareExchange(&s_activeFlag, 0, 0) == 0) return;

    TelemetryState st;
    EnterCriticalSection(&s_lock);
    st = s_state;
    LeaveCriticalSection(&s_lock);

    DWORD now = GetTickCount();
    if (!st.active || (now - st.lastUpdateTick) > 10000) return;

    // Smooth per-frame Safe Zone interpolation matching maps & server
    float dtMs = (float)(st.lastUpdateTick > st.prevUpdateTick ? (st.lastUpdateTick - st.prevUpdateTick) : 250);
    if (dtMs < 50.0f) dtMs = 250.0f;
    float alpha = (float)(now - st.lastUpdateTick) / dtMs;
    if (alpha < 0.0f) alpha = 0.0f;
    if (alpha > 1.0f) alpha = 1.0f;

    float smoothX = st.prevCurX + (st.curX - st.prevCurX) * alpha;
    float smoothY = st.prevCurY + (st.curY - st.prevCurY) * alpha;
    float smoothR = st.prevCurR + (st.curR - st.prevCurR) * alpha;
    float animSec = (float)(now % 360000) * 0.001f;

    EnsureBrAssetTextures(dev);

    IDirect3DStateBlock9* stateBlock = nullptr;
    if (FAILED(dev->CreateStateBlock(D3DSBT_ALL, &stateBlock)) || !stateBlock) return;
    stateBlock->Capture();

    D3DMATRIX identity = {};
    identity._11 = 1.0f; identity._22 = 1.0f; identity._33 = 1.0f; identity._44 = 1.0f;

    dev->SetPixelShader(nullptr);
    dev->SetVertexShader(nullptr);
    dev->SetTransform(D3DTS_WORLD, &identity);
    dev->SetTransform(D3DTS_VIEW, &viewMat);
    dev->SetTransform(D3DTS_PROJECTION, &projMat);
    dev->SetFVF(BR_FVF_3D);

    // Hardware depth test ENABLED, depth write DISABLED -> mountains, fortresses & terrain occlude black smoke naturally!
    dev->SetRenderState(D3DRS_ZENABLE, TRUE);
    dev->SetRenderState(D3DRS_ZWRITEENABLE, FALSE);
    dev->SetRenderState(D3DRS_ZFUNC, D3DCMP_LESSEQUAL);
    dev->SetRenderState(D3DRS_LIGHTING, FALSE);
    dev->SetRenderState(D3DRS_FOGENABLE, FALSE);
    dev->SetRenderState(D3DRS_STENCILENABLE, FALSE);
    dev->SetRenderState(D3DRS_ALPHATESTENABLE, FALSE);
    dev->SetRenderState(D3DRS_CULLMODE, D3DCULL_NONE);
    dev->SetRenderState(D3DRS_COLORWRITEENABLE, 0x0000000Fu);
    dev->SetRenderState(D3DRS_ALPHABLENDENABLE, TRUE);
    dev->SetRenderState(D3DRS_SRCBLEND, D3DBLEND_SRCALPHA);
    dev->SetRenderState(D3DRS_DESTBLEND, D3DBLEND_INVSRCALPHA);
    dev->SetRenderState(D3DRS_SEPARATEALPHABLENDENABLE, FALSE);
    dev->SetRenderState(D3DRS_SCISSORTESTENABLE, FALSE);

    if (s_stormWallTex) {
        dev->SetTexture(0, s_stormWallTex);
        dev->SetTexture(1, nullptr);
        dev->SetTextureStageState(0, D3DTSS_COLOROP, D3DTOP_MODULATE);
        dev->SetTextureStageState(0, D3DTSS_COLORARG1, D3DTA_TEXTURE);
        dev->SetTextureStageState(0, D3DTSS_COLORARG2, D3DTA_DIFFUSE);
        dev->SetTextureStageState(0, D3DTSS_ALPHAOP, D3DTOP_MODULATE);
        dev->SetTextureStageState(0, D3DTSS_ALPHAARG1, D3DTA_TEXTURE);
        dev->SetTextureStageState(0, D3DTSS_ALPHAARG2, D3DTA_DIFFUSE);
        dev->SetTextureStageState(0, D3DTSS_TEXCOORDINDEX, 0);
        dev->SetTextureStageState(0, D3DTSS_TEXTURETRANSFORMFLAGS, D3DTTFF_DISABLE);
        dev->SetTextureStageState(1, D3DTSS_COLOROP, D3DTOP_DISABLE);
        dev->SetTextureStageState(1, D3DTSS_ALPHAOP, D3DTOP_DISABLE);
        dev->SetSamplerState(0, D3DSAMP_MINFILTER, D3DTEXF_LINEAR);
        dev->SetSamplerState(0, D3DSAMP_MAGFILTER, D3DTEXF_LINEAR);
        dev->SetSamplerState(0, D3DSAMP_MIPFILTER, D3DTEXF_NONE);
        dev->SetSamplerState(0, D3DSAMP_ADDRESSU, D3DTADDRESS_WRAP);
        dev->SetSamplerState(0, D3DSAMP_ADDRESSV, D3DTADDRESS_WRAP);
    } else {
        dev->SetTexture(0, nullptr);
        dev->SetTextureStageState(0, D3DTSS_COLOROP, D3DTOP_SELECTARG1);
        dev->SetTextureStageState(0, D3DTSS_COLORARG1, D3DTA_DIFFUSE);
        dev->SetTextureStageState(0, D3DTSS_ALPHAOP, D3DTOP_SELECTARG1);
        dev->SetTextureStageState(0, D3DTSS_ALPHAARG1, D3DTA_DIFFUSE);
    }

    float zBottom = st.pz - 220.0f;
    if (zBottom > 0.0f) zBottom = 0.0f;
    float zMid = st.pz + 195.0f;
    float zTop = st.pz + 580.0f;
    if (zTop < 820.0f) zTop = 820.0f;

    // Official AION_BG_OpacityShift black-smoke vertical scroll cadence (shiftspeedY = -0.20)
    // adapted across staggered volumetric depth layers for thick, rolling, non-flat dark gas!
    bool isShrinking = (strcmp(st.phaseState, "SHRINKING") == 0 || strcmp(st.phaseState, "FINAL_CLOSING") == 0);
    float pulse = 0.92f + 0.08f * sinf(animSec * (isShrinking ? 3.2f : 1.6f));

    if (smoothR >= 2.0f) {
        float uTiles = smoothR * 0.055f;
        if (uTiles < 10.0f) uTiles = 10.0f;
        if (uTiles > 110.0f) uTiles = 110.0f;

        // 5 staggered concentric billowing black-smoke fronts (outer -> inner back-to-front order)
        // Gives rich 3D depth & billowing parallax instead of a thin flat plane!
        struct SmokeShell {
            float radiusOff;
            float uMul;
            float vTiles;
            float uSpeed;
            float vSpeed; // centered around official shiftspeedY = -0.20
            float zMidOff;
            float zTopOff;
            BYTE  aBot, aMid;
            BYTE  r, g, b;
        };
        const SmokeShell kShells[5] = {
            // Deep back obsidian bank @ R+96m (solid dark wall mass behind front)
            { 96.0f, 0.58f, 2.2f,  0.012f, -0.14f,  75.0f, 120.0f, 232, 198,  8,  9, 13 },
            // Heavy core smoke body @ R+52m
            { 52.0f, 0.72f, 2.7f, -0.018f, -0.18f,  48.0f,  85.0f, 224, 186, 12, 14, 18 },
            // Mid billowing plume @ R+24m (counter-drift for dense volumetric depth)
            { 24.0f, 0.92f, 3.2f,  0.026f, -0.23f,  22.0f,  45.0f, 208, 168, 18, 20, 26 },
            // Near leading smoke billows @ R+9m
            {  9.0f, 1.15f, 3.8f, -0.032f, -0.17f,   6.0f,  15.0f, 192, 148, 24, 27, 34 },
            // Exact Safe Zone boundary front @ R+0m (clear ash-charcoal edge for crisp spatial readability)
            {  0.0f, 1.40f, 4.4f,  0.038f, -0.20f, -12.0f, -35.0f,
              (BYTE)(isShrinking ? 196 : 178),
              (BYTE)(isShrinking ? 146 : 128),
              (BYTE)(isShrinking ? 52 : 36),
              (BYTE)(isShrinking ? 38 : 42),
              (BYTE)(isShrinking ? 44 : 52) }
        };

        for (int i = 0; i < 5; ++i) {
            const SmokeShell& sh = kShells[i];
            BYTE aBot = (BYTE)((float)sh.aBot * pulse);
            BYTE aMid = (BYTE)((float)sh.aMid * pulse);
            Draw3DCylinderLayer(
                dev, smoothX, smoothY, smoothR + sh.radiusOff,
                zBottom, zMid + sh.zMidOff, zTop + sh.zTopOff, 84,
                uTiles * sh.uMul, sh.vTiles,
                animSec * sh.uSpeed, animSec * sh.vSpeed,
                D3DCOLOR_ARGB(aBot, sh.r, sh.g, sh.b),
                D3DCOLOR_ARGB(aMid, sh.r, sh.g, sh.b),
                D3DCOLOR_ARGB(0,    sh.r, sh.g, sh.b)
            );
        }

        // 3 stacked horizontal rolling black-smoke canopies blanketing the ENTIRE gas-dominated territory
        // (visible from elevated hills, terrain, and the Battle Bus overhead!)
        Draw3DStormCanopySkirt(
            dev, smoothX, smoothY, smoothR, smoothR + 480.0f, st.pz - 1.5f, 72,
            24.0f, 6.5f, animSec * 0.028f, -animSec * 0.16f,
            D3DCOLOR_ARGB((BYTE)(185.0f * pulse), 14, 16, 20),
            D3DCOLOR_ARGB((BYTE)(140.0f * pulse),  8,  9, 12)
        );
        Draw3DStormCanopySkirt(
            dev, smoothX, smoothY, smoothR + 5.0f, smoothR + 480.0f, st.pz + 15.0f, 72,
            19.0f, 5.2f, -animSec * 0.022f, -animSec * 0.20f,
            D3DCOLOR_ARGB((BYTE)(155.0f * pulse), 18, 20, 26),
            D3DCOLOR_ARGB((BYTE)(112.0f * pulse), 10, 11, 15)
        );
        Draw3DStormCanopySkirt(
            dev, smoothX, smoothY, smoothR + 14.0f, smoothR + 500.0f, st.pz + 42.0f, 72,
            14.0f, 4.0f, animSec * 0.016f, -animSec * 0.13f,
            D3DCOLOR_ARGB((BYTE)(118.0f * pulse), 22, 25, 32),
            D3DCOLOR_ARGB(0, 10, 12, 16)
        );
    }

    // Dense 3D camera-enclosing volumetric black-smoke immersion when approaching (<32m) or inside the gas!
    // Keeps a clear ~7.5m close-range combat radius while completely filling surrounding environment & sky.
    float distOutside = sqrtf((st.px - smoothX) * (st.px - smoothX) + (st.py - smoothY) * (st.py - smoothY)) - smoothR;
    if (!st.onboardBus && (st.inStorm || distOutside > -32.0f)) {
        float prox = (distOutside + 32.0f) / 56.0f;
        if (prox < 0.0f) prox = 0.0f;
        if (prox > 1.0f) prox = 1.0f;
        if (st.inStorm && prox < 0.58f) prox = 0.58f;
        float expBoost = st.exposureSec / 22.0f;
        if (expBoost > 0.35f) expBoost = 0.35f;
        float density = prox * (0.76f + expBoost);
        if (density > 1.0f) density = 1.0f;

        // 4 concentric billowing black-smoke cylinders surrounding the player (7.5m, 15.5m, 27m, 44m)
        const float shellRadii[4]  = {  7.5f,  15.5f,  27.0f,  44.0f };
        const float shellUSpd[4]   = {  0.075f, -0.055f, 0.040f, -0.028f };
        const float shellVSpd[4]   = { -0.22f, -0.18f, -0.24f, -0.15f };
        const float shellAlpha[4]  = {  64.0f, 118.0f, 156.0f, 188.0f };
        const BYTE  shellRgb[4][3] = { { 26, 29, 36 }, { 18, 20, 26 }, { 13, 15, 20 }, { 9, 10, 14 } };

        for (int s = 0; s < 4; ++s) {
            float aBotF = shellAlpha[s] * 1.12f * density;
            float aMidF = shellAlpha[s] * density;
            if (aBotF > 235.0f) aBotF = 235.0f;
            if (aMidF > 220.0f) aMidF = 220.0f;
            Draw3DCylinderLayer(
                dev, st.px, st.py, shellRadii[s],
                st.pz - 14.0f, st.pz + 18.0f, st.pz + 54.0f, 36,
                4.0f + (float)s * 2.2f, 2.0f,
                animSec * shellUSpd[s], animSec * shellVSpd[s],
                D3DCOLOR_ARGB((BYTE)aBotF, shellRgb[s][0], shellRgb[s][1], shellRgb[s][2]),
                D3DCOLOR_ARGB((BYTE)aMidF, shellRgb[s][0], shellRgb[s][1], shellRgb[s][2]),
                D3DCOLOR_ARGB(0,           shellRgb[s][0], shellRgb[s][1], shellRgb[s][2])
            );
        }

        // Overhead rolling dark-smoke canopy when inside the gas (fills sky view cleanly)
        if (st.inStorm || distOutside > -8.0f) {
            float skyD = st.inStorm ? density : ((distOutside + 8.0f) / 14.0f) * 0.65f;
            if (skyD > 1.0f) skyD = 1.0f;
            if (skyD > 0.05f) {
                Draw3DStormOverheadDisc(
                    dev, st.px, st.py, 58.0f, st.pz + 19.0f, 36,
                    animSec * 0.035f, -animSec * 0.18f,
                    D3DCOLOR_ARGB((BYTE)(162.0f * skyD), 12, 14, 18),
                    D3DCOLOR_ARGB(0, 8, 9, 13)
                );
            }
        }
    }

    stateBlock->Apply();
    stateBlock->Release();
}

// -------------------------------------------------------------------------
// World -> Native Aion Map Screen Projections (M, N, and Circular Radar)
// -------------------------------------------------------------------------
static bool ClipSegmentToCircle(float& x1, float& y1, float& x2, float& y2, float cx, float cy, float r) {
    float dx = x2 - x1;
    float dy = y2 - y1;
    float fx = x1 - cx;
    float fy = y1 - cy;
    float a = dx * dx + dy * dy;
    if (a < 1e-6f) return (fx * fx + fy * fy) <= r * r;
    float b = 2.0f * (fx * dx + fy * dy);
    float c = fx * fx + fy * fy - r * r;
    float disc = b * b - 4.0f * a * c;
    if (disc < 0.0f) return false;
    float sq = sqrtf(disc);
    float t0 = (-b - sq) / (2.0f * a);
    float t1 = (-b + sq) / (2.0f * a);
    if (t1 < 0.0f || t0 > 1.0f) return false;
    if (t0 < 0.0f) t0 = 0.0f;
    if (t1 > 1.0f) t1 = 1.0f;
    float nx1 = x1 + dx * t0, ny1 = y1 + dy * t0;
    float nx2 = x1 + dx * t1, ny2 = y1 + dy * t1;
    x1 = nx1; y1 = ny1; x2 = nx2; y2 = ny2;
    return true;
}

static void DrawThickLineClipped(
    IDirect3DDevice9* dev,
    float x1, float y1, float x2, float y2,
    float thickness, DWORD col,
    bool clipCircle, float clipCx, float clipCy, float clipR
) {
    if (clipCircle) {
        if (!ClipSegmentToCircle(x1, y1, x2, y2, clipCx, clipCy, clipR)) return;
    }
    DrawThickLine(dev, x1, y1, x2, y2, thickness, col);
}

static void DrawCircleSolidClipped(
    IDirect3DDevice9* dev, float cx, float cy, float r, float thickness, DWORD col, int segments,
    bool clipCircle, float clipCx, float clipCy, float clipR
) {
    if (r <= 1.0f) return;
    if (segments > 96) segments = 96;
    float step = (2.0f * BR_PI) / (float)segments;
    for (int i = 0; i < segments; i++) {
        float a0 = i * step;
        float a1 = (i + 1) * step;
        DrawThickLineClipped(
            dev,
            cx + cosf(a0) * r, cy + sinf(a0) * r,
            cx + cosf(a1) * r, cy + sinf(a1) * r,
            thickness, col, clipCircle, clipCx, clipCy, clipR
        );
    }
}

static void DrawCircleDashedClipped(
    IDirect3DDevice9* dev, float cx, float cy, float r, float thickness, DWORD col, int dashes, float phaseAngle,
    bool clipCircle, float clipCx, float clipCy, float clipR
) {
    if (r <= 1.0f) return;
    if (dashes < 8) dashes = 8;
    float fullStep = (2.0f * BR_PI) / (float)dashes;
    float dashArc = fullStep * 0.56f;
    for (int i = 0; i < dashes; i++) {
        float a0 = phaseAngle + i * fullStep;
        float a1 = a0 + dashArc;
        float am = a0 + dashArc * 0.5f;
        DrawThickLineClipped(dev, cx + cosf(a0) * r, cy + sinf(a0) * r, cx + cosf(am) * r, cy + sinf(am) * r,
            thickness, col, clipCircle, clipCx, clipCy, clipR);
        DrawThickLineClipped(dev, cx + cosf(am) * r, cy + sinf(am) * r, cx + cosf(a1) * r, cy + sinf(a1) * r,
            thickness, col, clipCircle, clipCx, clipCy, clipR);
    }
}

static void DrawDashedLineClipped(
    IDirect3DDevice9* dev, float x1, float y1, float x2, float y2,
    float dashLen, float gapLen, float thickness, DWORD col,
    bool clipCircle, float clipCx, float clipCy, float clipR
) {
    float dx = x2 - x1;
    float dy = y2 - y1;
    float dist = sqrtf(dx * dx + dy * dy);
    if (dist < 1.0f) return;
    float ux = dx / dist;
    float uy = dy / dist;
    float pos = 0.0f;
    while (pos < dist) {
        float end = pos + dashLen;
        if (end > dist) end = dist;
        DrawThickLineClipped(dev, x1 + ux * pos, y1 + uy * pos, x1 + ux * end, y1 + uy * end,
            thickness, col, clipCircle, clipCx, clipCy, clipR);
        pos += dashLen + gapLen;
    }
}

static void DrawBusMarkerIcon(IDirect3DDevice9* dev, float bx, float by, float halfSz) {
    if (s_busMarkerTex) {
        dev->SetTexture(0, s_busMarkerTex);
        dev->SetTextureStageState(0, D3DTSS_COLOROP, D3DTOP_SELECTARG1);
        dev->SetTextureStageState(0, D3DTSS_COLORARG1, D3DTA_TEXTURE);
        dev->SetTextureStageState(0, D3DTSS_ALPHAOP, D3DTOP_SELECTARG1);
        dev->SetTextureStageState(0, D3DTSS_ALPHAARG1, D3DTA_TEXTURE);
        dev->SetSamplerState(0, D3DSAMP_MINFILTER, D3DTEXF_LINEAR);
        dev->SetSamplerState(0, D3DSAMP_MAGFILTER, D3DTEXF_LINEAR);
        dev->SetFVF(BR_FVF_TEX);
        Vertex2DTex v[4] = {
            { bx - halfSz, by - halfSz, 0.0f, 1.0f, 0xFFFFFFFF, 0.0f, 0.0f },
            { bx + halfSz, by - halfSz, 0.0f, 1.0f, 0xFFFFFFFF, 1.0f, 0.0f },
            { bx - halfSz, by + halfSz, 0.0f, 1.0f, 0xFFFFFFFF, 0.0f, 1.0f },
            { bx + halfSz, by + halfSz, 0.0f, 1.0f, 0xFFFFFFFF, 1.0f, 1.0f }
        };
        dev->DrawPrimitiveUP(D3DPT_TRIANGLESTRIP, 2, v, sizeof(Vertex2DTex));
        dev->SetTexture(0, nullptr);
        dev->SetFVF(BR_FVF);
    } else {
        DrawFilledRect(dev, bx - halfSz * 0.7f, by - halfSz * 0.7f, halfSz * 1.4f, halfSz * 1.4f, D3DCOLOR_ARGB(255, 255, 210, 50));
    }
}

static void DrawSafeZoneAndBusOnMapRect(
    IDirect3DDevice9* dev,
    const TelemetryState& st,
    float curX, float curY, float curR,
    float mapLeft, float mapTop, float mapW, float mapH,
    float worldOriginX, float worldOriginY, float worldSpan,
    float animPhase,
    bool drawFullStyle,
    bool clipCircle
) {
    float scaleX = mapW / (worldSpan > 1.0f ? worldSpan : 3072.0f);
    float scaleY = mapH / (worldSpan > 1.0f ? worldSpan : 3072.0f);
    float scaleAvg = 0.5f * (scaleX + scaleY);
    auto toScreenX = [&](float wx) { return mapLeft + (wx - worldOriginX) * scaleX; };
    auto toScreenY = [&](float wy) { return mapTop + mapH - (wy - worldOriginY) * scaleY; };

    float clipCx = mapLeft + mapW * 0.5f;
    float clipCy = mapTop + mapH * 0.5f;
    float clipR  = (mapW < mapH ? mapW : mapH) * 0.475f; // Strictly inside circular radar bezel!

    RECT clipRect = {
        (LONG)floorf(mapLeft),
        (LONG)floorf(mapTop),
        (LONG)ceilf(mapLeft + mapW),
        (LONG)ceilf(mapTop + mapH)
    };
    dev->SetRenderState(D3DRS_SCISSORTESTENABLE, TRUE);
    dev->SetScissorRect(&clipRect);
    dev->SetTexture(0, nullptr);
    dev->SetFVF(BR_FVF);

    float scCurX = toScreenX(curX);
    float scCurY = toScreenY(curY);
    float scCurR = curR * scaleAvg;

    float scNxtX = toScreenX(st.nxtX);
    float scNxtY = toScreenY(st.nxtY);
    float scNxtR = st.nxtR * scaleAvg;

    // 1. Dark-smoke storm exterior tint (rectangular maps M/N use scissor-clipped storm ring; circular radar skips outer box bleed!)
    if (!clipCircle) {
        DrawStormExteriorRing(dev, scCurX, scCurY, scCurR, (mapW + mapH) * 1.1f, D3DCOLOR_ARGB(108, 12, 14, 20), 64);
    }

    // 2. Current Safe Zone solid glowing ring (crisp cyan while waiting, intense crimson-amber while closing)
    bool isShrinking = (strcmp(st.phaseState, "SHRINKING") == 0 || strcmp(st.phaseState, "FINAL_CLOSING") == 0);
    DWORD curColor = isShrinking ? D3DCOLOR_ARGB(245, 255, 92, 72) : D3DCOLOR_ARGB(240, 70, 220, 255);
    DrawCircleSolidClipped(dev, scCurX, scCurY, scCurR, drawFullStyle ? 2.4f : 1.7f, curColor, 72,
        clipCircle, clipCx, clipCy, clipR);

    // 3. Next Safe Zone animated DASHED circle
    if (scNxtR > 1.5f) {
        DrawCircleDashedClipped(dev, scNxtX, scNxtY, scNxtR, drawFullStyle ? 2.2f : 1.5f,
            D3DCOLOR_ARGB(245, 255, 255, 255), drawFullStyle ? 36 : 24, animPhase * 0.25f,
            clipCircle, clipCx, clipCy, clipR);
    }

    // 4. Dashed guidance line from player to nearest next Safe Zone edge when outside next zone
    float scPx = toScreenX(st.px);
    float scPy = toScreenY(st.py);
    float dxNxt = st.nxtX - st.px;
    float dyNxt = st.nxtY - st.py;
    float distNxt = sqrtf(dxNxt * dxNxt + dyNxt * dyNxt);
    if (distNxt > st.nxtR + 5.0f && distNxt > 1.0f) {
        float edgeWx = st.nxtX - (dxNxt / distNxt) * st.nxtR;
        float edgeWy = st.nxtY - (dyNxt / distNxt) * st.nxtR;
        DrawDashedLineClipped(dev, scPx, scPy, toScreenX(edgeWx), toScreenY(edgeWy),
            drawFullStyle ? 8.0f : 5.0f, drawFullStyle ? 5.0f : 3.5f,
            drawFullStyle ? 1.9f : 1.3f, D3DCOLOR_ARGB(225, 255, 232, 110),
            clipCircle, clipCx, clipCy, clipR);
    }

    // 5. Battle Bus route dashed chord + live bus icon marker
    if (st.busActive) {
        DrawDashedLineClipped(dev, toScreenX(st.busSX), toScreenY(st.busSY), toScreenX(st.busEX), toScreenY(st.busEY),
            10.0f, 6.0f, drawFullStyle ? 2.4f : 1.6f, D3DCOLOR_ARGB(235, 80, 195, 255),
            clipCircle, clipCx, clipCy, clipR);
        float bx = toScreenX(st.busCX);
        float by = toScreenY(st.busCY);
        bool inClip = !clipCircle || (((bx - clipCx) * (bx - clipCx) + (by - clipCy) * (by - clipCy)) <= (clipR - 6.0f) * (clipR - 6.0f));
        if (inClip) {
            DrawBusMarkerIcon(dev, bx, by, drawFullStyle ? 11.0f : 7.5f);
        }
    }

    dev->SetRenderState(D3DRS_SCISSORTESTENABLE, FALSE);
}

static inline void RenderBattleRoyaleOverlay(IDirect3DDevice9* dev, bool allowLobbyFallback = false) {
    const bool matchActive = InterlockedCompareExchange(&s_activeFlag, 0, 0) != 0;
    const bool lobbyActive = allowLobbyFallback && (InterlockedCompareExchange(&s_lobbyActiveFlag, 0, 0) != 0);
    // Fast-path: 100% zero overhead outside Battle Royale (GameForge, Remake, Login)
    if (!dev || (!matchActive && !lobbyActive)) {
        return;
    }

    TelemetryState st;
    LobbyHudState lb;
    EnterCriticalSection(&s_lock);
    st = s_state;
    lb = s_lobby;
    LeaveCriticalSection(&s_lock);

    DWORD now = GetTickCount();
    const bool showMatch = st.active && (now - st.lastUpdateTick) <= 10000;
    const bool showLobby = allowLobbyFallback && !showMatch && lb.inLobby && (now - lb.lastUpdateTick) <= 30000;
    if (!showMatch && !showLobby) {
        return;
    }

    D3DVIEWPORT9 vp = {};
    if (FAILED(dev->GetViewport(&vp)) || vp.Width < 320 || vp.Height < 240) {
        return;
    }

    IDirect3DStateBlock9* stateBlock = nullptr;
    if (FAILED(dev->CreateStateBlock(D3DSBT_ALL, &stateBlock)) || !stateBlock) {
        return;
    }
    stateBlock->Capture();

    dev->SetPixelShader(nullptr);
    dev->SetVertexShader(nullptr);
    dev->SetTexture(0, nullptr);
    dev->SetTexture(1, nullptr);
    dev->SetFVF(BR_FVF);
    dev->SetRenderState(D3DRS_ZENABLE, FALSE);
    dev->SetRenderState(D3DRS_ZWRITEENABLE, FALSE);
    dev->SetRenderState(D3DRS_LIGHTING, FALSE);
    dev->SetRenderState(D3DRS_FOGENABLE, FALSE);
    dev->SetRenderState(D3DRS_STENCILENABLE, FALSE);
    dev->SetRenderState(D3DRS_ALPHATESTENABLE, FALSE);
    dev->SetRenderState(D3DRS_CLIPPING, FALSE);
    dev->SetRenderState(D3DRS_CULLMODE, D3DCULL_NONE);
    dev->SetRenderState(D3DRS_COLORWRITEENABLE, 0x0000000Fu);
    dev->SetRenderState(D3DRS_ALPHABLENDENABLE, TRUE);
    dev->SetRenderState(D3DRS_SRCBLEND, D3DBLEND_SRCALPHA);
    dev->SetRenderState(D3DRS_DESTBLEND, D3DBLEND_INVSRCALPHA);
    dev->SetRenderState(D3DRS_SEPARATEALPHABLENDENABLE, FALSE);
    dev->SetRenderState(D3DRS_SCISSORTESTENABLE, FALSE);

    float W = (float)vp.Width;
    float H = (float)vp.Height;

    if (showLobby) {
        RenderLobbyHudOverlay(dev, lb, W, H);
        stateBlock->Apply();
        stateBlock->Release();
        return;
    }

    EnsureBrAssetTextures(dev);

    // Smooth per-frame interpolation between telemetry snapshots (250ms -> silky 60+ FPS shrink!)
    float dtMs = (float)(st.lastUpdateTick > st.prevUpdateTick ? (st.lastUpdateTick - st.prevUpdateTick) : 250);
    if (dtMs < 50.0f) dtMs = 250.0f;
    float alpha = (float)(now - st.lastUpdateTick) / dtMs;
    if (alpha < 0.0f) alpha = 0.0f;
    if (alpha > 1.0f) alpha = 1.0f;

    float smoothX = st.prevCurX + (st.curX - st.prevCurX) * alpha;
    float smoothY = st.prevCurY + (st.curY - st.prevCurY) * alpha;
    float smoothR = st.prevCurR + (st.curR - st.prevCurR) * alpha;
    float animSec = (float)(now % 60000) * 0.001f;

    // 1. Dense billowing black-smoke screen immersion when approaching (<18m) or inside the gas (coupled with 3D world black smoke!)
    float distOutside2D = sqrtf((st.px - smoothX) * (st.px - smoothX) + (st.py - smoothY) * (st.py - smoothY)) - smoothR;
    if (!st.onboardBus && (st.inStorm || distOutside2D > -18.0f)) {
        float enterFrac = (distOutside2D + 18.0f) / 34.0f;
        if (enterFrac < 0.0f) enterFrac = 0.0f;
        if (enterFrac > 1.0f) enterFrac = 1.0f;
        if (st.inStorm && enterFrac < 0.65f) enterFrac = 0.65f;
        float expRamp = 0.72f + (st.exposureSec / 28.0f);
        if (expRamp > 1.0f) expRamp = 1.0f;
        float breath = 0.90f + 0.10f * sinf(animSec * 2.6f);
        float intensity = enterFrac * expRamp * breath;

        dev->SetTextureStageState(0, D3DTSS_COLOROP, D3DTOP_MODULATE);
        dev->SetTextureStageState(0, D3DTSS_COLORARG1, D3DTA_TEXTURE);
        dev->SetTextureStageState(0, D3DTSS_COLORARG2, D3DTA_DIFFUSE);
        dev->SetTextureStageState(0, D3DTSS_ALPHAOP, D3DTOP_MODULATE);
        dev->SetTextureStageState(0, D3DTSS_ALPHAARG1, D3DTA_TEXTURE);
        dev->SetTextureStageState(0, D3DTSS_ALPHAARG2, D3DTA_DIFFUSE);
        dev->SetSamplerState(0, D3DSAMP_MINFILTER, D3DTEXF_LINEAR);
        dev->SetSamplerState(0, D3DSAMP_MAGFILTER, D3DTEXF_LINEAR);
        dev->SetFVF(BR_FVF_TEX);

        // Pass A: radial obsidian-smoke edge vignette (keeps center sightline readable for combat)
        if (s_stormVignetteTex) {
            BYTE vigA = (BYTE)(178.0f * intensity);
            DWORD vigCol = D3DCOLOR_ARGB(vigA, 255, 255, 255);
            dev->SetTexture(0, s_stormVignetteTex);
            dev->SetSamplerState(0, D3DSAMP_ADDRESSU, D3DTADDRESS_CLAMP);
            dev->SetSamplerState(0, D3DSAMP_ADDRESSV, D3DTADDRESS_CLAMP);
            Vertex2DTex fv[4] = {
                { 0.0f, 0.0f, 0.0f, 1.0f, vigCol, 0.0f, 0.0f },
                { W,    0.0f, 0.0f, 1.0f, vigCol, 1.0f, 0.0f },
                { 0.0f, H,    0.0f, 1.0f, vigCol, 0.0f, 1.0f },
                { W,    H,    0.0f, 1.0f, vigCol, 1.0f, 1.0f }
            };
            dev->DrawPrimitiveUP(D3DPT_TRIANGLESTRIP, 2, fv, sizeof(Vertex2DTex));
        }

        // Pass B: animated upward-rising billowing black smoke wisps across the viewport (official shiftspeedY = -0.20)
        if (s_stormWallTex && st.inStorm) {
            BYTE wispA = (BYTE)(72.0f * intensity);
            DWORD wispCol = D3DCOLOR_ARGB(wispA, 14, 16, 22);
            float uOff = animSec * 0.045f;
            float vOff = -animSec * 0.20f;
            dev->SetTexture(0, s_stormWallTex);
            dev->SetSamplerState(0, D3DSAMP_ADDRESSU, D3DTADDRESS_WRAP);
            dev->SetSamplerState(0, D3DSAMP_ADDRESSV, D3DTADDRESS_WRAP);
            Vertex2DTex wv[4] = {
                { 0.0f, 0.0f, 0.0f, 1.0f, wispCol, uOff,        vOff        },
                { W,    0.0f, 0.0f, 1.0f, wispCol, uOff + 2.4f, vOff        },
                { 0.0f, H,    0.0f, 1.0f, wispCol, uOff,        vOff + 1.8f },
                { W,    H,    0.0f, 1.0f, wispCol, uOff + 2.4f, vOff + 1.8f }
            };
            dev->DrawPrimitiveUP(D3DPT_TRIANGLESTRIP, 2, wv, sizeof(Vertex2DTex));
        }
        dev->SetTexture(0, nullptr);
        dev->SetFVF(BR_FVF);
    }

    // 2. Query Aion's REAL native Radar (0x0E), Full Map M (0xBB), and Transparent Map N (0xBC)!
    BrNativeMapRect rcRadar = {}, rcMapM = {}, rcMapN = {};
    int isFullMapN = 0;
    BrQueryNativeMapRects(&rcRadar, &rcMapM, &rcMapN, &isFullMapN);

    // 2a. Native Circular Radar (strictly circular-clipped inside DlgRadar::radar_wnd!)
    float panelAnchorX = W - 220.0f;
    float panelAnchorY = 206.0f;
    float panelAnchorW = 206.0f;
    if (rcRadar.visible) {
        float miniSpan = 1100.0f;
        DrawSafeZoneAndBusOnMapRect(
            dev, st, smoothX, smoothY, smoothR,
            rcRadar.x, rcRadar.y, rcRadar.w, rcRadar.h,
            st.px - miniSpan * 0.5f, st.py - miniSpan * 0.5f, miniSpan,
            animSec, false, true
        );
        panelAnchorW = rcRadar.w + 30.0f;
        if (panelAnchorW < 196.0f) panelAnchorW = 196.0f;
        panelAnchorX = (rcRadar.x + rcRadar.w) - panelAnchorW;
        if (panelAnchorX + panelAnchorW > W - 8.0f) panelAnchorX = W - panelAnchorW - 8.0f;
        panelAnchorY = rcRadar.y + rcRadar.h + 10.0f;
    }

    // 2b. Native Transparent Map (N) — DlgTransparentMap::mapctrl / full_mapctrl ([0..worldSize])
    if (rcMapN.visible) {
        DrawSafeZoneAndBusOnMapRect(
            dev, st, smoothX, smoothY, smoothR,
            rcMapN.x, rcMapN.y, rcMapN.w, rcMapN.h,
            0.0f, 0.0f, st.worldSize,
            animSec, isFullMapN != 0, false
        );
    }

    // 2c. Native Full Map (M) — DlgNewMap::mapctrl ([0..worldSize], ZERO fake purple box!)
    if (rcMapM.visible) {
        DrawSafeZoneAndBusOnMapRect(
            dev, st, smoothX, smoothY, smoothR,
            rcMapM.x, rcMapM.y, rcMapM.w, rcMapM.h,
            0.0f, 0.0f, st.worldSize,
            animSec, true, false
        );
    }

    // 3. Compact Match Status Panel cleanly anchored beneath native Radar
    float hudX = panelAnchorX;
    float hudY = panelAnchorY;
    float hudW = panelAnchorW;
    float hudH = 82.0f;
    DrawFilledRect(dev, hudX, hudY, hudW, hudH, D3DCOLOR_ARGB(172, 12, 16, 28));
    DrawFilledRect(dev, hudX, hudY, hudW, 2.0f, st.inStorm ? D3DCOLOR_ARGB(255, 200, 60, 255) : D3DCOLOR_ARGB(255, 70, 205, 255));

    char line1[64], line2[64], line3[64], line4[64];
    int pm = st.phaseRem / 60, ps = st.phaseRem % 60;
    int mm = st.matchRem / 60, ms = st.matchRem % 60;
    _snprintf_s(line1, sizeof(line1), _TRUNCATE, "FASE %d/%d  %s", st.phase, st.totalPhases, st.phaseState);
    _snprintf_s(line2, sizeof(line2), _TRUNCATE, "ZONA %02d:%02d | PART %02d:%02d", pm, ps, mm, ms);
    _snprintf_s(line3, sizeof(line3), _TRUNCATE, "VIVOS %d/%d | DPS %d", st.alive, st.total, st.stormDps);
    _snprintf_s(line4, sizeof(line4), _TRUNCATE, "KILLS %d | SQUAD %d", st.kills, st.squadKills);

    DrawHudText(dev, hudX + 8.0f, hudY + 8.0f, 1.35f,
        st.inStorm ? D3DCOLOR_ARGB(255, 255, 110, 255) : D3DCOLOR_ARGB(255, 110, 225, 255), line1);
    DrawHudText(dev, hudX + 8.0f, hudY + 26.0f, 1.3f, D3DCOLOR_ARGB(255, 240, 244, 255), line2);
    DrawHudText(dev, hudX + 8.0f, hudY + 44.0f, 1.3f, D3DCOLOR_ARGB(255, 255, 225, 115), line3);
    DrawHudText(dev, hudX + 8.0f, hudY + 62.0f, 1.3f, D3DCOLOR_ARGB(255, 145, 255, 170), line4);

    // 4. Prioritized non-overlapping center top alert banner (or onboard Battle Bus jump prompt)
    const char* activeBanner = st.banner[0] != '\0'
        ? st.banner
        : (st.onboardBus ? "ONIBUS DE BATALHA - PRESSIONE ESPACO PARA SALTAR!" : "");
    if (activeBanner[0] != '\0') {
        size_t len = strlen(activeBanner);
        float textW = (float)len * 6.0f * 1.6f;
        float bw = textW + 28.0f;
        float bx = (W - bw) * 0.5f;
        float by = 52.0f;
        DrawFilledRect(dev, bx, by, bw, 28.0f, D3DCOLOR_ARGB(185, 18, 12, 34));
        DrawFilledRect(dev, bx, by, bw, 2.0f, D3DCOLOR_ARGB(255, 210, 95, 255));
        DrawHudText(dev, bx + 14.0f, by + 8.0f, 1.6f, D3DCOLOR_ARGB(255, 255, 242, 165), activeBanner);
    }

    stateBlock->Apply();
    stateBlock->Release();
}

} // namespace BrHud

// Cross-TU entry points invoked by battle-royale/sync/br_template_sync.h & br_module.h
void BrHudSetServerActive(bool active) {
    InterlockedExchange(&BrHud::s_brServerActiveHud, active ? 1 : 0);
}

void BrHudUpdateLobbyState(
    bool inLobby, bool isPtBr, int onlinePlayers, int pingMs, int queuedModeIdx,
    const int* counts, const int* targets, const int* statuses
) {
    if (InterlockedCompareExchange(&BrHud::s_initialized, 0, 0) == 0) {
        BrHud::InstallBattleRoyaleHud();
    }
    EnterCriticalSection(&BrHud::s_lock);
    BrHud::s_lobby.inLobby = inLobby;
    BrHud::s_lobby.isPtBr = isPtBr;
    BrHud::s_lobby.onlinePlayers = onlinePlayers;
    BrHud::s_lobby.pingMs = pingMs;
    BrHud::s_lobby.queuedModeIdx = queuedModeIdx;
    for (int i = 0; i < 4; ++i) {
        BrHud::s_lobby.counts[i]   = counts   ? counts[i]   : 0;
        BrHud::s_lobby.targets[i]  = targets  ? targets[i]  : 0;
        BrHud::s_lobby.statuses[i] = statuses ? statuses[i] : 0;
    }
    BrHud::s_lobby.lastUpdateTick = GetTickCount();
    InterlockedExchange(&BrHud::s_lobbyActiveFlag, inLobby ? 1 : 0);
    LeaveCriticalSection(&BrHud::s_lock);
}

void BrHudClearLobbyState() {
    if (InterlockedCompareExchange(&BrHud::s_initialized, 0, 0) == 0) return;
    EnterCriticalSection(&BrHud::s_lock);
    BrHud::s_lobby.inLobby = false;
    BrHud::s_lobby.onlinePlayers = 0;
    BrHud::s_lobby.pingMs = 0;
    BrHud::s_lobby.queuedModeIdx = 0;
    BrHud::s_state.active = false;
    InterlockedExchange(&BrHud::s_lobbyActiveFlag, 0);
    InterlockedExchange(&BrHud::s_activeFlag, 0);
    LeaveCriticalSection(&BrHud::s_lock);
}
