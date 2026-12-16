package com.aionemu.gameserver.network.factories;

import java.lang.reflect.Constructor;
import java.util.EnumSet;
import java.util.Set;

import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

import com.aionemu.gameserver.network.aion.AionClientPacket;
import com.aionemu.gameserver.network.aion.AionConnection.State;
import com.aionemu.gameserver.network.aion.AionPacketHandler;
import com.aionemu.gameserver.network.aion.clientpackets.*;

/**
 * @author Lost Academy Group
 */
public class AionPacketHandlerFactory {

	private static final Logger log = LoggerFactory.getLogger(AionPacketHandlerFactory.class);

	private final AionPacketHandler handler;

	public static AionPacketHandlerFactory getInstance() {
		return SingletonHolder.instance;
	}

	public AionPacketHandlerFactory() {
		handler = new AionPacketHandler();

		// ==========================================
		// CONNECTED / AUTH HANDSHAKE (5.0 Classic)
		// ==========================================
		addPacket(CM_VERSION_CHECK.class, 0xF2, State.CONNECTED); // 0x0000 VERSION
		addPacket(CM_TIME_CHECK.class, 0xE0, State.CONNECTED, State.AUTHED, State.IN_GAME); // 0x0012 SYNC_TIME
		addPacket(CM_L2AUTH_LOGIN_CHECK.class, 0x182, State.CONNECTED); // 0x00F0 HQ_LOGIN
		addPacket(CM_L2AUTH_LOGIN_CHECK.class, 0x117, State.CONNECTED); // 0x005D L2AUTH_LOGIN
		addPacket(CM_L2AUTH_LOGIN_CHECK.class, 0x11F, State.CONNECTED); // Legacy fallback
		addPacket(CM_AUTH_SUCCESS.class, 0x00E2, State.AUTHED); // 0x00E2 READY_ENTER_WORLD_ACK (AUTHED)
		addPacket(CM_AUTH_SUCCESS.class, 0x190, State.AUTHED, State.IN_GAME); // 0x0190
		addPacket(CM_AUTH_SUCCESS.class, 0x193, State.AUTHED, State.IN_GAME); // Legacy fallback
		addPacket(CM_LEGION_SEND_EMBLEM_INFO.class, 0x00E2, State.IN_GAME); // 0x00E2 C_REQUEST_GUILD_NAME (IN_GAME)
		addPacket(CM_LEGION_SEND_EMBLEM_INFO.class, 0x10, State.IN_GAME); // Raw alias
		addPacket(CM_MAC_ADDRESS.class, 0x1AC, State.CONNECTED, State.AUTHED); // 0x00D6 MACHINE_INFO (5.0 Classic)

		// ==========================================
		// CHARACTER SELECTION & LOBBY (5.0 Classic)
		// ==========================================
		addPacket(CM_CHARACTER_LIST.class, 0x114, State.AUTHED); // 0x005E SESSION_KEY_ECHO
		addPacket(CM_CHARACTER_LIST.class, 0x11C, State.AUTHED); // Legacy fallback
		addPacket(CM_CREATE_CHARACTER.class, 0x115, State.AUTHED); // 0x005F CREATE_CHARACTER
		addPacket(CM_CREATE_CHARACTER.class, 0x11D, State.AUTHED); // Legacy fallback
		addPacket(CM_DELETE_CHARACTER.class, 0x11A, State.AUTHED); // 0x011A WIRE DELETE_CHARACTER (dec=0x0068)
		addPacket(CM_DELETE_CHARACTER.class, 0x68, State.AUTHED); // Raw alias
		addPacket(CM_RESTORE_CHARACTER.class, 0x11B, State.AUTHED); // 0x011B WIRE RESTORE_CHARACTER (dec=0x0069)
		addPacket(CM_RESTORE_CHARACTER.class, 0x69, State.AUTHED); // Raw alias
		addPacket(CM_CHARACTER_EDIT.class, 0xE5, State.AUTHED); // 0x000F C_EDIT_CHARACTER (5.0 Classic Plastic Surgery confirmation)
		addPacket(CM_CHARACTER_EDIT.class, 0x0F, State.AUTHED); // Raw alias dec
		addPacket(CM_CHARACTER_EDIT.class, 0xED, State.AUTHED); // Legacy fallback
		addPacket(CM_CHECK_NICKNAME.class, 0x143, State.AUTHED); // 0x00B1 CHECK_NICKNAME
		addPacket(CM_CHECK_NICKNAME.class, 0xB1, State.AUTHED); // Raw alias
		addPacket(CM_MAY_LOGIN_INTO_GAME.class, 0x179, State.AUTHED, State.IN_GAME); // 0x008B SA_ACCOUNT_ITEM_QUERY
		addPacket(CM_MAY_LOGIN_INTO_GAME.class, 0x8B, State.AUTHED, State.IN_GAME); // Raw alias
		addPacket(CM_ENTER_WORLD.class, 0xEA, State.AUTHED); // 0x0018 ENTER_WORLD
		addPacket(CM_ENTER_WORLD.class, 0x18, State.AUTHED); // Raw alias
		addPacket(CM_CHARACTER_PASSKEY.class, 0x1A0, State.AUTHED); // 0x00D2 SECOND_PASSWORD
		addPacket(CM_CHARACTER_PASSKEY.class, 0xD2, State.AUTHED); // Raw alias
		addPacket(CM_PING.class, 0xFE, State.AUTHED, State.IN_GAME); // 0x002C C_ALIVE (Game.dll 0x18019BB89, every 180s -> S_ALIVE)
		addPacket(CM_MAY_QUIT.class, 0xEE, State.AUTHED, State.IN_GAME); // Legacy fallback
		addPacket(CM_MAY_QUIT.class, 0x04, State.AUTHED, State.IN_GAME); // Raw alias
		addPacket(CM_QUIT.class, 0xF1, State.AUTHED, State.IN_GAME); // 0x0003 ASK_QUIT
		addPacket(CM_SHOW_BLOCKLIST.class, 0x14A, State.IN_GAME); // 0x00B8 SHOW_BLOCKLIST
		addPacket(CM_SECURITY_TOKEN.class, 0x15A, State.AUTHED, State.IN_GAME); // 0x00A8 C_REQ_WEB_SESSIONKEY (5.0 Classic)
		addPacket(CM_RECONNECT_AUTH.class, 0x17A, State.AUTHED); // 0x0088 C_RECONNECT_AUTH (Classic 5.0)
		addPacket(CM_TURN_OFF_MAINTAIN_SKILL.class, 0xC6, State.IN_GAME); // 0x0024 C_TURN_OFF_MAINTAIN_SKILL (Game.dll 0x18081C62D)
		addPacket(CM_POSITION_SELF.class, 0xE3, State.IN_GAME); // 0x0011 C_BLINK (Game.dll 0x1808A048D)
		addPacket(CM_CLIENTSIDE_NPC_BLINK.class, 0x15F, State.IN_GAME); // 0x00CD C_CLIENTSIDE_NPC_BLINK (Game.dll 0x1808BB5AF)
		addPacket(CM_REJECT_REVIVE.class, 0x160, State.IN_GAME); // 0x0092 C_REJECT_RESURRECT_BY_OTHER (Game.dll 0x1809F5160)
		addPacket(CM_SPIN.class, 0x161, State.IN_GAME); // 0x0093 C_SPIN (Game.dll 0x18091653D)
		addPacket(CM_CLIENT_STAGE_CHANGE.class, 0x22B, State.AUTHED, State.IN_GAME); // 0x00AB troca de cena, sem resposta no oficial

		// ==========================================
		// IN-GAME WORLD & GAMEPLAY (5.0 Classic)
		// ==========================================
		addPacket(CM_LEVEL_READY.class, 0xEB, State.AUTHED, State.IN_GAME); // 0x0019 C_LEVEL_READY (5.0 Classic)
		addPacket(CM_LEVEL_READY.class, 0x19, State.AUTHED, State.IN_GAME); // Alias dec opcode
		addPacket(CM_LEVEL_READY.class, 0x09, State.AUTHED, State.IN_GAME); // Alias 4.8 opcode
		addPacket(CM_UI_SETTINGS.class, 0xE8, State.IN_GAME); // 0x001A UI_SETTINGS
		addPacket(CM_FIND_NPC_POS.class, 0xE9, State.IN_GAME); // 0x000B C_FIND_NPC_POS (Game.dll 0x1808DCE80)
		addPacket(CM_CHAT_MESSAGE_PUBLIC.class, 0x99, State.IN_GAME); // 0x001B C_SAY (Game.dll 0x18019FC73)
		addPacket(CM_PETITION.class, 0x98, State.IN_GAME); // 0x001A C_PETITION (Game.dll 0x180784970)
		addPacket(CM_CHAT_PLAYER_INFO.class, 0xC5, State.IN_GAME); // 0x0027 C_ASK_PC_INFO (Game.dll 0x180893670)
		addPacket(CM_LEGION_MODIFY_EMBLEM.class, 0xF9, State.IN_GAME); // 0x003B C_CHANGE_EMBLEM_VER (Game.dll 0x180893FB0)
		addPacket(CM_LOCATION.class, 0x11C, State.IN_GAME); // 0x008E C_LOCATION (/loc, Game.dll 0x1804C5795)
		addPacket(CM_REMOVE_TITLE.class, 0x11E, State.IN_GAME); // 0x008C C_REMOVE_TITLE (Game.dll 0x18060FFBD)
		addPacket(CM_GROUP_DISTRIBUTION.class, 0x13E, State.IN_GAME); // 0x006C C_SPLIT_GOLD (Game.dll 0x1807850E0)
		addPacket(CM_QUEST_SHARE.class, 0x146, State.IN_GAME); // 0x00A4 C_SHARE_QUEST (Game.dll 0x180619FDC)
		addPacket(CM_CHANGE_BLOCK_NAME.class, 0x14B, State.IN_GAME); // 0x00A9 C_CHANGE_BLOCK_NAME (Game.dll 0x1801A4576)
		addPacket(CM_LEGION_UPLOAD_INFO.class, 0x152, State.IN_GAME); // 0x00A0 C_UPLOAD_GUILD_EMBLEM_IMG_BEGIN (Game.dll 0x180893C80)
		addPacket(CM_LEGION_UPLOAD_EMBLEM.class, 0x153, State.IN_GAME); // 0x00A1 C_UPLOAD_GUILD_EMBLEM_IMG_DATA (Game.dll 0x180893DE0)
		addPacket(CM_RECALLED_BY_OTHER_ANSWER.class, 0x1A6, State.IN_GAME); // 0x00C4 C_RECALLED_BY_OTHER_ANSWER (Game.dll 0x180892320)
		addPacket(CM_REPORT_PLAYER.class, 0x1B2, State.IN_GAME); // 0x00C0 C_ACCUSE_CHARACTER (Game.dll 0x180893800)
		addPacket(CM_CHAT_MESSAGE_WHISPER.class, 0xCE, State.IN_GAME); // 0x0034 [S nome][S mensagem] (capturas oficiais: "Magicarp-Tia" + "ty"); o 0x001C nunca aparece no 5.0
		addPacket(CM_CHAT_MESSAGE_WHISPER.class, 0x96, State.IN_GAME); // Legacy fallback
		addPacket(CM_ATTACK.class, 0xD2, State.IN_GAME); // 0x0020 ATTACK
		addPacket(CM_CASTSPELL.class, 0xD3, State.IN_GAME); // 0x0021 USE_SKILL
		addPacket(CM_TOGGLE_SKILL_DEACTIVATE.class, 0xD0, State.IN_GAME); // 0x0022 TOGGLE_SKILL
		// Disparo das skills Charge do Bard: o opcode do Live 5.8 (dec 0xEA, cru 0x198) e, no 5.0, a expansao da lista de cabelo do Wardrobe.
		// O charge_fix.h manda dec 0x3E0 (cru 0x492), fora da faixa de todo pacote do cliente 5.0.
		addPacket(CM_USE_CHARGE_SKILL.class, 0x492, State.IN_GAME);
		addPacket(CM_USER_CLASSIC_HAIRSTYLE_EXTEND.class, 0x198, State.IN_GAME); // dec 0xEA [H 1][C 1 Quna, 2 item] (serializador 0x11A)
		addPacket(CM_USER_CLASSIC_HAIRSTYLE.class, CM_USER_CLASSIC_HAIRSTYLE.REGISTER, State.IN_GAME); // dec 0xDE [D item] (serializador 0x116)
		addPacket(CM_USER_CLASSIC_HAIRSTYLE.class, CM_USER_CLASSIC_HAIRSTYLE.DELETE, State.IN_GAME); // dec 0xDF [D entrada] (serializador 0x117)
		addPacket(CM_USER_CLASSIC_HAIRSTYLE.class, CM_USER_CLASSIC_HAIRSTYLE.CHANGE, State.IN_GAME); // dec 0xEB [D entrada] (serializador 0x11B)
		addPacket(CM_REMOVE_ALTERED_STATE.class, 0xD1, State.IN_GAME); // 0x0027 REMOVE_BUFF
		addPacket(CM_USE_ITEM.class, 0xC7, State.IN_GAME); // 0x002D USE_ITEM
		addPacket(CM_USE_ITEM.class, 0xCF, State.IN_GAME); // Legacy fallback
		addPacket(CM_EQUIP_ITEM.class, 0xC4, State.IN_GAME); // 0x002E USE_EQUIPMENT_ITEM
		addPacket(CM_EQUIP_ITEM.class, 0xCC, State.IN_GAME); // Legacy fallback
		addPacket(CM_MOVE.class, 0xC2, State.IN_GAME); // 0x0030 MOVE_NEW
		addPacket(CM_MOVE_IN_AIR.class, 0xC3, State.IN_GAME); // 0x0031 PATH_FLY
		addPacket(CM_QUESTION_RESPONSE.class, 0xC0, State.IN_GAME); // 0x0032 QUESTION_RESPONSE
		addPacket(CM_BUY_ITEM.class, 0xC1, State.IN_GAME); // 0x0033 BUY_SELL
		addPacket(CM_TARGET_SELECT.class, 0xCD, State.IN_GAME); // 0x0037 CHANGE_TARGET
		addPacket(CM_OPEN_STATICDOOR.class, 0x95, State.IN_GAME); // 0x0017 C_TOGGLE_DOOR (Game.dll 0x1801A0A5C)
		addPacket(CM_INSTANCE_LEAVE.class, 0xFC, State.IN_GAME); // 0x002E C_LEAVE_INSTANTDUNGEON (Game.dll 0x180786D33)
		addPacket(CM_PLAYER_LISTENER.class, 0xCA, State.IN_GAME); // 0x0038 MOVE_OBJECT
		// Console de GM (Game.dll 0x76F460): o modo escolhe o pacote, todos com [S comando]. Modo 0 = fio 0xCB (dec 0x39), o "//" do chat
		// (//wishid veio assim no log de 23/10); modo 1 = 0xC8 (dec 0x3A); modo 2 = 0x176 (dec 0xA8).
		addPacket(CM_BUILDER_COMMAND.class, 0xCB, State.IN_GAME);
		addPacket(CM_BUILDER_CONTROL.class, 0xC8, State.IN_GAME);
		addPacket(CM_DEBUG_COMMAND.class, 0x176, State.IN_GAME);
		addPacket(CM_EMOTION.class, 0xC9, State.IN_GAME); // 0x003B EMOTION
		addPacket(CM_REMOVE_STIGMA.class, 0x136, State.IN_GAME); // 0x003C REMOVE_STIGMA / DESTROY_ITEM ([D itemObjId], distinguished by equipped state)
		addPacket(CM_BROKER_REGISTERED.class, 0x137, State.IN_GAME); // 0x003D BROKER_REGISTERED
		addPacket(CM_ABYSS_RANKING_LEGIONS.class, 0x134, State.IN_GAME); // 0x0076 C_REQUEST_ABYSS_GUILD_INFO (Game.dll 0x18078653F)
		addPacket(CM_PRIVATE_STORE.class, 0x135, State.IN_GAME); // 0x0077 C_PERSONAL_SHOP (Game.dll 0x1805F64B3)
		addPacket(CM_EXCHANGE_REQUEST.class, 0x12D, State.IN_GAME); // 0x003F C_ASK_XCHG (Game.dll 0x1801644F1)
		addPacket(CM_EXCHANGE_ADD_ITEM.class, 0x132, State.IN_GAME); // 0x0040 C_ADD_XCHG
		addPacket(CM_EXCHANGE_ADD_KINAH.class, 0x130, State.IN_GAME); // 0x0042 C_XCHG_GOLD
		addPacket(CM_EXCHANGE_LOCK.class, 0x131, State.IN_GAME); // 0x0043 C_CHECK_XCHG
		addPacket(CM_EXCHANGE_OK.class, 0x126, State.IN_GAME); // 0x0044 C_ACCEPT_XCHG (Game.dll 0x1804F37C1)
		addPacket(CM_EXCHANGE_CANCEL.class, 0x127, State.IN_GAME); // 0x0045 C_CANCEL_XCHG (Game.dll 0x1804F39EC)
		addPacket(CM_WINDSTREAM.class, 0x124, State.IN_GAME); // 0x0046 C_WIND_PATH (Game.dll 0x180782265)
		// 0x0055 = C_ASK_INFO [S nome][D 0] (link "Recruit Group" do chat) -> S_ASK_INFO_RESULT 0x62 (captura oficial de 22/10 06:09).
		addPacket(CM_CHAT_GROUP_INFO.class, 0x12F, State.IN_GAME);
		// O cru 0xF5 (dec 0xFFFF) na 5.0 é [D página][C aba 0..3], o pedido de histórico da Legion (respondido com o S 0x0C da aba).
		addPacket(CM_LEGION_HISTORY.class, 0xF5, State.IN_GAME); // 0xFFFF C_REQUEST_GUILD_HISTORY
		addPacket(CM_INIT_LEVEL.class, 0x12C, State.IN_GAME); // 0x0056 INIT_LEVEL (5.0 Classic)
		// 5.0: o dec 0x0047 é o pedido de amizade [S nome] (captura 06_Sistemas_Novos 2026-10-20 00:30; 3/3 nas capturas), não a loja pessoal
		addPacket(CM_FRIEND_ADD.class, 0x13D, State.IN_GAME); // 0x0047 ADD_BUDDY
		addPacket(CM_PRIVATE_STORE_NAME.class, 0x13A, State.IN_GAME); // 0x0048 PRIVATE_STORE_NAME
		addPacket(CM_SUMMON_COMMAND.class, 0x13B, State.IN_GAME); // 0x0049 SUMMON_COMMAND
		addPacket(CM_BROKER_LIST.class, 0x139, State.IN_GAME); // 0x004B BROKER_LIST
		addPacket(CM_LEGION_WH_KINAH.class, 0x2DE, State.IN_GAME); // 0x005C C_GUILD_FUND (Game.dll 0x1804E0260, [Q amount][C type])
		addPacket(CM_ITEM_REMODEL.class, 0x2D8, State.IN_GAME); // 0x005A C_CHANGE_ITEM_SKIN (Game.dll 0x1805917D7)
		addPacket(CM_BUY_TRADE_IN_TRADE.class, 0x2DA, State.IN_GAME); // 0x0058 C_TRADE_IN (Game.dll 0x180892F56)
		addPacket(CM_PLAY_MOVIE_END.class, 0x123, State.IN_GAME); // 0x0051 PLAY_MOVIE_END
		addPacket(CM_PLAYER_STATUS_INFO.class, 0x112, State.IN_GAME); // 0x0060 PARTY
		addPacket(CM_INVITE_TO_GROUP.class, 0x113, State.IN_GAME); // 0x0061 PARTY_BY_NAME
		addPacket(CM_START_LOOT.class, 0x118, State.IN_GAME); // 0x006A LOOT
		addPacket(CM_LOOT_ITEM.class, 0x119, State.IN_GAME); // 0x006B LOOT_ITEM
		// 5.0: o dec 0x006C é o View Detail (C [D objeto] -> S 0x40, captura outros2 2026-09-22 09:41), não o GROUP_DISTRIBUTION da 4.x;
		// o CM_GROUP_DISTRIBUTION (dividir Kinah) fica sem registro: o 5.0 não tem divisão de Kinah em grupo/aliança
		addPacket(CM_VIEW_PLAYER_DETAILS.class, 0x106, State.IN_GAME); // 0x006C VIEW_PLAYER_DETAILS
		// 5.0: o 0x006E/0x006F da 4.x não são amizade (o 0x006F é um pacote vazio que aparece em combate)
		addPacket(CM_FRIEND_DEL.class, 0x102, State.IN_GAME); // 0x0070 FRIEND_DEL
		addPacket(CM_DUEL_REQUEST.class, 0x100, State.IN_GAME); // 0x0072 DUEL_REQUEST
		addPacket(CM_GAMEGUARD.class, 0x10A, State.IN_GAME); // 0x0078 GG
		addPacket(CM_CLIENT_COMMAND_ROLL.class, 0x109, State.IN_GAME); // 0x007B ROLL
		addPacket(CM_BROKER_CANCEL_REGISTERED.class, 0x172, State.IN_GAME); // 0x0080 BROKER_CANCEL
		addPacket(CM_BROKER_SETTLE_LIST.class, 0x173, State.IN_GAME); // 0x0081 BROKER_SETTLE_LIST
		addPacket(CM_BROKER_SETTLE_ACCOUNT.class, 0x170, State.IN_GAME); // 0x0082 BROKER_SETTLE_ACCOUNT
		addPacket(CM_SHOW_BRAND.class, 0x177, State.IN_GAME); // 0x00B5 C_TACTICS_SIGN (Game.dll 0x180894545)
		addPacket(CM_CHAT_AUTH.class, 0x17C, State.IN_GAME); // 0x0086 SIGN_CLIENT
		addPacket(CM_GROUP_LOOT.class, 0x17B, State.IN_GAME); // 0x0089 GROUP_LOOT
		addPacket(CM_DISTRIBUTION_SETTINGS.class, 0x178, State.IN_GAME); // 0x008A DISTRIBUTION_SETTINGS
		addPacket(CM_CRAFT.class, 0x11F, State.IN_GAME); // 0x008D C_COMBINE (Game.dll 0x180165632 & 0x1805AA3BA)
		addPacket(CM_SIEL_ANVIL.class, 0x1FA, State.IN_GAME); // decoded 0x0108 Siel Anvil, Classic 5.0
		addPacket(CM_SIEL_ANVIL_CANCEL.class, 0x1FB, State.IN_GAME);
		addPacket(CM_SIEL_HAMMER.class, 0x1F5, State.IN_GAME);
		addPacket(CM_SIEL_HAMMER_CANCEL.class, 0x220, State.IN_GAME);
		addPacket(CM_SEND_MAIL.class, 0x166, State.IN_GAME); // 0x0084 C_MAIL_WRITE (Game.dll 0x1808949A2)
		addPacket(CM_CHANGE_CHANNEL.class, 0x17E, State.IN_GAME); // 0x00AC C_CHANGE_CHANNEL (Game.dll 0x18089541B)
		addPacket(CM_CHECK_MAIL_LIST.class, 0x167, State.IN_GAME); // 0x008D C_MAIL_LIST (5.0 Classic: [C só expresso], captura Black Cloud Mail)
		addPacket(CM_READ_MAIL.class, 0x164, State.IN_GAME); // 0x008E C_MAIL_READ (5.0 Classic: [D carta], respondido pelo S_MAIL tipo 3)
		addPacket(CM_GET_MAIL_ATTACHMENT.class, 0x16A, State.IN_GAME); // 0x0098 GET_MAIL_ATTACHMENT
		addPacket(CM_DELETE_MAIL.class, 0x16B, State.IN_GAME); // 0x0099 DELETE_MAIL
		addPacket(CM_READ_EXPRESS_MAIL.class, 0x150, State.IN_GAME); // 0x00A2 READ_EXPRESS_MAIL
		// 0x00A9 é a escolha da caixa selectable, não BLACKCLOUD_MAIL_OPEN: nas capturas só aparece (4x, 9 b [obj][0][índice]) logo depois do S 0x104
		addPacket(CM_SELECT_DECOMPOSABLE.class, 0x15B, State.IN_GAME); // 0x00A9 C_SELECT_DISASSEMBLY_ITEM
		addPacket(CM_NPSHOP_GOODS_LIST.class, 0x157, State.IN_GAME); // 0x009D C_SA_GOODSLIST (Black Cloud Mail, sem corpo)
		addPacket(CM_NPSHOP_GOODS_RECV.class, 0x154, State.IN_GAME); // 0x009E C_SA_CONFIRMGOODS (Black Cloud Mail, [Q mercadoria])
		addPacket(CM_NPSHOP_GOODS_COUNT.class, 0x158, State.IN_GAME); // 0x00AA C_REQUEST_NPSHOP_GOODS_COUNT (sempre seguido do S 0x10A nas capturas)
		addPacket(CM_REPLACE_ITEM.class, 0x140, State.IN_GAME); // 0x00B2 REPLACE_ITEM
		addPacket(CM_BLOCK_SET_REASON.class, 0x141, State.IN_GAME); // 0x00B3 BLOCK_SET_REASON
		addPacket(CM_MOVE_ITEM.class, 0x14E, State.IN_GAME); // 0x00B4 MOVE_ITEM (5.0 Classic: [D obj][C origem][C destino][H slot], 366 pacotes de 8 b nas capturas)
		// 5.0: bloquear = dec 0x00AE [S nome][S motivo] e desbloquear = 0x00AF [S nome] (captura 06_Sistemas_Novos 2026-10-20 00:30), não o 0x00B7
		addPacket(CM_BLOCK_ADD.class, 0x144, State.IN_GAME); // 0x00AE BLOCK_ADD
		addPacket(CM_BLOCK_DEL.class, 0x145, State.IN_GAME); // 0x00AF BLOCK_DEL
		addPacket(CM_FRIEND_STATUS.class, 0x148, State.IN_GAME); // 0x00BA FRIEND_STATUS
		addPacket(CM_INSTANCE_INFO.class, 0x1B3, State.IN_GAME); // 0x00C1 INSTANCE_DUNGEON_COOLTIMES
		addPacket(CM_BOARD_BUSINESS.class, 0x1BE, State.IN_GAME); // 0x00C4 BOARD_BUSINESS
		addPacket(CM_QUEST_TELEPORT.class, 0x1B4, State.IN_GAME); // 0x00BE C_REQUEST_TELEPORT_TO_NPC (5.0 Classic Quest Teleport Icon)
		addPacket(CM_QUEST_TELEPORT.class, 0x00BE, State.IN_GAME); // Raw alias dec 0x00BE
		addPacket(CM_CLIENT_PERF_METRICS.class, 0x1BF, State.IN_GAME); // 0x00ED C_UNNAMED_00ED (Game.dll 0x180783B30, 21B client telemetry)
		addPacket(CM_SUMMON_ATTACK.class, 0x15E, State.IN_GAME); // 0x00A4 SUMMON_ATTACK (5.0 Classic: [D summon][D alvo][C][H tempo][C], 43 pacotes de 12 b nas capturas do Spirit Master)
		addPacket(CM_SUMMON_CASTSPELL.class, 0x15C, State.IN_GAME); // 0x00A6 SUMMON_CASTSPELL (5.0 Classic: [D summon][H skill][C 1][D alvo][F], 25 pacotes de 15 b)
		addPacket(CM_ABYSS_RANKING_PLAYERS.class, 0x1AF, State.AUTHED, State.IN_GAME); // 0x00BD C_REQUEST_ABYSS_RANKER_INFO (Game.dll 0x1807866CF)
		addPacket(CM_AUTO_GROUP.class, 0x1AB, State.IN_GAME); // 0x00D9 AUTO_GROUP
		addPacket(CM_SUMMON_MOVE.class, 0x1A8, State.IN_GAME); // 0x00DA SUMMON_MOVE
		addPacket(CM_SUMMON_EMOTION.class, 0x1A9, State.IN_GAME); // 0x00DB SUMMON_EMOTION
		// sem CM_CUSTOM_SETTINGS no cru 0xE6: no 5.0 o dec 0x000C vem sempre vazio, antes dos dois C 0x1A que salvam a interface ao sair ou trocar
		// de personagem (23 de 23 nas capturas, sem resposta); lido como [H display][H deny] zerava o esconder capacete/capa e as recusas.
		addPacket(CM_UI_SETTINGS_BEGIN.class, 0xE6, State.IN_GAME); // 0x0004 C_READY_TO_QUIT, vazio, antes do UI_SETTINGS
		addPacket(CM_CHECK_LEVEL_DATA_VERSION.class, 0xE4, State.AUTHED, State.IN_GAME); // 0x0006 C_CHECK_LEVEL_DATA_VERSION (Game.dll 0x18015D7DE)
		addPacket(CM_SET_NOTE.class, 0xF8, State.IN_GAME); // 0x000A SAVE_CLIENT_SETTINGS
		addPacket(CM_DIALOG_SELECT.class, 0xF4, State.IN_GAME); // 0xFFFE DIALOG_SELECT
		addPacket(CM_TELEPORT_ANIMATION_DONE.class, 0x9D, State.IN_GAME); // 0xFFE7 TELEPORT_ANIMATION_DONE
		addPacket(CM_TITLE_SET.class, 0x169, State.IN_GAME); // 0x009B TITLE_SET
		addPacket(CM_QUESTIONNAIRE.class, 0x163, State.IN_GAME); // 0x0091 QUESTIONNAIRE
		// MOVE_ITEM e SPLIT_ITEM da 5.0 sao dec 0x00B4/0x00B5 (registrados acima e abaixo); dec 0x009C/0x009D nunca aparecem nas capturas
		addPacket(CM_DELETE_QUEST.class, 0x122, State.IN_GAME); // DELETE_QUEST
		// C_DEAD_RESTART na 5.0 é dec 0x000D [C tipo]: 7 de 7 nas capturas, sempre depois do S_RESURRECT_INFO (0xC0) e seguido da ressurreição.
		// O dec 0x0005 da 4.8 é outro pacote na 5.0 (7 b, 08 00 00 00 00 00 00, um por sessão), que o CM_REVIVE lia como revive no obelisco.
		addPacket(CM_REVIVE.class, 0xE7, State.IN_GAME); // 0x000D C_DEAD_RESTART (5.0 Classic)
		// C_GUILD: [C 08][D 0][H 0] -> S_GUILD_INFO depois de cada troca de mapa (83 de 100). Criar, convidar, cargo e aviso conferidos na
		// criação da Lost Academy (22/09 10:23); ver CM_LEGION.
		addPacket(CM_LEGION.class, 0x00FF, State.IN_GAME); // 0x0005 C_GUILD
		addPacket(CM_REVIVE.class, 0x0005, State.IN_GAME); // Raw alias
		addPacket(CM_REVIVE.class, 0xEF, State.IN_GAME); // Legacy fallback
		addPacket(CM_BIND_POINT_TELEPORT.class, 0x231, State.IN_GAME); // 0x0143 C_HOTSPOT: [C 1][D hotspot][Q kinah] (captura oficial 21/10, teleporte pelo mapa)
		addPacket(CM_TELEPORT_SELECT.class, 0x116, State.IN_GAME); // 0x005C TELEPORT_SELECT (5.0 Classic wire)
		addPacket(CM_TELEPORT_SELECT.class, 0x005C, State.IN_GAME); // Raw alias dec 0x005C
		addPacket(CM_TELEPORT_SELECT.class, 0x16E, State.IN_GAME); // 0x0094 TELEPORT_SELECT (Flight & Teleport NPCs)
		addPacket(CM_PET.class, 0x94, State.IN_GAME); // 0x0016 C_FUNCTIONAL_PET (Game.dll 0x1801640D2)
		addPacket(CM_PET_EMOTE.class, 0x97, State.IN_GAME); // 0x0015 C_FUNCTIONAL_PET_MOVE (Game.dll 0x1807878B3)
		addPacket(CM_PLAYER_SEARCH.class, 0x14D, State.IN_GAME); // 0x00B7 busca de jogadores, 64 b -> S_SEARCH_USER_RESULT 0xD2 (capturas oficiais); o 0x009F é um pacote de 4 b do login
		addPacket(CM_PING_REQUEST.class, 0x105, State.IN_GAME); // 0x006F vazio -> S_PING 0x7F [C 4], um por pedido (captura de combate de 14/09)
		addPacket(CM_MOTION.class, 0x125, State.IN_GAME); // 0x004F MOTION (motion.pcapng; o 0x12D = dec 0x0057 nunca chega)
		addPacket(CM_FUSION_WEAPONS.class, 0x15D, State.IN_GAME); // 0x00CF C_COMPOUND_2H_WEAPON (Game.dll 0x1804CFB2A)
		addPacket(CM_BREAK_WEAPONS.class, 0x1A2, State.IN_GAME); // 0x00D0 C_REMOVE_COMPOUND
		addPacket(CM_CAPTCHA.class, 0x9C, State.IN_GAME); // 0x000E C_CAPTCHA (Game.dll 0x1804B14FF)
		// 5.0: o dec 0xFFE4 é o [H display][H deny] de esconder capacete/capa (2/2 nas capturas, S 0xB7 de volta), não o PET_EMOTE
		addPacket(CM_CUSTOM_SETTINGS.class, 0x9E, State.IN_GAME); // 0xFFE4 CUSTOM_SETTINGS
		addPacket(CM_CUBE_EXPAND.class, 0x1B8, State.IN_GAME); // decoded 0x00CA CUBE_EXPAND (Classic 5.0: [C type], no NPC id)
		addPacket(CM_COMBAT_TALENT_REWARD.class, 0x1E5, State.IN_GAME); // decoded 0x010F [H rewardId]
		addPacket(CM_MANASTONE.class, 0x128, State.IN_GAME); // MANASTONE / ENCHANMENT_STONES
		addPacket(CM_GODSTONE_SOCKET.class, 0x2D9, State.IN_GAME); // 0x022B GIVE_ITEM_PROC
		addPacket(CM_GODSTONE_CLEAR.class, 0x1F9, State.IN_GAME); // 0x010B GIVE_ITEM_PROC_CLEAR
		addPacket(CM_GATHER.class, 0xE1, State.IN_GAME); // GATHER
		addPacket(CM_MACRO_DELETE.class, 0x142, State.IN_GAME); // MACRO_DELETE
		// sem o CM_MACRO_CREATE no cru 0x145: no 5.0 é o desbloquear (0x00AF); a macro fica no 0x017D
		// CM_ABYSS_RANKING_PLAYERS movido para 0x1AF (C_REQUEST_ABYSS_RANKER_INFO); 0x177 é CM_SHOW_BRAND (C_TACTICS_SIGN)
		// 5.0: o dec 0x0046 é o pedido da lista de amigos, sempre vazio (36/36 nas capturas; responde S 0x83), não o WINDSTREAM
		addPacket(CM_SHOW_FRIENDLIST.class, 0x13C, State.IN_GAME); // 0x0046 QUERY_BUDDY
		// 0x0226 Sanctification de um item pelo NPC (ação 75) [D npc][C nível][H n][n x D item]: 2 de 2 na captura de 2026-10-18 17:22. O cru 0x124
		// (0x4E) da 4.x é outro pacote no 5.0 (33 nas capturas, 12 b, sem carga)
		addPacket(CM_CHARGE_ITEM.class, 0x2DC, State.IN_GAME);
		// busca de Legion e candidatura (Nova Pasta 2026-09-29 16:49); os stubs GUILD_JOIN_REQUEST/CANCEL estavam trocados com a busca
		addPacket(CM_LEGION_SEARCH.class, 0x1EA, State.IN_GAME); // dec 0x118 [C modo][H 0 | S nome] -> S 0x150
		addPacket(CM_LEGION_APPLY.class, 0x1EB, State.IN_GAME); // dec 0x119 [D Legion][S nome][C 0][S apresentação] -> S 0x151
		addPacket(CM_LEGION_APPLY_CANCEL.class, 0x1E8, State.IN_GAME); // dec 0x11A [D Legion] -> S 0x151 vazio
		// [D Legion] -> S_GUILD_EMBLEM_IMG_BEGIN + S_GUILD_EMBLEM_IMG_DATA (12 de 12; 22/09 16:14 e 10:23). Aqui ficava um CM_GUILD_TABS vazio.
		addPacket(CM_LEGION_SEND_EMBLEM.class, 0xFD, State.IN_GAME); // 0x0007 C_REQUEST_GUILD_EMBLEM_IMG
		addPacket(CM_EQUIPMENT_CHANGE.class, 0x182, State.IN_GAME); // EQUIPMENT_CHANGE
		addPacket(CM_EQUIPMENT_CHANGE_USE.class, 0x183, State.IN_GAME); // EQUIPMENT_CHANGE_USE
		// Wardrobe 5.0: capturas 06_Sistemas_Novos_5.0 de 2026-09-21 14:56 e 15:16. A 2.4/2.7 tinha REGISTER..EXTEND seguidos em 0xF5-0xFA.
		addPacket(CM_USER_CLASSIC_WARDROBE_REGISTER.class, 0x184, State.IN_GAME); // 0x00EE [D item] (1 de 1)
		addPacket(CM_USER_CLASSIC_WARDROBE_REMOVE.class, 0x185, State.IN_GAME); // 0x00EF [D entrada] (2 de 2)
		addPacket(CM_USER_CLASSIC_WARDROBE_DYE.class, 0x18A, State.IN_GAME); // 0x00F8 [D entrada][D tinta] (1 de 1)
		addPacket(CM_USER_CLASSIC_WARDROBE_FAVORITE.class, 0x18B, State.IN_GAME); // 0x00F9 [D entrada][C 1] (1 de 1)
		addPacket(CM_USER_CLASSIC_WARDROBE_APPLY.class, 0x188, State.IN_GAME); // 0x00FA [D item][D entrada ou 0] (5 de 5)
		addPacket(CM_USER_CLASSIC_WARDROBE_EXTEND.class, 0x189, State.IN_GAME); // 0x00FB [H 1][C 1 Quna, 2 item]: sem captura, conferido no cliente em 21/09
		addPacket(CM_RECIPE_LIST.class, 0x14C, State.AUTHED, State.IN_GAME); // 0x00B6 RECIPE_LIST (5.0 Classic)
		addPacket(CM_RECIPE_LIST.class, 0xB6, State.AUTHED, State.IN_GAME); // Alias dec opcode
		// Global Auction House 5.0 (capturas de 2026-09-11 a 21). O 0x1ED tinha o CM_GUILD_SEARCH da 4.x, sem ação.
		addPacket(CM_GLOBAL_TRADE_CANCEL.class, 0x1F2, State.IN_GAME); // 0x0100 C_GLOBAL_TRADE_CANCEL [Q anúncio]
		addPacket(CM_GLOBAL_TRADE_SALESLOG.class, 0x1F3, State.IN_GAME); // 0x0101 C_GLOBAL_TRADE_SALESLOG [C][C][C moeda][C][H]
		addPacket(CM_GLOBAL_TRADE_COLLECT.class, 0x1F0, State.IN_GAME); // 0x0102 C_GLOBAL_TRADE_COLLECT [D moeda]
		addPacket(CM_GLOBAL_TRADE_AVG_PRICE.class, 0x1F1, State.IN_GAME); // 0x0103 C_GLOBAL_TRADE_AVG_PRICE [D objeto][D moeda]
		addPacket(CM_GLOBAL_TRADE_STATE.class, 0x1E6, State.IN_GAME); // 0x010C C_GLOBAL_TRADE_STATE, sem corpo, ao abrir a janela
		addPacket(CM_GLOBAL_TRADE_HISTORY.class, 0x1E7, State.IN_GAME); // 0x010D C_GLOBAL_TRADE_HISTORY [C][C][C moeda][C][H]
		addPacket(CM_GLOBAL_TRADE_LIST.class, 0x1EE, State.AUTHED, State.IN_GAME); // 0x0114 C_GLOBAL_TRADE_LIST
		addPacket(CM_GLOBAL_TRADE_MYLIST.class, 0x1EF, State.IN_GAME); // 0x0115 C_GLOBAL_TRADE_MYLIST [D moeda]
		addPacket(CM_GLOBAL_TRADE_BUY.class, 0x1EC, State.IN_GAME); // 0x0116 C_GLOBAL_TRADE_BUY [Q anúncio]
		addPacket(CM_GLOBAL_TRADE_COMMIT.class, 0x1ED, State.IN_GAME); // 0x0117 C_GLOBAL_TRADE_COMMIT [D objeto][Q preço][Q qtd][D moeda]
		addPacket(CM_ITEM_COMPOSE.class, 0x22E, State.IN_GAME); // 0x0154 Altar of Transcendence [D receita][H n][n x (D item, D qtd)][D 0][C fusões]
		addPacket(CM_ITEM_COMPOSE_CANCEL.class, 0x22F, State.IN_GAME); // 0x0155 C_CANCEL_ITEM_COMPOSE [D recipeId] (Game.dll 0x180231D5F)
		addPacket(CM_ACCOUNT_INSTANTDUNGEON.class, 0x2D6, State.IN_GAME); // 0x0054 C_ACCOUNT_INSTANTDUNGEON (Game.dll 0x18018D854)
		addPacket(CM_LEGION_CLEAN_LOBBY.class, 0x1E9, State.AUTHED, State.IN_GAME); // 0x010B C_CLEAN_GUILD_IN_LOBBY (Game.dll 0x180895BC0)
		addPacket(CM_LEGION_OPEN_BUFF.class, 0x19F, State.IN_GAME); // 0x010D C_GUILD_REQUEST_OPEN_BUFF (Game.dll 0x18078E556)
		addPacket(CM_LEGION_BUY_BUFF.class, 0x19C, State.IN_GAME); // 0x010E C_GUILD_USER_BUY_BUFF (Game.dll 0x180897F20)
		addPacket(CM_LEGION_ACTIVE_TREE.class, 0x19D, State.IN_GAME); // 0x010F C_GUILD_REQUEST_ACTIVE_TREE (Game.dll 0x18078E786)
		addPacket(CM_CHANGE_SKILL_SKIN.class, 0x3DD, State.IN_GAME); // 0x014D C_CHANGE_SKILL_SKIN (Game.dll 0x18078F440)
		addPacket(CM_DISASSEMBLY_RETRY.class, 0x223, State.IN_GAME); // 0x0151 C_DISASSEMBLY_RETRY (Game.dll 0x180896EC0)
		addPacket(CM_REQ_EXP_REWARD.class, 0x22A, State.IN_GAME); // 0x014A C_REQ_EXP_REWARD (Game.dll 0x1804F52D3)
		addPacket(CM_REQ_LOGIN_EVENT_REWARD.class, 0x22D, State.IN_GAME); // 0x013F C_REQ_LOGIN_EVENT_REWARD (Game.dll 0x1802B03A0 -> 0x1801D32C0)
		addPacket(CM_REQ_LOGIN_EVENT_INAROW_REWARD.class, 0x232, State.IN_GAME); // 0x0140 C_REQ_LOGIN_EVENT_INAROW_REWARD (Game.dll 0x18089A30E)
		addPacket(CM_REQ_LOGIN_EVENT_REPLENISH_REWARD.class, 0x233, State.IN_GAME); // 0x0141 C_REQ_LOGIN_EVENT_REPLENISH_REWARD (Game.dll 0x1802B0278)
		addPacket(CM_CHARACTER_CHANGE_REQUEST.class, 0x228, State.AUTHED, State.IN_GAME); // C_CHARACTER_CHANGE_REQUEST
		addPacket(CM_CHARACTER_CHANGE_APPLY.class, 0x229, State.AUTHED, State.IN_GAME); // C_CHARACTER_CHANGE_APPLY
		addPacket(CM_CHARACTER_CHANGE_CANCEL.class, 0x3DE, State.AUTHED, State.IN_GAME); // C_CHARACTER_CHANGE_CANCEL
		addPacket(CM_ITEM_SKILL_REASSIGN.class, 0x1FD, State.IN_GAME); // 0x0107 Reassign da skill de equipamento [D item]
		addPacket(CM_COLLECT_OBJECT.class, 0x1C3, State.IN_GAME); // 0x0131 coleta de objeto craft_ui_always [D obj] -> S 0x195 (Balic Treasury 29/10)
		addPacket(CM_ITEM_SKILL_REASSIGN_SELECT.class, 0x1C2, State.IN_GAME); // 0x0130 escolha do Reassign [D item][D skill, 0 mantém]
		addPacket(CM_ITEM_UPGRADE.class, 0x1FC, State.IN_GAME); // 0x0106 Ascend [D receita][D objeto][D opção]
		addPacket(CM_ITEM_UPGRADE_CANCEL.class, 0x230, State.IN_GAME); // 0x0142 C_CANCEL_ITEM_UPGRADE [D itemId]
		addPacket(CM_MOROS_RECORD.class, 0x1E3, State.IN_GAME); // 0x0111 Moreth [H n][n x (D objeto, Q qtd)]
		addPacket(CM_STORYBOOK_APPRAISE.class, 0x196, State.IN_GAME); // 0x00DC Book of Legends, identificação [H n][n x (D objeto, Q qtd)]
		addPacket(CM_STORYBOOK_DISASSEMBLE.class, 0x197, State.IN_GAME); // 0x00DD Book of Legends, desmontagem [H n][n x (D objeto, Q qtd)]
		addPacket(CM_STORYBOOK_REGISTER.class, 0x19E, State.IN_GAME); // 0x00E4 C_USER_STORY_BOOK_REGISTER_ITEM [D livro]
		addPacket(CM_CLIENT_PING_STATE.class, 0x222, State.IN_GAME); // 0x0150 CLIENT_PING_STATE (5.0 Classic)
		addPacket(CM_SHOW_DIALOG.class, 0x00F6, State.IN_GAME); // 0xFFFC USE_OBJECT
		// [D obj do NPC], 4 b, confirmado na captura oficial. Chega tambem em AUTHED: o cliente fecha o dialogo do NPC de cirurgia ja na
		// tela de edicao. O 0xF7 era tratado ali como CM_TIME_CHECK e respondia um S_SYNC_TIME com o id do NPC no lugar do relogio
		addPacket(CM_CLOSE_DIALOG.class, 0x00F7, State.AUTHED, State.IN_GAME); // 0xFFFD STOP_USE_OBJECT
		addPacket(CM_CLIENT_SYNC_ACTION.class, 0x00F0, State.IN_GAME, State.AUTHED); // 0x0002 CLIENT_SYNC_ACTION (5.0 Classic)
		addPacket(CM_CLIENT_PING_SYNC.class, 0x0151, State.IN_GAME, State.AUTHED); // 0x00A3 CLIENT_PING_SYNC (5.0 Classic)
		addPacket(CM_SPLIT_ITEM.class, 0x014F, State.IN_GAME); // 0x00B5 SPLIT_ITEM (5.0 Classic: [D origem][Q qtd][C armazem][D destino][C armazem][H slot], 20 b)
		addPacket(CM_SERIAL_KILLER_LIST.class, 0x01A7, State.IN_GAME); // 0x00C5 C_REQUEST_SERIAL_KILLER_LIST (Game.dll 0x1805B5120)
		addPacket(CM_CLIENT_WORLD_EVENT_ACK.class, 0x01E4, State.IN_GAME); // 0x010E CLIENT_WORLD_EVENT_ACK (5.0 Classic)
		// 0x0225 = C_PARTY_MATCH (Find Group) [C ação]..., resposta S_PARTY_MATCH 0xA5 com a mesma ação (capturas oficiais de 22/09).
		// Estava como CM_CLIENT_STATUS_HEARTBEAT (stub que lia 1 byte e descartava): a ação 0 que o cliente manda no login tem 1 byte.
		// dec 0x225 (mural de grupo). Ao voltar para a seleção de personagem o cliente ainda manda o pedido da lista ([C 0], Game.dll 0x7888E0,
		// limitado por tempo): sem AUTHED caía como desconhecido no log. Sem personagem no mundo não há resposta.
		addPacket(CM_FIND_GROUP.class, 0x02DF, State.AUTHED, State.IN_GAME);

		// Session telemetry & aliases
		addPacket(CM_UI_SETTINGS.class, 0x001A, State.IN_GAME);
		addPacket(CM_CHAT_AUTH.class, 0x0086, State.IN_GAME);
		// sem alias em 0x00C1: esse e o cru do CM_BUY_ITEM (dec 0x0033) e o registro por ultimo apagava a compra e a venda
		// 0x00FE (C_ALIVE), 0x0004 (CM_MAY_QUIT), 0x017A (CM_RECONNECT_AUTH), 0x00E8 (CM_UI_SETTINGS), 0x017C (CM_CHAT_AUTH), 0x01B3 (CM_INSTANCE_INFO) ja registrados acima
		// 0x00C5 ja registrado acima como CM_CHAT_PLAYER_INFO (C_ASK_PC_INFO)
		addPacket(CM_AWAY_STATE.class, 0x03DC, State.IN_GAME, State.AUTHED); // 0x014E C_AWAY_STATE_REQUEST (Game.dll 0x18089A534)
		addPacket(CM_CLIENT_PERF_METRICS.class, 0x0326, State.IN_GAME, State.AUTHED);
		addPacket(CM_CLIENT_PERF_METRICS.class, 0x03DF, State.IN_GAME, State.AUTHED); // 0x0325 client perf/window state ack
		addPacket(CM_CLIENT_PERF_METRICS.class, 0x0325, State.IN_GAME, State.AUTHED);
		// sem alias no cru 0x0122: esse é o CM_DELETE_QUEST (dec 0x50), e o alias o sobrescrevia
		addPacket(CM_PROTOCOL_PING_ACK.class, 0x01D0, State.IN_GAME, State.AUTHED); // 0x0122 PROTOCOL_PING_ACK
		// sem alias no cru 0x0112: esse é o C_PARTY (dec 0x60, CM_PLAYER_STATUS_INFO), e o alias o sobrescrevia (sair do grupo não fazia nada)
		addPacket(CM_CLIENT_TELEMETRY_SYNC.class, 0x01E0, State.IN_GAME, State.AUTHED); // 0x0112 CLIENT_TELEMETRY_SYNC (5.0 Classic)

		// ==========================================
		// RANKING 5.0 (Combat Power Ranking 1000..1003)
		// ==========================================
		addPacket(CM_RANKING_INFO.class, 0x01B6, State.IN_GAME); // 0x01B6 WIRE CM_RANKING_INFO (dec=0x00BC)
		addPacket(CM_RANKING_SUBSCRIBE.class, 0x0181, State.IN_GAME, State.AUTHED); // 0x0181 WIRE CM_RANKING_SUBSCRIBE (dec=0x00F3)

		// ==========================================
		// MEMOPAD & MACRO & LOCATE 5.0
		// ==========================================
		addPacket(CM_MEMO_TOKEN_REQUEST.class, 0x01D2, State.IN_GAME); // 0x0120 MEMOPAD TOKEN REQ
		addPacket(CM_MEMO_TOKEN_ACK.class, 0x01D3, State.IN_GAME); // 0x0121 MEMOPAD TOKEN ACK
		addPacket(CM_MACRO_CREATE.class, 0x017D, State.IN_GAME); // 0x0087 SAVE_MACRO / MEMO
		// 0x0142 (CM_MACRO_DELETE) ja registrado acima
		// dec 0xCE: uso de item de aparência [D tipo][D item] (+ [S nome] nos tipos 0 e 1): 0 renomear personagem, 1 renomear Legion, 2 cosmético
		// (tintura de cabelo etc.). Game.dll 0x718440 (msgs EDIT_CHAR_NAME/EDIT_GUILD_NAME). Estava como CM_LOCATE_PLAYER, que respondia
		// "alvo offline" à tintura.
		addPacket(CM_APPEARANCE.class, 0x01A4, State.IN_GAME);
		addPacket(CM_AIONLOOK_EDIT_CHARACTER.class, 0x01E1, State.IN_GAME); // 0x0113 Aion Look: alterar aparencia/genero (captura oficial aionlook)
		// 5.0: o dec 0x00FC é a compra do buff do ranking (4/4 nas capturas, 16 b); a lista da Auction House é o 0x0114 (cru 0x1EE)
		addPacket(CM_COMBAT_POWER_RANK_BUFF.class, 0x01F6, State.IN_GAME); // 0x00FC buff do 1º lugar do ranking
		addPacket(CM_COMBAT_POWER_RANK_COMMENT.class, 0x01F4, State.IN_GAME); // 0x0134 C_COMBAT_POWER_RANK_COMMENT (Game.dll 0x180899EF0)
		addPacket(CM_RANKING_PLAYER_DETAIL.class, 0x01C1, State.IN_GAME); // 0x0133 lupa do ranking (S 0x02 + S 0x40)
		addPacket(CM_RANKING_BADGE_DISPLAY.class, 0x01BA, State.IN_GAME); // 0x00C8 opção "mostrar ranking badge" (S 0x138 + S 0x139)
		addPacket(CM_RANKING_BADGE_LIST.class, 0x01BB, State.IN_GAME); // 0x00F9 C_REQUEST_RANKING_BADGE_LIST (Game.dll 0x1801B7E81)

		// Unified Aion Look DB Shop, Daeva Pass & Template L10n Sync (version.dll)
		addPacket(CM_BATTLE_PASS_REWARD.class, 0x018F, State.IN_GAME);    // Classic 5.0 Daeva Pass reward claim (Game.dll 0x895290)
		addPacket(CM_AIONLOOK_SHOP_REQUEST.class, 0x0493, State.IN_GAME); // dec 0x3E1
		addPacket(CM_AIONLOOK_SHOP_BUY.class, 0x0490, State.IN_GAME);     // dec 0x3E2
		addPacket(CM_BR_CLIENT_INFO.class, 0x0491, State.AUTHED, State.IN_GAME); // dec 0x3E3
		addPacket(CM_BR_ITEM_QUERY.class, 0x049E, State.IN_GAME);         // dec 0x3E4
	}

	public AionPacketHandler getPacketHandler() {
		return handler;
	}

	public void addPacket(AionClientPacket prototype) {
		handler.addPacketPrototype(prototype);
	}

	public <T extends AionClientPacket> void addPacket(Class<T> packetClass, int opcode, State state, State... restStates) {
		try {
			Set<State> validStates = EnumSet.of(state, restStates);
			Constructor<T> c;
			try {
				c = packetClass.getConstructor(int.class, State.class, State[].class);
				handler.addPacketPrototype(c.newInstance(opcode, state, restStates));
			} catch (NoSuchMethodException e) {
				c = packetClass.getConstructor(int.class, Set.class);
				handler.addPacketPrototype(c.newInstance(opcode, validStates));
			}
		} catch (Exception e) {
			log.error("Failed to register client packet: " + packetClass.getSimpleName() + " (0x" + Integer.toHexString(opcode) + ")", e);
		}
	}

	@SuppressWarnings("synthetic-access")
	private static class SingletonHolder {
		protected static final AionPacketHandlerFactory instance = new AionPacketHandlerFactory();
	}
}
