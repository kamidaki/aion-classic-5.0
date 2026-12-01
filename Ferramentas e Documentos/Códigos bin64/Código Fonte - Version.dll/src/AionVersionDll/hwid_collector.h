#pragma once

// =========================================================================
//  Aion Classic 5.0 — Comprehensive Hardware / Machine ID Collector (version.dll)
// =========================================================================
//  Collects 6 independent machine trackers without C++ exceptions (_HAS_EXCEPTIONS=0):
//    1. Windows Registry MachineGuid (HKLM\SOFTWARE\Microsoft\Cryptography)
//    2. Physical Network Adapter MAC Address(es) (GetAdaptersInfo / iphlpapi)
//    3. System Volume Serial + PhysicalDrive0 Serial (IOCTL_STORAGE_QUERY_PROPERTY)
//    4. SMBIOS Type-1 System UUID + Type-2 Baseboard Serial (GetSystemFirmwareTable)
//    5. CPUID Signature + Processor Brand String (__cpuid)
//    6. Windows OS ProductId (HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion)
//  Combines all trackers into a deterministic SHA-256 machine_id and reports
//  the fingerprint bundle to LoginServer telemetry port (loginPort + 1, default 2107)
//  prior to authentication so auto-create rate limits (max 3/day) cannot be bypassed.
// =========================================================================

#include <winsock2.h>
#include <ws2tcpip.h>
#include <windows.h>
#include <iphlpapi.h>
#include <winioctl.h>
#include <intrin.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#pragma comment(lib, "iphlpapi.lib")
#pragma comment(lib, "advapi32.lib")

