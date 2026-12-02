#pragma once
// =========================================================================
//  Official Sanctum Gate Black Smoke Texture Loader (Aion Classic 5.0)
// =========================================================================
//  Reuses the official client black-smoke asset from LC1a/DC1a tutorial
//  (A_E_Start01a.cgf -> material Standard_14(AION_BG_OpacityShift) ->
//   Objects\npc\event_object\deva\deva_Textures.pak :: deva_fountainwave01a.dds,
//   256x256 DXT1, shiftspeedY = -0.20, tex_ambient = 0.50).
//
//  - Zero external libraries (self-contained Aion PAK reader + RFC-1951 raw
//    inflate + DXT1 block decoder).
//  - Reads ONLY the central directory + target compressed entry (~15-30 KB
//    from disk ONCE per D3D9 device lifetime; never loads the 21 MB PAK).
//  - Generates TWO cached GPU-ready A8R8G8B8 textures from the same official
//    wisp data:
//      1. Black Smoke volumetric texture (256x256, tileable billowing wisps)
//      2. Black Smoke atmospheric edge vignette (256x256, radial immersion)
//  - Zero C++ exceptions (_HAS_EXCEPTIONS=0 compliant).
// =========================================================================

#include <windows.h>
#include <stdint.h>
#include <string.h>
#include <math.h>

