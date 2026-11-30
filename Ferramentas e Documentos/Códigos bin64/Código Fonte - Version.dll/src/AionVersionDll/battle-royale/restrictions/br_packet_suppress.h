#pragma once
// =========================================================================
//  Per-Server Outgoing Packet Suppressor (version.dll -> battle-royale/)
// =========================================================================
//  Intercepts outgoing client packets BEFORE encryption/socket write via
//  s_chargeSendFilterBr (charge_fix.h):
//
//  1. GLOBAL SUPPRESSIONS (ALL 3 GameServers — GameForge, Remake & BR):
//     - Change Channel (C_CHANGE_CHANNEL 0x0146, C_FOLLOW_CHANNEL 0x0147)
//     - Aion Shop (C_SHOP_REQUEST 0x01B0)
//     - Daeva Pass monetization (Unlock Advanced 0x018C, Buy Level 0x018D,
//       Buy Personal Pass 0x0192) — Daeva Pass is 100% unlocked for all!
//
//  2. BATTLE ROYALE ONLY SUPPRESSIONS (strictly when BrIsServerActive()):
//     - All removed BR subsystems (Legion, Friends, Whisper, Broker,
//       Global Auction House, Siel's Anvil, Altar of Transcendence,
//       Storybook, Moreth, Macro, LFG, Trade, Quests, Gather, NPC Buy,
//       Teleport Select, Chat when disabled).
//     - NEVER suppresses Daeva Pass reward claims (CM_BATTLE_PASS_REWARD 0x018F)!
//
//  Zero C++ exceptions (_HAS_EXCEPTIONS=0).
// =========================================================================

#if defined(_M_AMD64)

static bool GlobalIsSuppressedClientWireOpcode(WORD wire) {
    switch (wire) {
        // Globally removed across ALL 3 GameServers:
        case 0x0146: // C_CHANGE_CHANNEL (dec 0xAC)
        case 0x0147: // C_FOLLOW_CHANNEL (dec 0xAD)
        case 0x01B0: // C_SHOP_REQUEST (dec 0xC2 — Aion Shop)
        case 0x018C: // C_BATTLEPASS_UNLOCK_ADVANCED (Game.dll 0x48CEB8)
        case 0x018D: // C_BATTLEPASS_BUY_LEVEL (Game.dll 0x48CCFA)
        case 0x0192: // C_BATTLEPASS_BUY_PERSONAL (Game.dll 0x490A5F)
            return true;
        default:
            return false;
    }
}