namespace HwidCollector {

struct Fingerprint {
    char machineId[65];     // 64-hex SHA-256 composite
    char mac[64];           // Primary physical MAC (XX-XX-XX-XX-XX-XX)
    char hddSerial[96];     // Physical disk + volume serial
    char machineGuid[64];   // Registry MachineGuid
    char smbiosUuid[64];    // SMBIOS System UUID / Baseboard serial
    char cpuSig[64];        // CPUID signature + brand hash
    char productId[64];     // Windows ProductId
    bool collected;
};

static Fingerprint s_fp = {};
static SRWLOCK s_fpLock = SRWLOCK_INIT;
static volatile LONG s_lastReportTick = 0;

// -------------------------------------------------------------------------
// Pure self-contained SHA-256 (zero external libs, zero exceptions)
// -------------------------------------------------------------------------
struct Sha256Ctx {
    uint32_t state[8];
    uint64_t bitlen;
    uint8_t  data[64];
    size_t   datalen;
};

static inline uint32_t RotR32(uint32_t x, uint32_t n) { return (x >> n) | (x << (32 - n)); }

static void Sha256Transform(Sha256Ctx* ctx, const uint8_t data[64]) {
    static const uint32_t k[64] = {
        0x428a2f98,0x71374491,0xb5c0fbcf,0xe9b5dba5,0x3956c25b,0x59f111f1,0x923f82a4,0xab1c5ed5,
        0xd807aa98,0x12835b01,0x243185be,0x550c7dc3,0x72be5d74,0x80deb1fe,0x9bdc06a7,0xc19bf174,
        0xe49b69c1,0xefbe4786,0x0fc19dc6,0x240ca1cc,0x2de92c6f,0x4a7484aa,0x5cb0a9dc,0x76f988da,
        0x983e5152,0xa831c66d,0xb00327c8,0xbf597fc7,0xc6e00bf3,0xd5a79147,0x06ca6351,0x14292967,
        0x27b70a85,0x2e1b2138,0x4d2c6dfc,0x53380d13,0x650a7354,0x766a0abb,0x81c2c92e,0x92722c85,
        0xa2bfe8a1,0xa81a664b,0xc24b8b70,0xc76c51a3,0xd192e819,0xd6990624,0xf40e3585,0x106aa070,
        0x19a4c116,0x1e376c08,0x2748774c,0x34b0bcb5,0x391c0cb3,0x4ed8aa4a,0x5b9cca4f,0x682e6ff3,
        0x748f82ee,0x78a5636f,0x84c87814,0x8cc70208,0x90befffa,0xa4506ceb,0xbef9a3f7,0xc67178f2
    };
    uint32_t m[64];
    for (int i = 0, j = 0; i < 16; ++i, j += 4)
        m[i] = ((uint32_t)data[j] << 24) | ((uint32_t)data[j + 1] << 16) | ((uint32_t)data[j + 2] << 8) | data[j + 3];
    for (int i = 16; i < 64; ++i) {
        uint32_t s0 = RotR32(m[i - 15], 7) ^ RotR32(m[i - 15], 18) ^ (m[i - 15] >> 3);
        uint32_t s1 = RotR32(m[i - 2], 17) ^ RotR32(m[i - 2], 19) ^ (m[i - 2] >> 10);
        m[i] = m[i - 16] + s0 + m[i - 7] + s1;
    }
    uint32_t a=ctx->state[0], b=ctx->state[1], c=ctx->state[2], d=ctx->state[3];
    uint32_t e=ctx->state[4], f=ctx->state[5], g=ctx->state[6], h=ctx->state[7];
    for (int i = 0; i < 64; ++i) {
        uint32_t S1 = RotR32(e, 6) ^ RotR32(e, 11) ^ RotR32(e, 25);
        uint32_t ch = (e & f) ^ ((~e) & g);
        uint32_t t1 = h + S1 + ch + k[i] + m[i];
        uint32_t S0 = RotR32(a, 2) ^ RotR32(a, 13) ^ RotR32(a, 22);
        uint32_t maj = (a & b) ^ (a & c) ^ (b & c);
        uint32_t t2 = S0 + maj;
        h = g; g = f; f = e; e = d + t1;
        d = c; c = b; b = a; a = t1 + t2;
    }
    ctx->state[0]+=a; ctx->state[1]+=b; ctx->state[2]+=c; ctx->state[3]+=d;
    ctx->state[4]+=e; ctx->state[5]+=f; ctx->state[6]+=g; ctx->state[7]+=h;
}

static void Sha256Hex(const void* input, size_t len, char outHex[65]) {
    Sha256Ctx ctx = {};
    ctx.state[0]=0x6a09e667; ctx.state[1]=0xbb67ae85; ctx.state[2]=0x3c6ef372; ctx.state[3]=0xa54ff53a;
    ctx.state[4]=0x510e527f; ctx.state[5]=0x9b05688c; ctx.state[6]=0x1f83d9ab; ctx.state[7]=0x5be0cd19;
    const uint8_t* bytes = (const uint8_t*)input;
    for (size_t i = 0; i < len; ++i) {
        ctx.data[ctx.datalen++] = bytes[i];
        if (ctx.datalen == 64) {
            Sha256Transform(&ctx, ctx.data);
            ctx.bitlen += 512;
            ctx.datalen = 0;
        }
    }
    size_t i = ctx.datalen;
    ctx.bitlen += (uint64_t)ctx.datalen * 8;
    ctx.data[i++] = 0x80;
    if (i > 56) {
        while (i < 64) ctx.data[i++] = 0;
        Sha256Transform(&ctx, ctx.data);
        i = 0;
    }
    while (i < 56) ctx.data[i++] = 0;
    for (int j = 7; j >= 0; --j) ctx.data[56 + (7 - j)] = (uint8_t)(ctx.bitlen >> (j * 8));
    Sha256Transform(&ctx, ctx.data);
    static const char hex[] = "0123456789abcdef";
    for (int j = 0; j < 8; ++j) {
        for (int s = 7; s >= 0; --s) {
            outHex[j * 8 + (7 - s)] = hex[(ctx.state[j] >> (s * 4)) & 0xF];
        }
    }
    outHex[64] = '\0';
}

static void SanitizeField(char* s) {
    if (!s) return;
    char* dst = s;
    for (char* p = s; *p; ++p) {
        unsigned char c = (unsigned char)*p;
        if (c >= 33 && c <= 126 && c != '"' && c != '\\') {
            *dst++ = (char)c;
        }
    }
    *dst = '\0';
}

static void ReadRegistryString(HKEY root, const char* subkey, const char* valueName, char* out, size_t outSize) {
    out[0] = '\0';
    HKEY hKey = nullptr;
    REGSAM flags = KEY_READ | KEY_WOW64_64KEY;
    if (RegOpenKeyExA(root, subkey, 0, flags, &hKey) != ERROR_SUCCESS) {
        if (RegOpenKeyExA(root, subkey, 0, KEY_READ, &hKey) != ERROR_SUCCESS) {
            return;
        }
    }
    DWORD type = 0;
    DWORD cb = (DWORD)(outSize - 1);
    if (RegQueryValueExA(hKey, valueName, nullptr, &type, (LPBYTE)out, &cb) == ERROR_SUCCESS &&
        (type == REG_SZ || type == REG_EXPAND_SZ) && cb > 0) {
        out[cb < outSize ? cb : outSize - 1] = '\0';
        SanitizeField(out);
    } else {
        out[0] = '\0';
    }
    RegCloseKey(hKey);
}

static void CollectMac(char* out, size_t outSize) {
    out[0] = '\0';
    ULONG bufLen = 16384;
    PIP_ADAPTER_INFO adapters = (PIP_ADAPTER_INFO)HeapAlloc(GetProcessHeap(), HEAP_ZERO_MEMORY, bufLen);
    if (!adapters) return;
    if (GetAdaptersInfo(adapters, &bufLen) == ERROR_BUFFER_OVERFLOW) {
        HeapFree(GetProcessHeap(), 0, adapters);
        adapters = (PIP_ADAPTER_INFO)HeapAlloc(GetProcessHeap(), HEAP_ZERO_MEMORY, bufLen);
    }
    if (adapters && GetAdaptersInfo(adapters, &bufLen) == NO_ERROR) {
        for (PIP_ADAPTER_INFO cur = adapters; cur; cur = cur->Next) {
            if (cur->AddressLength != 6) continue;
            bool allZero = true;
            for (UINT i = 0; i < 6; ++i) if (cur->Address[i] != 0) { allZero = false; break; }
            if (allZero) continue;
            // Prefer Ethernet / Wi-Fi adapters
            if (cur->Type == MIB_IF_TYPE_ETHERNET || cur->Type == IF_TYPE_IEEE80211 || out[0] == '\0') {
                _snprintf_s(out, outSize, _TRUNCATE, "%02X-%02X-%02X-%02X-%02X-%02X",
                    cur->Address[0], cur->Address[1], cur->Address[2],
                    cur->Address[3], cur->Address[4], cur->Address[5]);
                if (cur->Type == MIB_IF_TYPE_ETHERNET || cur->Type == IF_TYPE_IEEE80211) {
                    break;
                }
            }
        }
    }
    if (adapters) HeapFree(GetProcessHeap(), 0, adapters);
}

static void CollectDiskSerial(char* out, size_t outSize) {
    out[0] = '\0';
    DWORD volSerial = 0;
    char sysDir[MAX_PATH] = { 0 };
    char rootPath[4] = { 0 };
    if (GetSystemDirectoryA(sysDir, MAX_PATH) >= 2 && sysDir[1] == ':') {
        rootPath[0] = sysDir[0];
        rootPath[1] = ':';
        rootPath[2] = '\\';
        rootPath[3] = '\0';
        GetVolumeInformationA(rootPath, nullptr, 0, &volSerial, nullptr, nullptr, nullptr, 0);
    }

    char physSerial[64] = { 0 };
    HANDLE hDrive = CreateFileA("\\\\.\\PhysicalDrive0", 0, FILE_SHARE_READ | FILE_SHARE_WRITE,
                                nullptr, OPEN_EXISTING, 0, nullptr);
    if (hDrive != INVALID_HANDLE_VALUE) {
        STORAGE_PROPERTY_QUERY query = {};
        query.PropertyId = StorageDeviceProperty;
        query.QueryType = PropertyStandardQuery;
        BYTE buf[1024] = {};
        DWORD returned = 0;
        if (DeviceIoControl(hDrive, IOCTL_STORAGE_QUERY_PROPERTY, &query, sizeof(query),
                            buf, sizeof(buf), &returned, nullptr) &&
            returned >= sizeof(STORAGE_DEVICE_DESCRIPTOR)) {
            auto* desc = (STORAGE_DEVICE_DESCRIPTOR*)buf;
            if (desc->SerialNumberOffset > 0 && desc->SerialNumberOffset < returned) {
                strncpy_s(physSerial, sizeof(physSerial), (const char*)(buf + desc->SerialNumberOffset), _TRUNCATE);
                SanitizeField(physSerial);
            }
        }
        CloseHandle(hDrive);
    }

    if (physSerial[0]) {
        _snprintf_s(out, outSize, _TRUNCATE, "%s-%08lX", physSerial, volSerial);
    } else if (volSerial != 0) {
        _snprintf_s(out, outSize, _TRUNCATE, "VOL-%08lX", volSerial);
    }
}

static const char* SmbiosStringAt(const BYTE* structEnd, const BYTE* tableEnd, BYTE idx) {
    if (idx == 0) return "";
    const BYTE* p = structEnd;
    BYTE current = 1;
    while (p < tableEnd && *p != 0) {
        if (current == idx) return (const char*)p;
        while (p < tableEnd && *p != 0) ++p;
        ++p;
        ++current;
    }
    return "";
}

static void CollectSmbios(char* out, size_t outSize) {
    out[0] = '\0';
    UINT sz = GetSystemFirmwareTable('RSMB', 0, nullptr, 0);
    if (sz < 16 || sz > 262144) return;
    BYTE* buf = (BYTE*)HeapAlloc(GetProcessHeap(), HEAP_ZERO_MEMORY, sz);
    if (!buf) return;
    if (GetSystemFirmwareTable('RSMB', 0, buf, sz) == sz) {
        // RawSMBIOSData header is 8 bytes
        const BYTE* p = buf + 8;
        const BYTE* end = buf + sz;
        char uuidStr[40] = { 0 };
        char boardSerial[48] = { 0 };
        while (p + 4 <= end) {
            BYTE type = p[0];
            BYTE len = p[1];
            if (len < 4 || p + len > end) break;
            if (type == 1 && len >= 24 && !uuidStr[0]) {
                const BYTE* u = p + 8;
                _snprintf_s(uuidStr, sizeof(uuidStr), _TRUNCATE,
                    "%02X%02X%02X%02X-%02X%02X-%02X%02X-%02X%02X-%02X%02X%02X%02X%02X%02X",
                    u[3],u[2],u[1],u[0], u[5],u[4], u[7],u[6],
                    u[8],u[9], u[10],u[11],u[12],u[13],u[14],u[15]);
            } else if (type == 2 && len >= 8 && !boardSerial[0]) {
                const char* s = SmbiosStringAt(p + len, end, p[7]);
                if (s && s[0]) {
                    strncpy_s(boardSerial, sizeof(boardSerial), s, _TRUNCATE);
                    SanitizeField(boardSerial);
                }
            }
            const BYTE* next = p + len;
            while (next + 1 < end && !(next[0] == 0 && next[1] == 0)) ++next;
            p = next + 2;
        }
        if (uuidStr[0] && boardSerial[0]) {
            _snprintf_s(out, outSize, _TRUNCATE, "%s|%s", uuidStr, boardSerial);
        } else if (uuidStr[0]) {
            strncpy_s(out, outSize, uuidStr, _TRUNCATE);
        } else if (boardSerial[0]) {
            strncpy_s(out, outSize, boardSerial, _TRUNCATE);
        }
    }
    HeapFree(GetProcessHeap(), 0, buf);
}

static void CollectCpuSig(char* out, size_t outSize) {
    out[0] = '\0';
    int info[4] = {};
    __cpuid(info, 1);
    char brand[52] = {};
    int b0[4]={}, b1[4]={}, b2[4]={};
    __cpuid(b0, 0x80000002);
    __cpuid(b1, 0x80000003);
    __cpuid(b2, 0x80000004);
    memcpy(brand + 0,  b0, 16);
    memcpy(brand + 16, b1, 16);
    memcpy(brand + 32, b2, 16);
    brand[48] = '\0';
    SanitizeField(brand);
    _snprintf_s(out, outSize, _TRUNCATE, "%08X-%s", (unsigned)info[0], brand);
}

static void EnsureCollected() {
    AcquireSRWLockExclusive(&s_fpLock);
    if (!s_fp.collected) {
        ReadRegistryString(HKEY_LOCAL_MACHINE, "SOFTWARE\\Microsoft\\Cryptography", "MachineGuid",
                           s_fp.machineGuid, sizeof(s_fp.machineGuid));
        ReadRegistryString(HKEY_LOCAL_MACHINE, "SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion", "ProductId",
                           s_fp.productId, sizeof(s_fp.productId));
        CollectMac(s_fp.mac, sizeof(s_fp.mac));
        CollectDiskSerial(s_fp.hddSerial, sizeof(s_fp.hddSerial));
        CollectSmbios(s_fp.smbiosUuid, sizeof(s_fp.smbiosUuid));
        CollectCpuSig(s_fp.cpuSig, sizeof(s_fp.cpuSig));

        char combined[512] = {};
        _snprintf_s(combined, sizeof(combined), _TRUNCATE, "AIONBR|%s|%s|%s|%s|%s|%s",
            s_fp.machineGuid, s_fp.mac, s_fp.hddSerial, s_fp.smbiosUuid, s_fp.cpuSig, s_fp.productId);
        Sha256Hex(combined, strlen(combined), s_fp.machineId);
        s_fp.collected = true;
    }
    ReleaseSRWLockExclusive(&s_fpLock);
}

// Synchronous short-timeout report called right before LoginServer connect (port 2106 -> telemetry port 2107)
// Uses raw socket + non-hooked connect function pointer so ip_fix.cpp never recurses!
typedef int (WSAAPI* RawConnectFn)(SOCKET, const struct sockaddr*, int);

static void ReportToLoginServer(const char* hostIp, uint16_t telemetryPort, RawConnectFn rawConnect) {
    if (!hostIp || !hostIp[0] || !rawConnect) return;
    DWORD now = GetTickCount();
    LONG prev = s_lastReportTick;
    if (prev != 0 && (DWORD)(now - (DWORD)prev) < 5000) {
        return; // Throttle duplicate reports within 5 seconds
    }
    InterlockedExchange(&s_lastReportTick, (LONG)now);

    EnsureCollected();

    Fingerprint fp;
    AcquireSRWLockShared(&s_fpLock);
    fp = s_fp;
    ReleaseSRWLockShared(&s_fpLock);

    SOCKET s = socket(AF_INET, SOCK_STREAM, IPPROTO_TCP);
    if (s == INVALID_SOCKET) return;

    DWORD timeoutMs = 800;
    setsockopt(s, SOL_SOCKET, SO_RCVTIMEO, (const char*)&timeoutMs, sizeof(timeoutMs));
    setsockopt(s, SOL_SOCKET, SO_SNDTIMEO, (const char*)&timeoutMs, sizeof(timeoutMs));

    sockaddr_in addr = {};
    addr.sin_family = AF_INET;
    addr.sin_port = htons(telemetryPort);
    inet_pton(AF_INET, hostIp, &addr.sin_addr);

    if (rawConnect(s, (const sockaddr*)&addr, sizeof(addr)) == 0) {
        char body[768] = {};
        int bodyLen = _snprintf_s(body, sizeof(body), _TRUNCATE,
            "{\"machine_id\":\"%s\",\"mac\":\"%s\",\"hdd_serial\":\"%s\","
            "\"machine_guid\":\"%s\",\"smbios_uuid\":\"%s\",\"cpu_sig\":\"%s\",\"product_id\":\"%s\"}",
            fp.machineId, fp.mac, fp.hddSerial, fp.machineGuid, fp.smbiosUuid, fp.cpuSig, fp.productId);
        if (bodyLen > 0) {
            char req[1280] = {};
            int reqLen = _snprintf_s(req, sizeof(req), _TRUNCATE,
                "POST /hwid/report HTTP/1.1\r\n"
                "Host: %s:%u\r\n"
                "X-Token: LostAcademyGroup\r\n"
                "Content-Type: application/json\r\n"
                "Content-Length: %d\r\n"
                "Connection: close\r\n\r\n%s",
                hostIp, (unsigned)telemetryPort, bodyLen, body);
            if (reqLen > 0) {
                send(s, req, reqLen, 0);
                char resp[128];
                recv(s, resp, sizeof(resp) - 1, 0);
            }
        }
    }
    closesocket(s);
}

} // namespace HwidCollector