namespace BrSmokeAsset {

// Official Aion PAK first-32-byte XOR descrambling table (1056 bytes; offset = csize & 0x3FF)
static const uint8_t kAionPakXorTable[1056] = {
    0x86,0xfa,0x1a,0x1c,0x07,0xbd,0xd8,0x64,0xce,0xee,0x59,0x88,0xcd,0xa9,0x1d,0x06,
    0xf7,0x3d,0x31,0x58,0x83,0xa1,0x5c,0x7e,0xdf,0xa6,0x50,0x9e,0x89,0xa8,0x12,0xd2,
    0x25,0x49,0x75,0xe2,0x07,0x0f,0xeb,0x01,0x97,0x4a,0x66,0x35,0xab,0x32,0x9d,0xa7,
    0x4e,0xa2,0x89,0x62,0x0f,0x55,0x41,0xc5,0x52,0x10,0x1f,0x47,0xb0,0xa0,0x63,0xa6,
    0xf0,0x1c,0x1c,0x4c,0x9b,0x3c,0xac,0xe2,0xb3,0x4e,0x9f,0xf1,0xa4,0x91,0x29,0x82,
    0xe4,0x76,0x0d,0x8d,0x4f,0xa3,0x34,0x4a,0xcc,0x1c,0xc7,0x18,0x48,0x8e,0xfe,0x18,
    0x79,0x08,0x87,0x28,0x8e,0x24,0xb7,0x6b,0x38,0xf2,0x58,0x01,0x2d,0xa8,0x58,0x0e,
    0x9c,0x54,0x29,0xcf,0xa1,0xae,0x0a,0xd2,0x3b,0x4a,0x10,0xf8,0xd8,0x19,0x31,0x7d,
    0xf3,0xae,0x1b,0x90,0xd2,0x2f,0x16,0xc7,0xe5,0x3b,0xcc,0xef,0xe1,0xe1,0x2c,0x86,
    0x00,0xdd,0x35,0x67,0x8d,0x25,0xfc,0xed,0x32,0x1f,0xa9,0x1a,0x12,0x6d,0xb0,0xf7,
    0x3d,0xb6,0x1f,0xe8,0x81,0x4d,0x36,0xe7,0x25,0x30,0x21,0x90,0x86,0x30,0x0e,0xee,
    0x40,0xbe,0x6e,0xda,0xc1,0x3a,0xaf,0xf2,0xec,0x28,0x2c,0xf1,0xcd,0x44,0x98,0x72,
    0xda,0xcd,0xc6,0xd9,0xdf,0xf7,0xee,0x88,0x04,0xe1,0x62,0x00,0x08,0x0e,0xcd,0x16,
    0x37,0xab,0xf9,0xf5,0x14,0xaa,0x2e,0x00,0x4e,0xf8,0x18,0x41,0x0b,0xd9,0x6f,0x9b,
    0xfa,0xad,0x2b,0x54,0x56,0x2e,0x7f,0x2c,0x3b,0x6a,0x82,0xa1,0x7c,0x7c,0xa6,0x8f,
    0x66,0x5e,0xe7,0xcf,0x83,0xb9,0xea,0xfc,0xe2,0x31,0xd4,0x10,0xf3,0xf4,0x22,0xec,
    0x73,0x14,0x4f,0x94,0x78,0x79,0x8f,0x1e,0x29,0xea,0x5f,0x21,0x1e,0x08,0x37,0xb8,
    0xf6,0x9a,0x2d,0xc5,0x36,0x34,0xc1,0x97,0xdc,0x75,0xb2,0xad,0xd7,0xe3,0x04,0xa7,
    0xc0,0xc9,0x1c,0x1a,0x00,0xe9,0x2d,0x6f,0xd6,0x8d,0xbc,0x73,0x52,0xc0,0x8a,0xb6,
    0xba,0x2c,0xa6,0x7d,0x7b,0x6f,0xf4,0x47,0x1a,0x72,0xe9,0xb2,0x30,0x7d,0xd4,0xd3,
    0x09,0x9c,0x65,0xb0,0xd0,0x17,0xcf,0xfc,0xf2,0xff,0x46,0xd2,0xa6,0x43,0x11,0x76,
    0x2b,0xe5,0x1d,0xe5,0xc9,0x47,0x2f,0x4b,0x1b,0xdd,0x9a,0xfd,0x9d,0x20,0xb6,0x43,
    0x1a,0x64,0xe3,0x68,0xf3,0x21,0x57,0x68,0xd4,0x04,0x8f,0xc3,0xce,0xaf,0xa3,0xab,
    0x69,0xa3,0x3c,0x34,0xbe,0x1f,0x84,0xa8,0x0e,0x74,0xcb,0xb7,0xe6,0xb1,0x39,0x8d,
    0x68,0x00,0x3a,0x9b,0x9c,0xb1,0x09,0x1c,0x7d,0x52,0x15,0x12,0xa6,0xb0,0x83,0xd3,
    0x40,0x47,0x9b,0xe4,0x22,0xe3,0x6e,0x30,0xc4,0xfc,0x6f,0x4f,0xfe,0x9f,0x51,0x14,
    0x13,0x57,0xf1,0xeb,0x25,0xf7,0x95,0x4c,0x92,0xb6,0x3c,0xd0,0x34,0x79,0x59,0x33,
    0x20,0xbe,0xb8,0xbf,0xe0,0x0a,0xd2,0x77,0xbc,0x43,0x5c,0x7d,0xfc,0xe1,0x59,0x00,
    0xde,0x5a,0x7d,0x44,0x11,0xac,0x13,0xf2,0x64,0x84,0x4f,0x5d,0xa2,0xc4,0x36,0xd7,
    0x23,0xfa,0xf8,0xd1,0x14,0x8d,0xf9,0xdd,0x17,0x1d,0x52,0x41,0x22,0xf5,0x1a,0x42,
    0x39,0xfe,0x36,0xd5,0x0a,0x10,0x01,0xd2,0xea,0x12,0x82,0x5a,0x48,0xd2,0x94,0x95,
    0x0a,0xf7,0xab,0x70,0xf7,0xf2,0x98,0x89,0xa1,0x68,0xf9,0xe1,0xd6,0xe1,0xbd,0x92,
    0x38,0x45,0x5f,0x19,0xe2,0xea,0x46,0x76,0xc5,0xc3,0xf2,0xb4,0x9f,0x70,0x53,0x09,
    0x3f,0xb8,0x06,0x3a,0xf3,0x46,0xc8,0x6a,0xcd,0x0a,0xe3,0xf0,0xaa,0x34,0xd9,0x72,
    0x98,0x34,0x23,0xd1,0x96,0x8c,0x32,0x32,0x3b,0x00,0xa3,0x9e,0x4f,0xed,0xbc,0x97,
    0xd4,0x4a,0x26,0x15,0x96,0x1d,0x0e,0x36,0xb8,0xee,0x86,0x45,0x57,0x04,0x6d,0x2b,
    0xc0,0xdb,0x91,0x0a,0x46,0xce,0x7c,0x1f,0x3c,0x3a,0x81,0x94,0x22,0x26,0x82,0x6d,
    0x83,0xbd,0x13,0x2d,0x96,0x91,0x53,0x6c,0x26,0x0c,0x44,0xfe,0xbd,0xee,0xda,0xcc,
    0xbd,0x52,0xa6,0x11,0x3e,0x10,0x42,0x20,0x60,0xeb,0x5f,0x5b,0x0d,0x7c,0xbb,0x80,
    0xac,0x2f,0xb9,0xf9,0xd2,0x4a,0xeb,0x54,0x80,0x60,0x62,0x85,0xe5,0x1a,0xf0,0x30,
    0x45,0xb7,0x44,0x82,0xef,0x3a,0x0c,0xe0,0xe5,0x94,0xfa,0xfd,0x2e,0xd9,0xeb,0x8d,
    0x5a,0xc2,0xef,0x39,0x51,0x71,0x92,0xfa,0xdb,0xef,0x14,0x88,0x00,0xff,0xe3,0xf6,
    0xb5,0x34,0x34,0x40,0xf5,0xbb,0xc8,0xd3,0xb5,0xbd,0xf6,0xcf,0xc7,0xb1,0xf9,0x18,
    0x3d,0xa2,0x74,0xef,0x40,0xbc,0x6b,0x39,0xf2,0xc8,0x6e,0x00,0x64,0x78,0x52,0x88,
    0x13,0xf4,0x27,0x74,0x14,0x8f,0xce,0x34,0x5e,0xf9,0xe0,0x6d,0x47,0xfc,0x38,0x6d,
    0xb0,0x03,0xed,0x6c,0xf6,0x68,0x00,0xac,0x2b,0xfe,0x73,0x2c,0x94,0x9e,0x3f,0x17,
    0x0c,0x33,0xb9,0x8f,0x33,0x34,0xde,0x05,0x18,0xe1,0x2b,0xb9,0x42,0x3f,0x5f,0xa2,
    0xb4,0x1e,0xe9,0x45,0xf3,0x38,0x43,0xbb,0x8e,0xb0,0x0a,0x94,0x39,0xee,0xff,0x9a,
    0xf4,0x2d,0x6c,0x4b,0x66,0xb1,0x1e,0x0f,0xc2,0x18,0x32,0xe1,0x74,0xff,0x90,0x94,
    0xf2,0x38,0xdd,0x56,0xdc,0x78,0x91,0x96,0xd1,0x04,0x03,0x09,0x21,0x39,0xb2,0xd4,
    0xcc,0x2a,0xa8,0xab,0xe8,0x99,0x1c,0xe7,0xe4,0x43,0x3b,0x58,0xc1,0x59,0x54,0xe8,
    0xbd,0x9c,0x28,0xc6,0x81,0xfc,0xad,0x33,0x4f,0x24,0x16,0xa0,0x47,0xd1,0x4c,0x4d,
    0x39,0x7a,0xc1,0xf7,0x1d,0x04,0xcf,0xe7,0xae,0x17,0x71,0xd9,0x37,0xdc,0x9c,0x0a,
    0x0e,0x9d,0x0e,0x04,0xd7,0x24,0xc1,0x50,0x0c,0x49,0xe3,0xbc,0xca,0x98,0x89,0x55,
    0x86,0x73,0xf1,0xc3,0x8d,0x8f,0x99,0x34,0xf7,0x4b,0xe7,0x69,0x0a,0xb0,0xc1,0x2f,
    0x85,0x97,0xbf,0xc3,0xfd,0xd0,0x62,0x75,0xb1,0xad,0xf3,0x04,0xf3,0xf3,0x77,0x06,
    0xaa,0x77,0x5a,0xe7,0xeb,0x67,0x3f,0xb5,0x40,0xa1,0x9c,0x53,0x96,0xfd,0x85,0x53,
    0x6e,0xed,0x52,0x05,0x3b,0x6e,0x89,0xef,0x95,0x98,0xb6,0x66,0x34,0xd0,0x8a,0x3f,
    0x44,0xea,0x06,0x86,0x13,0x39,0xef,0x20,0xad,0xe4,0x73,0x2c,0x61,0x77,0x10,0x3d,
    0xb9,0x0b,0xc2,0x0c,0xfd,0xf2,0x99,0xd8,0xb1,0x57,0x83,0x1b,0x24,0xa6,0xa0,0xab,
    0x97,0x3e,0xe5,0x09,0x07,0x3f,0x43,0xed,0x12,0xe3,0x36,0xce,0x16,0x58,0xf2,0x78,
    0x00,0x63,0xf7,0x67,0xdc,0xd9,0x5f,0x0d,0xaa,0x3e,0x9a,0xa3,0x83,0x72,0xfe,0xba,
    0x92,0xe9,0xd4,0x22,0xf0,0x38,0x38,0x61,0xe2,0x79,0x9b,0x5e,0x8a,0x62,0x27,0x59,
    0x84,0x71,0xc0,0xeb,0x95,0x28,0x0d,0x34,0xcb,0xab,0x25,0xc6,0x3b,0xbc,0x52,0xa5,
    0xca,0x6b,0x93,0xca,0x23,0x6d,0x35,0x87,0x41,0x87,0x3e,0x48,0xb9,0xdf,0x0e,0xfd,
    0x30,0xb8,0xd1,0xb8,0x10,0x68,0x3d,0xbc,0x09,0x04,0x31,0x94,0x5c,0x91,0xaf,0x6c
};

// Minimal self-contained RFC-1951 raw-deflate decompressor (zero exceptions, zero CRT heap bloat)
struct HuffTree {
    uint16_t count[16];
    uint16_t symbol[288];
};

static bool BuildHuffTree(HuffTree* t, const uint8_t* lengths, int numSyms) {
    memset(t->count, 0, sizeof(t->count));
    for (int i = 0; i < numSyms; ++i) {
        if (lengths[i] > 15) return false;
        t->count[lengths[i]]++;
    }
    if (t->count[0] == numSyms) return true;
    int left = 1;
    for (int len = 1; len <= 15; ++len) {
        left <<= 1;
        left -= t->count[len];
        if (left < 0) return false;
    }
    uint16_t offs[16];
    offs[1] = 0;
    for (int len = 1; len < 15; ++len) {
        offs[len + 1] = (uint16_t)(offs[len] + t->count[len]);
    }
    for (int sym = 0; sym < numSyms; ++sym) {
        if (lengths[sym] != 0) {
            t->symbol[offs[lengths[sym]]++] = (uint16_t)sym;
        }
    }
    return true;
}

struct BitReader {
    const uint8_t* data;
    size_t size;
    size_t pos;
    uint32_t bitBuf;
    int bitCnt;