static bool BrIsSuppressedClientWireOpcode(WORD wire) {
    switch (wire) {
        // Siel's Anvil / Siel's Hammer
        case 0x01F5: // CM_SIEL_HAMMER
        case 0x0220: // CM_SIEL_HAMMER_CANCEL
        case 0x01FA: // CM_SIEL_ANVIL
        case 0x01FB: // CM_SIEL_ANVIL_CANCEL

        // Global Auction House
        case 0x01E6: // CM_GLOBAL_TRADE_STATE
        case 0x01E7: // CM_GLOBAL_TRADE_HISTORY
        case 0x01EC: // CM_GLOBAL_TRADE_BUY
        case 0x01ED: // CM_GLOBAL_TRADE_COMMIT
        case 0x01EE: // CM_GLOBAL_TRADE_LIST
        case 0x01EF: // CM_GLOBAL_TRADE_MYLIST
        case 0x01F0: // CM_GLOBAL_TRADE_COLLECT
        case 0x01F1: // CM_GLOBAL_TRADE_AVG_PRICE
        case 0x01F2: // CM_GLOBAL_TRADE_CANCEL
        case 0x01F3: // CM_GLOBAL_TRADE_SALESLOG

        // Broker
        case 0x0134: // CM_BUY_BROKER_ITEM
        case 0x0135: // CM_REGISTER_BROKER_ITEM
        case 0x0137: // CM_BROKER_REGISTERED
        case 0x0139: // CM_BROKER_LIST
        case 0x0170: // CM_BROKER_SETTLE_ACCOUNT
        case 0x0172: // CM_BROKER_CANCEL_REGISTERED
        case 0x0173: // CM_BROKER_SETTLE_LIST

        // Macro
        case 0x017D: // CM_MACRO_CREATE
        case 0x0142: // CM_MACRO_DELETE

        // LFG / Find Group
        case 0x02DF: // CM_FIND_GROUP
        case 0x012F: // CM_CHAT_GROUP_INFO (Recruit Group link)

        // Friends / Blocklist / Online Player Search
        case 0x013C: // CM_SHOW_FRIENDLIST
        case 0x013D: // CM_FRIEND_ADD
        case 0x0102: // CM_FRIEND_DEL
        case 0x0148: // CM_FRIEND_STATUS
        case 0x014A: // CM_SHOW_BLOCKLIST
        case 0x0144: // CM_BLOCK_ADD
        case 0x0145: // CM_BLOCK_DEL
        case 0x0141: // CM_BLOCK_SET_REASON
        case 0x014D: // CM_PLAYER_SEARCH

        // Legion / Find Legion
        case 0x00F5: // Legion history
        case 0x00FD: // Legion ops
        case 0x00FF: // Legion ops
        case 0x0126: // Legion emblem/info
        case 0x01E8: // Legion search
        case 0x01EA: // Legion join req
        case 0x01EB: // Legion join cancel

        // Manual Group Invite (BR groups are created strictly by BR AutoGroup service)
        case 0x0113: // CM_INVITE_TO_GROUP

        // Altar of Transcendence / Item Compose / Upgrade / Moreth
        case 0x022E: // CM_ITEM_COMPOSE
        case 0x01FC: // CM_ITEM_UPGRADE
        case 0x0230: // CM_ITEM_UPGRADE_CANCEL
        case 0x01E3: // CM_MOROS_RECORD

        // Instance Queue Info (note: AutoGroup confirm/register uses a distinct opcode, NOT 0x1B3)
        case 0x01B3: // CM_INSTANCE_INFO

        // Book of Legends (Storybook)
        case 0x0196: // CM_STORYBOOK_APPRAISE
        case 0x0197: // CM_STORYBOOK_DISASSEMBLE
        case 0x019E: // CM_STORYBOOK_REGISTER

        // Reassign (Item Skill Enchant)
        case 0x01FD: // CM_ITEM_SKILL_REASSIGN
        case 0x01C2: // CM_ITEM_SKILL_REASSIGN_SELECT

        // Trade / Private Store / View Player Details / NPC Buy / Gather
        case 0x00C1: // CM_BUY_ITEM (removed in BR)
        case 0x00E1: // CM_GATHER (removed in BR)
        case 0x012E: // CM_EXCHANGE_OK
        case 0x0130: // CM_EXCHANGE_ADD_KINAH
        case 0x0131: // CM_EXCHANGE_LOCK
        case 0x0132: // CM_EXCHANGE_ADD_ITEM
        case 0x013A: // CM_PRIVATE_STORE_NAME
        case 0x0106: // CM_VIEW_PLAYER_DETAILS

        // Survey / Questionnaire
        case 0x0163: // CM_QUESTIONNAIRE

        // Map Hotspot / Teleport Select (inactive maps)
        case 0x0231: // CM_BIND_POINT_TELEPORT
        case 0x0116: // CM_TELEPORT_SELECT
        case 0x016E: // CM_TELEPORT_SELECT alias

        // Quests / Crafting Recipes / Unknown packets removed in BR
        case 0x0122: // CM_DELETE_QUEST
        case 0x014C: // CM_RECIPE_LIST
        case 0x01BF: // CM_QUEST_TELEPORT
            return true;

        // Public Chat / Whisper / ChatServer Auth (suppressed when chat disabled in BR)
        case 0x00E9: // CM_CHAT_MESSAGE_PUBLIC
        case 0x00CE: // CM_CHAT_MESSAGE_WHISPER
        case 0x017C: // CM_CHAT_AUTH
            return InterlockedCompareExchange(&s_brDisableChatInput, 0, 0) != 0;

        default:
            return false;
    }
}

static bool BrSuppressOutgoingPacket(void* /*connection*/, BYTE* buffer, int length, INT_PTR* result) {
    if (!buffer || length < 7) return false;
    const WORD wire = *(const WORD*)(buffer + 2);
    if (*(const WORD*)(buffer + 5) != (WORD)~wire) return false;

    if (GlobalIsSuppressedClientWireOpcode(wire) ||
        (BrIsServerActive() && BrIsSuppressedClientWireOpcode(wire))) {
        if (result) *result = (INT_PTR)length;
        return true; // Silently suppressed before encryption/network send
    }
    return false;
}

static void InstallBrPacketSuppress(HMODULE) {
    s_chargeSendFilterBr = &BrSuppressOutgoingPacket;
}
#else
static void InstallBrPacketSuppress(HMODULE) {}
#endif
