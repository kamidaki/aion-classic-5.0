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

static constexpr DWORD BR_FVF     = D3DFVF_XYZRHW | D3DFVF_DIFFUSE;
static constexpr DWORD BR_FVF_TEX = D3DFVF_XYZRHW | D3DFVF_DIFFUSE | D3DFVF_TEX1;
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

    float px = 1536.0f, py = 1536.0f;
    int ph = 0;
    bool inStorm = false;

    int alive = 0;
    int total = 0;
    int kills = 0;
    int squadKills = 0;

    bool busActive = false;
    float busSX = 0.0f, busSY = 0.0f, busEX = 0.0f, busEY = 0.0f;
    float busCX = 0.0f, busCY = 0.0f;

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
static bool s_fullMapVisible = false;
static bool s_prevMKeyDown = false;
static bool s_prevF10KeyDown = false;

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
    s_state.ph = JsonInt(payload, "ph", s_state.ph);
    s_state.inStorm = JsonBool(payload, "inStorm", false);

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

static DWORD WINAPI TelemetryClientThread(LPVOID) {
    WSADATA wsa;
    WSAStartup(MAKEWORD(2, 2), &wsa);

    static char payloadBuf[8192];
    for (;;) {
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
        DWORD streamTimeout = 30000;
        setsockopt(sock, SOL_SOCKET, SO_RCVTIMEO, (const char*)&streamTimeout, sizeof(streamTimeout));

        while (true) {
            uint8_t hdr[2];
            bool idleTimeout = false;
            if (!RecvExact(sock, hdr, 2, &idleTimeout)) {
                if (idleTimeout) {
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

static inline void OnDeviceReset() {
    if (s_lobbyDefTex) { s_lobbyDefTex->Release(); s_lobbyDefTex = nullptr; }
    if (s_lobbySysTex) { s_lobbySysTex->Release(); s_lobbySysTex = nullptr; }
    s_lobbyTexDev = nullptr;
    s_hasCachedLobby = false;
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

static void RenderLobbyHudOverlay(IDirect3DDevice9* dev, const LobbyHudState& lb, float W, float H) {
    if (!s_hasCachedLobby || !s_lobbyDefTex || s_lobbyTexDev != dev || LobbyStateChanged(s_cachedLobby, lb)) {
        if (!RebuildLobbyPanelTexture(dev, lb)) {
            return;
        }
    }

    const float panelW = (float)kLobbyPanelW;
    const float panelH = (float)kLobbyPanelH;
    const float panelX = floorf(W - panelW - 14.0f) - 0.5f;
    const float panelY = floorf((H - panelH) * 0.5f) - 0.5f;

    dev->SetTexture(0, s_lobbyDefTex);
    dev->SetTextureStageState(0, D3DTSS_COLOROP,   D3DTOP_SELECTARG1);
    dev->SetTextureStageState(0, D3DTSS_COLORARG1, D3DTA_TEXTURE);
    dev->SetTextureStageState(0, D3DTSS_ALPHAOP,   D3DTOP_SELECTARG1);
    dev->SetTextureStageState(0, D3DTSS_ALPHAARG1, D3DTA_TEXTURE);
    dev->SetSamplerState(0, D3DSAMP_MINFILTER, D3DTEXF_POINT);
    dev->SetSamplerState(0, D3DSAMP_MAGFILTER, D3DTEXF_POINT);
    dev->SetSamplerState(0, D3DSAMP_MIPFILTER, D3DTEXF_NONE);
    dev->SetFVF(BR_FVF_TEX);

    Vertex2DTex v[4] = {
        { panelX,          panelY,          0.0f, 1.0f, 0xFFFFFFFF, 0.0f, 0.0f },
        { panelX + panelW, panelY,          0.0f, 1.0f, 0xFFFFFFFF, 1.0f, 0.0f },
        { panelX,          panelY + panelH, 0.0f, 1.0f, 0xFFFFFFFF, 0.0f, 1.0f },
        { panelX + panelW, panelY + panelH, 0.0f, 1.0f, 0xFFFFFFFF, 1.0f, 1.0f }
    };
    dev->DrawPrimitiveUP(D3DPT_TRIANGLESTRIP, 2, v, sizeof(Vertex2DTex));
    dev->SetTexture(0, nullptr);
}

// Called strictly BEFORE UI dialogs & tooltips inside CUIGraphic::Begin2D hook
// so EVERY opened game window & tooltip always renders ABOVE the Queue HUD!
static inline void RenderLobbyHudPreUi(IDirect3DDevice9* dev) {
    if (!dev) return;
    if (InterlockedCompareExchange(&s_activeFlag, 0, 0) != 0) return; // In active match
    if (InterlockedCompareExchange(&s_lobbyActiveFlag, 0, 0) == 0) return;

    LobbyHudState lb;
    EnterCriticalSection(&s_lock);
    lb = s_lobby;
    LeaveCriticalSection(&s_lock);

    DWORD now = GetTickCount();
    if (!lb.inLobby || (now - lb.lastUpdateTick) > 15000) return;

    D3DVIEWPORT9 vp = {};
    if (FAILED(dev->GetViewport(&vp)) || vp.Width < 320 || vp.Height < 240) return;

    IDirect3DStateBlock9* stateBlock = nullptr;
    if (FAILED(dev->CreateStateBlock(D3DSBT_ALL, &stateBlock)) || !stateBlock) return;
    stateBlock->Capture();

    dev->SetPixelShader(nullptr);
    dev->SetVertexShader(nullptr);
    dev->SetRenderState(D3DRS_ZENABLE, FALSE);
    dev->SetRenderState(D3DRS_LIGHTING, FALSE);
    dev->SetRenderState(D3DRS_CULLMODE, D3DCULL_NONE);
    dev->SetRenderState(D3DRS_ALPHABLENDENABLE, TRUE);
    dev->SetRenderState(D3DRS_SRCBLEND, D3DBLEND_SRCALPHA);
    dev->SetRenderState(D3DRS_DESTBLEND, D3DBLEND_INVSRCALPHA);
    dev->SetRenderState(D3DRS_SCISSORTESTENABLE, FALSE);

    RenderLobbyHudOverlay(dev, lb, (float)vp.Width, (float)vp.Height);

    stateBlock->Apply();
    stateBlock->Release();
}

// -------------------------------------------------------------------------
// World -> Map Screen Projections (Aion LDF4b: X right, Y up -> screen Y inverted)
// -------------------------------------------------------------------------
static void DrawSafeZoneAndBusOnMapRect(
    IDirect3DDevice9* dev,
    const TelemetryState& st,
    float curX, float curY, float curR,
    float mapLeft, float mapTop, float mapSize,
    float worldOriginX, float worldOriginY, float worldSpan,
    float animPhase,
    bool drawFullLabels
) {
    float scale = mapSize / (worldSpan > 1.0f ? worldSpan : 3072.0f);
    auto toScreenX = [&](float wx) { return mapLeft + (wx - worldOriginX) * scale; };
    auto toScreenY = [&](float wy) { return mapTop + mapSize - (wy - worldOriginY) * scale; };

    // Clamp visual overlay inside map bounds via D3D9 Scissor Rect
    RECT clipRect = { (LONG)mapLeft, (LONG)mapTop, (LONG)(mapLeft + mapSize), (LONG)(mapTop + mapSize) };
    dev->SetRenderState(D3DRS_SCISSORTESTENABLE, TRUE);
    dev->SetScissorRect(&clipRect);

    float scCurX = toScreenX(curX);
    float scCurY = toScreenY(curY);
    float scCurR = curR * scale;

    float scNxtX = toScreenX(st.nxtX);
    float scNxtY = toScreenY(st.nxtY);
    float scNxtR = st.nxtR * scale;

    // 1. Translucent purple storm exterior around current Safe Zone
    DrawStormExteriorRing(dev, scCurX, scCurY, scCurR, mapSize * 1.6f, D3DCOLOR_ARGB(78, 140, 34, 210), 64);

    // 2. Current Safe Zone solid glowing ring (animated smoothly every frame)
    bool isShrinking = (strcmp(st.phaseState, "SHRINKING") == 0 || strcmp(st.phaseState, "FINAL_CLOSING") == 0);
    DWORD curColor = isShrinking ? D3DCOLOR_ARGB(240, 210, 95, 255) : D3DCOLOR_ARGB(240, 65, 215, 255);
    DrawCircleSolid(dev, scCurX, scCurY, scCurR, drawFullLabels ? 2.6f : 1.8f, curColor, 72);

    // 3. Next Safe Zone DASHED circle (contorno tracejado) — mandatory Fortnite visual guide
    if (scNxtR > 1.5f) {
        DrawCircleDashed(dev, scNxtX, scNxtY, scNxtR, drawFullLabels ? 2.4f : 1.7f,
            D3DCOLOR_ARGB(245, 255, 255, 255), drawFullLabels ? 36 : 22, animPhase * 0.25f);
    }

    // 4. Dashed directional guidance line from player to next Safe Zone edge when outside next zone
    float scPx = toScreenX(st.px);
    float scPy = toScreenY(st.py);
    float dxNxt = st.nxtX - st.px;
    float dyNxt = st.nxtY - st.py;
    float distNxt = sqrtf(dxNxt * dxNxt + dyNxt * dyNxt);
    if (distNxt > st.nxtR + 5.0f && distNxt > 1.0f) {
        float edgeWx = st.nxtX - (dxNxt / distNxt) * st.nxtR;
        float edgeWy = st.nxtY - (dyNxt / distNxt) * st.nxtR;
        DrawDashedLine(dev, scPx, scPy, toScreenX(edgeWx), toScreenY(edgeWy),
            drawFullLabels ? 8.0f : 5.0f, drawFullLabels ? 5.0f : 3.5f,
            drawFullLabels ? 2.0f : 1.3f, D3DCOLOR_ARGB(220, 255, 232, 110));
    }

    // 5. Battle Bus route dashed chord + live gold bus marker
    if (st.busActive) {
        DrawDashedLine(dev, toScreenX(st.busSX), toScreenY(st.busSY), toScreenX(st.busEX), toScreenY(st.busEY),
            10.0f, 6.0f, drawFullLabels ? 2.5f : 1.6f, D3DCOLOR_ARGB(230, 80, 195, 255));
        float bx = toScreenX(st.busCX);
        float by = toScreenY(st.busCY);
        float ms = drawFullLabels ? 6.0f : 4.0f;
        DrawFilledRect(dev, bx - ms, by - ms, ms * 2.0f, ms * 2.0f, D3DCOLOR_ARGB(255, 255, 210, 50));
    }

    // 6. Player dot on full map
    if (drawFullLabels) {
        DrawFilledRect(dev, scPx - 4.0f, scPy - 4.0f, 8.0f, 8.0f, D3DCOLOR_ARGB(255, 80, 255, 130));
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
    const bool showLobby = allowLobbyFallback && !showMatch && lb.inLobby && (now - lb.lastUpdateTick) <= 15000;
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
    dev->SetFVF(BR_FVF);
    dev->SetRenderState(D3DRS_ZENABLE, FALSE);
    dev->SetRenderState(D3DRS_LIGHTING, FALSE);
    dev->SetRenderState(D3DRS_CULLMODE, D3DCULL_NONE);
    dev->SetRenderState(D3DRS_ALPHABLENDENABLE, TRUE);
    dev->SetRenderState(D3DRS_SRCBLEND, D3DBLEND_SRCALPHA);
    dev->SetRenderState(D3DRS_DESTBLEND, D3DBLEND_INVSRCALPHA);
    dev->SetRenderState(D3DRS_SCISSORTESTENABLE, FALSE);

    float W = (float)vp.Width;
    float H = (float)vp.Height;

    if (showLobby) {
        RenderLobbyHudOverlay(dev, lb, W, H);
        stateBlock->Apply();
        stateBlock->Release();
        return;
    }

    // Toggle full M-map overlay when user presses M (or F10 safety toggle)
    bool mDown = (GetAsyncKeyState('M') & 0x8000) != 0;
    if (mDown && !s_prevMKeyDown) {
        s_fullMapVisible = !s_fullMapVisible;
    }
    s_prevMKeyDown = mDown;

    bool f10Down = (GetAsyncKeyState(VK_F10) & 0x8000) != 0;
    if (f10Down && !s_prevF10KeyDown) {
        s_fullMapVisible = !s_fullMapVisible;
    }
    s_prevF10KeyDown = f10Down;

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

    // 1. Storm danger pulsing screen vignette when outside Safe Zone
    if (st.inStorm) {
        float pulse = 0.78f + 0.22f * sinf(animSec * 5.0f);
        BYTE a = (BYTE)(92.0f * pulse);
        DWORD edgeCol = D3DCOLOR_ARGB(a, 155, 35, 225);
        float border = 26.0f;
        DrawFilledRect(dev, 0, 0, W, border, edgeCol);
        DrawFilledRect(dev, 0, H - border, W, border, edgeCol);
        DrawFilledRect(dev, 0, border, border, H - border * 2.0f, edgeCol);
        DrawFilledRect(dev, W - border, border, border, H - border * 2.0f, edgeCol);
    }

    // 2. Minimap overlay aligned to top-right DlgRadar (centered on player with 1100m local view)
    float miniSize = 168.0f;
    float miniLeft = W - miniSize - 18.0f;
    float miniTop = 26.0f;
    float miniSpan = 1100.0f;
    DrawSafeZoneAndBusOnMapRect(
        dev, st, smoothX, smoothY, smoothR,
        miniLeft, miniTop, miniSize,
        st.px - miniSpan * 0.5f, st.py - miniSpan * 0.5f, miniSpan,
        animSec, false
    );
    // Crisp radar border accent
    DrawLine(dev, miniLeft, miniTop, miniLeft + miniSize, miniTop, D3DCOLOR_ARGB(140, 120, 210, 255));
    DrawLine(dev, miniLeft, miniTop + miniSize, miniLeft + miniSize, miniTop + miniSize, D3DCOLOR_ARGB(140, 120, 210, 255));

    // 3. Fortnite-style Compact Status Panel directly under Minimap (Phase, Timers, Alive, Kills, Squad Kills)
    float hudX = miniLeft - 38.0f;
    float hudY = miniTop + miniSize + 10.0f;
    float hudW = miniSize + 38.0f;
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

    // 4. Full Map (M) Overlay — centered over Aion DlgNewMap showing entire LDF4b [0..3072]^2
    if (s_fullMapVisible) {
        float fullSize = (H * 0.68f);
        if (fullSize > W * 0.68f) fullSize = W * 0.68f;
        float fullLeft = (W - fullSize) * 0.5f;
        float fullTop = (H - fullSize) * 0.5f;

        DrawFilledRect(dev, fullLeft - 4.0f, fullTop - 26.0f, fullSize + 8.0f, fullSize + 30.0f, D3DCOLOR_ARGB(145, 10, 14, 24));
        DrawHudText(dev, fullLeft + 6.0f, fullTop - 19.0f, 1.5f, D3DCOLOR_ARGB(255, 120, 230, 255),
            "BATTLE ROYALE MAPA (M) - SAFE ZONE ATUAL / TRACEJADA PROXIMA");

        DrawSafeZoneAndBusOnMapRect(
            dev, st, smoothX, smoothY, smoothR,
            fullLeft, fullTop, fullSize,
            0.0f, 0.0f, st.worldSize,
            animSec, true
        );
    }

    // 5. Prioritized non-overlapping center top alert banner
    if (st.banner[0] != '\0') {
        size_t len = strlen(st.banner);
        float textW = (float)len * 6.0f * 1.6f;
        float bw = textW + 28.0f;
        float bx = (W - bw) * 0.5f;
        float by = 52.0f;
        DrawFilledRect(dev, bx, by, bw, 28.0f, D3DCOLOR_ARGB(185, 18, 12, 34));
        DrawFilledRect(dev, bx, by, bw, 2.0f, D3DCOLOR_ARGB(255, 210, 95, 255));
        DrawHudText(dev, bx + 14.0f, by + 8.0f, 1.6f, D3DCOLOR_ARGB(255, 255, 242, 165), st.banner);
    }

    stateBlock->Apply();
    stateBlock->Release();
}

} // namespace BrHud

// Cross-TU entry points invoked by battle-royale/sync/br_template_sync.h & br_module.h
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