    bool EnsureBits(int n) {
        while (bitCnt < n) {
            if (pos >= size) return false;
            bitBuf |= ((uint32_t)data[pos++]) << bitCnt;
            bitCnt += 8;
        }
        return true;
    }
    uint32_t ReadBits(int n, bool* ok) {
        if (n == 0) return 0;
        if (!EnsureBits(n)) { *ok = false; return 0; }
        uint32_t v = bitBuf & ((1u << n) - 1u);
        bitBuf >>= n;
        bitCnt -= n;
        return v;
    }
    int DecodeHuff(const HuffTree* t, bool* ok) {
        int code = 0, first = 0, index = 0;
        for (int len = 1; len <= 15; ++len) {
            code |= (int)ReadBits(1, ok);
            if (!*ok) return -1;
            int cnt = t->count[len];
            if (code - cnt < first) {
                return t->symbol[index + (code - first)];
            }
            index += cnt;
            first = (first + cnt) << 1;
            code <<= 1;
        }
        *ok = false;
        return -1;
    }
};

static bool InflateRaw(const uint8_t* src, size_t srcLen, uint8_t* dst, size_t dstCap, size_t* outLen) {
    static const uint16_t kLenBase[29] = {
        3,4,5,6,7,8,9,10,11,13,15,17,19,23,27,31,35,43,51,59,67,83,99,115,131,163,195,227,258
    };
    static const uint8_t kLenExtra[29] = {
        0,0,0,0,0,0,0,0,1,1,1,1,2,2,2,2,3,3,3,3,4,4,4,4,5,5,5,5,0
    };
    static const uint16_t kDistBase[30] = {
        1,2,3,4,5,7,9,13,17,25,33,49,65,97,129,193,257,385,513,769,
        1025,1537,2049,3073,4097,6145,8193,12289,16385,24577
    };
    static const uint8_t kDistExtra[30] = {
        0,0,0,0,1,1,2,2,3,3,4,4,5,5,6,6,7,7,8,8,9,9,10,10,11,11,12,12,13,13
    };
    static const uint8_t kCodeLenOrder[19] = {
        16,17,18,0,8,7,9,6,10,5,11,4,12,3,13,2,14,1,15
    };

    BitReader br = { src, srcLen, 0, 0, 0 };
    bool ok = true;
    size_t outPos = 0;

    uint32_t bfinal = 0;
    do {
        bfinal = br.ReadBits(1, &ok);
        uint32_t btype = br.ReadBits(2, &ok);
        if (!ok) return false;

        if (btype == 0) {
            br.bitBuf = 0;
            br.bitCnt = 0;
            if (br.pos + 4 > br.size) return false;
            uint16_t len  = (uint16_t)(br.data[br.pos] | (br.data[br.pos + 1] << 8));
            uint16_t nlen = (uint16_t)(br.data[br.pos + 2] | (br.data[br.pos + 3] << 8));
            br.pos += 4;
            if ((uint16_t)(len ^ nlen) != 0xFFFFu) return false;
            if (br.pos + len > br.size || outPos + len > dstCap) return false;
            memcpy(dst + outPos, br.data + br.pos, len);
            br.pos += len;
            outPos += len;
        } else if (btype == 1 || btype == 2) {
            HuffTree litTree, distTree;
            uint8_t lengths[320];
            if (btype == 1) {
                for (int i = 0; i <= 143; ++i) lengths[i] = 8;
                for (int i = 144; i <= 255; ++i) lengths[i] = 9;
                for (int i = 256; i <= 279; ++i) lengths[i] = 7;
                for (int i = 280; i <= 287; ++i) lengths[i] = 8;
                if (!BuildHuffTree(&litTree, lengths, 288)) return false;
                for (int i = 0; i < 32; ++i) lengths[i] = 5;
                if (!BuildHuffTree(&distTree, lengths, 32)) return false;
            } else {
                int hlit  = (int)br.ReadBits(5, &ok) + 257;
                int hdist = (int)br.ReadBits(5, &ok) + 1;
                int hclen = (int)br.ReadBits(4, &ok) + 4;
                if (!ok || hlit > 286 || hdist > 30) return false;
                uint8_t clLens[19];
                memset(clLens, 0, sizeof(clLens));
                for (int i = 0; i < hclen; ++i) {
                    clLens[kCodeLenOrder[i]] = (uint8_t)br.ReadBits(3, &ok);
                }
                if (!ok) return false;
                HuffTree clTree;
                if (!BuildHuffTree(&clTree, clLens, 19)) return false;
                int total = hlit + hdist;
                int idx = 0;
                while (idx < total) {
                    int sym = br.DecodeHuff(&clTree, &ok);
                    if (!ok || sym < 0) return false;
                    if (sym < 16) {
                        lengths[idx++] = (uint8_t)sym;
                    } else if (sym == 16) {
                        if (idx == 0) return false;
                        int rep = (int)br.ReadBits(2, &ok) + 3;
                        uint8_t prev = lengths[idx - 1];
                        if (!ok || idx + rep > total) return false;
                        while (rep--) lengths[idx++] = prev;
                    } else if (sym == 17) {
                        int rep = (int)br.ReadBits(3, &ok) + 3;
                        if (!ok || idx + rep > total) return false;
                        while (rep--) lengths[idx++] = 0;
                    } else if (sym == 18) {
                        int rep = (int)br.ReadBits(7, &ok) + 11;
                        if (!ok || idx + rep > total) return false;
                        while (rep--) lengths[idx++] = 0;
                    } else {
                        return false;
                    }
                }
                if (!BuildHuffTree(&litTree, lengths, hlit)) return false;
                if (!BuildHuffTree(&distTree, lengths + hlit, hdist)) return false;
            }

            for (;;) {
                int sym = br.DecodeHuff(&litTree, &ok);
                if (!ok || sym < 0) return false;
                if (sym < 256) {
                    if (outPos >= dstCap) return false;
                    dst[outPos++] = (uint8_t)sym;
                } else if (sym == 256) {
                    break;
                } else if (sym <= 285) {
                    int li = sym - 257;
                    size_t len = kLenBase[li] + br.ReadBits(kLenExtra[li], &ok);
                    int dsym = br.DecodeHuff(&distTree, &ok);
                    if (!ok || dsym < 0 || dsym >= 30) return false;
                    size_t dist = kDistBase[dsym] + br.ReadBits(kDistExtra[dsym], &ok);
                    if (!ok || dist == 0 || dist > outPos || outPos + len > dstCap) return false;
                    for (size_t k = 0; k < len; ++k) {
                        dst[outPos] = dst[outPos - dist];
                        outPos++;
                    }
                } else {
                    return false;
                }
            }
        } else {
            return false;
        }
    } while (!bfinal);

    if (outLen) *outLen = outPos;
    return true;
}

static bool ReadExactAt(HANDLE hf, uint64_t offset, void* buf, DWORD len) {
    LARGE_INTEGER li;
    li.QuadPart = (LONGLONG)offset;
    if (!SetFilePointerEx(hf, li, nullptr, FILE_BEGIN)) return false;
    DWORD got = 0;
    return ReadFile(hf, buf, len, &got, nullptr) && got == len;
}

static bool StrEndsWithI(const char* name, size_t nameLen, const char* suffix) {
    size_t sLen = strlen(suffix);
    if (nameLen < sLen) return false;
    const char* p = name + (nameLen - sLen);
    for (size_t i = 0; i < sLen; ++i) {
        char a = p[i];
        char b = suffix[i];
        if (a >= 'A' && a <= 'Z') a = (char)(a + ('a' - 'A'));
        if (b >= 'A' && b <= 'Z') b = (char)(b + ('a' - 'A'));
        if (a != b) return false;
    }
    return true;
}

// Extracts a named entry from either an Aion XOR-obfuscated .pak OR standard ZIP .pak.
// Caller frees returned buffer via VirtualFree(ptr, 0, MEM_RELEASE).
static uint8_t* ExtractEntryFromAionPak(const wchar_t* pakPath, const char* targetSuffix, size_t* outSize) {
    if (outSize) *outSize = 0;
    HANDLE hf = CreateFileW(pakPath, GENERIC_READ, FILE_SHARE_READ, nullptr, OPEN_EXISTING, FILE_ATTRIBUTE_NORMAL, nullptr);
    if (hf == INVALID_HANDLE_VALUE) return nullptr;

    LARGE_INTEGER fszLi = {};
    if (!GetFileSizeEx(hf, &fszLi) || fszLi.QuadPart < 22 || fszLi.QuadPart > 512LL * 1024 * 1024) {
        CloseHandle(hf);
        return nullptr;
    }
    const uint64_t fileSize = (uint64_t)fszLi.QuadPart;
    const DWORD tailLen = (DWORD)(fileSize < 65558ULL ? fileSize : 65558ULL);
    const uint64_t tailOff = fileSize - tailLen;

    uint8_t* tail = (uint8_t*)VirtualAlloc(nullptr, tailLen, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);
    if (!tail) {
        CloseHandle(hf);
        return nullptr;
    }
    if (!ReadExactAt(hf, tailOff, tail, tailLen)) {
        VirtualFree(tail, 0, MEM_RELEASE);
        CloseHandle(hf);
        return nullptr;
    }

    // Locate EOCD: Aion PAK (AF B4 FA F9) or standard ZIP (50 4B 05 06)
    int eocdPos = -1;
    bool isAionPak = false;
    for (int i = (int)tailLen - 22; i >= 0; --i) {
        if (tail[i] == 0xAF && tail[i + 1] == 0xB4 && tail[i + 2] == 0xFA && tail[i + 3] == 0xF9) {
            eocdPos = i;
            isAionPak = true;
            break;
        }
        if (tail[i] == 0x50 && tail[i + 1] == 0x4B && tail[i + 2] == 0x05 && tail[i + 3] == 0x06) {
            eocdPos = i;
            isAionPak = false;
            break;
        }
    }
    if (eocdPos < 0) {
        VirtualFree(tail, 0, MEM_RELEASE);
        CloseHandle(hf);
        return nullptr;
    }

    const uint16_t numEntries = *(const uint16_t*)(tail + eocdPos + 10);
    const uint32_t cdSize     = *(const uint32_t*)(tail + eocdPos + 12);
    const uint32_t cdOffset   = *(const uint32_t*)(tail + eocdPos + 16);
    VirtualFree(tail, 0, MEM_RELEASE);

    if (cdSize == 0 || cdSize > 16u * 1024u * 1024u || (uint64_t)cdOffset + cdSize > fileSize) {
        CloseHandle(hf);
        return nullptr;
    }

    uint8_t* cd = (uint8_t*)VirtualAlloc(nullptr, cdSize, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);
    if (!cd) {
        CloseHandle(hf);
        return nullptr;
    }
    if (!ReadExactAt(hf, cdOffset, cd, cdSize)) {
        VirtualFree(cd, 0, MEM_RELEASE);
        CloseHandle(hf);
        return nullptr;
    }

    const uint8_t cdSig[4] = {
        isAionPak ? (uint8_t)0xAF : (uint8_t)0x50,
        isAionPak ? (uint8_t)0xB4 : (uint8_t)0x4B,
        isAionPak ? (uint8_t)0xFE : (uint8_t)0x01,
        isAionPak ? (uint8_t)0xFD : (uint8_t)0x02
    };
    const uint8_t lhSig[4] = {
        isAionPak ? (uint8_t)0xAF : (uint8_t)0x50,
        isAionPak ? (uint8_t)0xB4 : (uint8_t)0x4B,
        isAionPak ? (uint8_t)0xFC : (uint8_t)0x03,
        isAionPak ? (uint8_t)0xFB : (uint8_t)0x04
    };

    uint16_t foundMethod = 0;
    uint32_t foundCompSize = 0, foundOrigSize = 0, foundLocalOff = 0;
    bool found = false;

    uint32_t o = 0;
    for (uint16_t e = 0; e < numEntries && o + 46 <= cdSize; ++e) {
        if (memcmp(cd + o, cdSig, 4) != 0) break;
        const uint16_t method   = *(const uint16_t*)(cd + o + 10);
        const uint32_t compSize = *(const uint32_t*)(cd + o + 20);
        const uint32_t origSize = *(const uint32_t*)(cd + o + 24);
        const uint16_t nName    = *(const uint16_t*)(cd + o + 28);
        const uint16_t nExtra   = *(const uint16_t*)(cd + o + 30);
        const uint16_t nCom     = *(const uint16_t*)(cd + o + 32);
        const uint32_t localOff = *(const uint32_t*)(cd + o + 42);
        if (o + 46u + nName + nExtra + nCom > cdSize) break;
        if (StrEndsWithI((const char*)(cd + o + 46), nName, targetSuffix)) {
            foundMethod   = method;
            foundCompSize = compSize;
            foundOrigSize = origSize;
            foundLocalOff = localOff;
            found = true;
            break;
        }
        o += 46u + nName + nExtra + nCom;
    }
    VirtualFree(cd, 0, MEM_RELEASE);

    if (!found || foundOrigSize == 0 || foundOrigSize > 4u * 1024u * 1024u || foundCompSize > 4u * 1024u * 1024u) {
        CloseHandle(hf);
        return nullptr;
    }

    uint8_t lh[30];
    if (!ReadExactAt(hf, foundLocalOff, lh, 30) || memcmp(lh, lhSig, 4) != 0) {
        CloseHandle(hf);
        return nullptr;
    }
    const uint16_t lhName  = *(const uint16_t*)(lh + 26);
    const uint16_t lhExtra = *(const uint16_t*)(lh + 28);
    const uint64_t dataOff = (uint64_t)foundLocalOff + 30ULL + lhName + lhExtra;
    if (dataOff + foundCompSize > fileSize) {
        CloseHandle(hf);
        return nullptr;
    }

    uint8_t* compBuf = (uint8_t*)VirtualAlloc(nullptr, foundCompSize, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);
    if (!compBuf) {
        CloseHandle(hf);
        return nullptr;
    }
    bool readOk = ReadExactAt(hf, dataOff, compBuf, foundCompSize);
    CloseHandle(hf);
    if (!readOk) {
        VirtualFree(compBuf, 0, MEM_RELEASE);
        return nullptr;
    }

    // Descramble first 32 bytes for Aion PAK format
    if (isAionPak && foundCompSize > 0) {
        uint32_t xCount = foundCompSize < 32u ? foundCompSize : 32u;
        uint32_t xOff   = foundCompSize & 0x3FFu;
        for (uint32_t i = 0; i < xCount; ++i) {
            compBuf[i] ^= kAionPakXorTable[xOff + i];
        }
    }

    if (foundMethod == 0) {
        if (outSize) *outSize = foundCompSize;
        return compBuf;
    }
    if (foundMethod != 8) {
        VirtualFree(compBuf, 0, MEM_RELEASE);
        return nullptr;
    }

    uint8_t* outBuf = (uint8_t*)VirtualAlloc(nullptr, foundOrigSize, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);
    if (!outBuf) {
        VirtualFree(compBuf, 0, MEM_RELEASE);
        return nullptr;
    }
    size_t inflated = 0;
    bool infOk = InflateRaw(compBuf, foundCompSize, outBuf, foundOrigSize, &inflated);
    VirtualFree(compBuf, 0, MEM_RELEASE);
    if (!infOk || inflated != foundOrigSize) {
        VirtualFree(outBuf, 0, MEM_RELEASE);
        return nullptr;
    }
    if (outSize) *outSize = inflated;
    return outBuf;
}

// Decodes a DXT1 DDS mip-0 (e.g. official deva_fountainwave01a.dds 256x256) into luminance [0..255]
static bool DecodeDxt1DdsLuminance(
    const uint8_t* dds, size_t ddsSize,
    uint32_t* outW, uint32_t* outH,
    uint8_t* outLumBuf, size_t outLumCap
) {
    if (!dds || ddsSize < 128 || memcmp(dds, "DDS ", 4) != 0) return false;
    const uint32_t h = *(const uint32_t*)(dds + 12);
    const uint32_t w = *(const uint32_t*)(dds + 16);
    if (w < 16 || w > 1024 || h < 16 || h > 1024 || (w & 3u) || (h & 3u)) return false;
    if (memcmp(dds + 84, "DXT1", 4) != 0) return false;
    const size_t bxCount = w / 4;
    const size_t byCount = h / 4;
    const size_t neededDds = 128 + bxCount * byCount * 8;
    if (ddsSize < neededDds || (size_t)w * (size_t)h > outLumCap) return false;

    const uint8_t* src = dds + 128;
    for (size_t by = 0; by < byCount; ++by) {
        for (size_t bx = 0; bx < bxCount; ++bx) {
            const uint16_t c0   = *(const uint16_t*)(src + 0);
            const uint16_t c1   = *(const uint16_t*)(src + 2);
            const uint32_t bits = *(const uint32_t*)(src + 4);
            src += 8;

            uint32_t r0 = ((c0 >> 11) & 31u) * 255u / 31u;
            uint32_t g0 = ((c0 >> 5)  & 63u) * 255u / 63u;
            uint32_t b0 = ( c0        & 31u) * 255u / 31u;
            uint32_t r1 = ((c1 >> 11) & 31u) * 255u / 31u;
            uint32_t g1 = ((c1 >> 5)  & 63u) * 255u / 63u;
            uint32_t b1 = ( c1        & 31u) * 255u / 31u;

            uint8_t lums[4];
            lums[0] = (uint8_t)((r0 * 77u + g0 * 150u + b0 * 29u) >> 8);
            lums[1] = (uint8_t)((r1 * 77u + g1 * 150u + b1 * 29u) >> 8);
            if (c0 > c1) {
                uint32_t r2 = (2u * r0 + r1) / 3u, g2 = (2u * g0 + g1) / 3u, b2 = (2u * b0 + b1) / 3u;
                uint32_t r3 = (r0 + 2u * r1) / 3u, g3 = (g0 + 2u * g1) / 3u, b3 = (b0 + 2u * b1) / 3u;
                lums[2] = (uint8_t)((r2 * 77u + g2 * 150u + b2 * 29u) >> 8);
                lums[3] = (uint8_t)((r3 * 77u + g3 * 150u + b3 * 29u) >> 8);
            } else {
                uint32_t r2 = (r0 + r1) >> 1, g2 = (g0 + g1) >> 1, b2 = (b0 + b1) >> 1;
                lums[2] = (uint8_t)((r2 * 77u + g2 * 150u + b2 * 29u) >> 8);
                lums[3] = 0;
            }

            for (size_t py = 0; py < 4; ++py) {
                uint8_t* dstRow = outLumBuf + (by * 4 + py) * w + bx * 4;
                for (size_t px = 0; px < 4; ++px) {
                    const uint32_t idx = (bits >> ((py * 4 + px) * 2)) & 3u;
                    dstRow[px] = lums[idx];
                }
            }
        }
    }
    if (outW) *outW = w;
    if (outH) *outH = h;
    return true;
}

// Converts official Sanctum Gate wisp luminance (deva_fountainwave01a.dds: 3..140) into:
//   - outSmokeArgb: dense, organically billowing dark-obsidian/charcoal volumetric smoke texture
//   - outVignetteArgb (optional): matching radial screen-edge black-smoke atmospheric immersion mask
static void BuildVolumetricBlackSmokeBuffers(
    const uint8_t* lum, uint32_t w, uint32_t h,
    uint32_t* outSmokeArgb,
    uint32_t* outVignetteArgb
) {
    const float invW = 1.0f / (float)w;
    const float invH = 1.0f / (float)h;
    for (uint32_t y = 0; y < h; ++y) {
        const float ny = ((float)y + 0.5f) * invH * 2.0f - 1.0f;
        for (uint32_t x = 0; x < w; ++x) {
            const uint32_t idx = y * w + x;
            // Smooth 3x3 micro-blend suppresses DXT1 block edges while preserving wispy turbulence
            const uint32_t xm = (x + w - 1u) % w, xp = (x + 1u) % w;
            const uint32_t ym = (y + h - 1u) % h, yp = (y + 1u) % h;
            float lCenter = (float)lum[idx];
            float lAvg = (lCenter * 4.0f
                + (float)lum[y * w + xm] + (float)lum[y * w + xp]
                + (float)lum[ym * w + x] + (float)lum[yp * w + x]) * 0.125f;

            // Official deva_fountainwave01a.dds wisps sit in lum [3..140]; map cleanly to [0..1]
            float wisp = (lAvg - 3.0f) / 108.0f;
            if (wisp < 0.0f) wisp = 0.0f;
            if (wisp > 1.0f) wisp = 1.0f;
            float shaped = powf(wisp, 0.72f);

            // Base density 0.44 + organic wisp crests up to 1.0 -> thick billowing dark smoke with zero empty holes
            float alphaF = 0.44f + shaped * 0.56f;
            if (alphaF > 1.0f) alphaF = 1.0f;
            uint32_t a = (uint32_t)(alphaF * 255.0f + 0.5f);

            // High-value grayscale-charcoal carrier (155..255) so per-layer vertex diffuse tint controls
            // exact obsidian/charcoal/ash tone without crushing subtle billowing smoke folds to flat black!
            uint32_t cr = (uint32_t)(148.0f + shaped * 107.0f);
            uint32_t cg = (uint32_t)(152.0f + shaped * 103.0f);
            uint32_t cb = (uint32_t)(164.0f + shaped * 91.0f);
            if (cr > 255u) cr = 255u;
            if (cg > 255u) cg = 255u;
            if (cb > 255u) cb = 255u;
            outSmokeArgb[idx] = (a << 24) | (cr << 16) | (cg << 8) | cb;

            if (outVignetteArgb) {
                const float nx = ((float)x + 0.5f) * invW * 2.0f - 1.0f;
                float r = sqrtf(nx * nx * 0.85f + ny * ny);
                float edge = (r - 0.36f) / 0.88f;
                if (edge < 0.0f) edge = 0.0f;
                if (edge > 1.0f) edge = 1.0f;
                float smoothEdge = edge * edge * (3.0f - 2.0f * edge);
                // Keep subtle ambient smoke haze (~14%) in center + dense swirling obsidian clouds at edges
                float vigAlpha = (0.14f + smoothEdge * 0.86f) * (0.58f + shaped * 0.42f);
                if (vigAlpha > 1.0f) vigAlpha = 1.0f;
                uint32_t va = (uint32_t)(vigAlpha * 255.0f + 0.5f);
                uint32_t vr = (uint32_t)(10.0f + shaped * 26.0f);
                uint32_t vg = (uint32_t)(12.0f + shaped * 28.0f);
                uint32_t vb = (uint32_t)(16.0f + shaped * 34.0f);
                outVignetteArgb[idx] = (va << 24) | (vr << 16) | (vg << 8) | vb;
            }
        }
    }
}

} // namespace BrSmokeAsset
