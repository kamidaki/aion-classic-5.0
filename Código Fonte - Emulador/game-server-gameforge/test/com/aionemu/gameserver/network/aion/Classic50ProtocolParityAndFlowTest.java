package com.aionemu.gameserver.network.aion;

import static org.junit.jupiter.api.Assertions.*;

import java.lang.reflect.Field;
import java.lang.reflect.Method;
import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import java.util.Arrays;
import java.util.EnumSet;
import java.util.HexFormat;
import java.util.List;
import java.util.Map;

import org.junit.jupiter.api.Test;

import com.aionemu.gameserver.model.Gender;
import com.aionemu.gameserver.model.PlayerClass;
import com.aionemu.gameserver.model.Race;
import com.aionemu.gameserver.model.account.Account;
import com.aionemu.gameserver.model.account.PlayerAccountData;
import com.aionemu.gameserver.model.animations.ActionAnimation;
import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.model.gameobjects.player.PlayerCommonData;
import com.aionemu.gameserver.model.team.legion.Legion;
import com.aionemu.gameserver.model.team.legion.LegionMember;
import com.aionemu.gameserver.model.team.legion.LegionRank;
import com.aionemu.gameserver.network.aion.AionConnection.State;
import com.aionemu.gameserver.network.aion.clientpackets.*;
import com.aionemu.gameserver.network.aion.serverpackets.*;
import com.aionemu.gameserver.network.aion.serverpackets.SM_DEFAULT_EMOTION_LIST.PvpEnvEntry;
import com.aionemu.gameserver.network.aion.serverpackets.SM_LEGION_HOUSING_NOTICE.BadgeEntry;
import com.aionemu.gameserver.network.aion.serverpackets.SM_MAP_ZONE_BOUNDS.TopUserGroup;
import com.aionemu.gameserver.network.aion.serverpackets.SM_RES_EXP_REWARD_RESULT.ExpRewardResult;
import com.aionemu.gameserver.network.aion.serverpackets.SM_TUTORIAL_LOAD_COMPLETED.RetryEntry;
import com.aionemu.gameserver.network.aion.serverpackets.SM_TUTORIAL_LOAD_COMPLETED.RetrySlot;
import com.aionemu.gameserver.network.aion.serverpackets.S_DAEVA_PASS_DATA.CombatPowerBuffEntry;
import com.aionemu.gameserver.network.factories.AionPacketHandlerFactory;
import com.aionemu.gameserver.services.LegionBuffService;
import com.aionemu.gameserver.services.LegionBuffService.BuffNode;
import com.aionemu.gameserver.services.LegionBuffService.BuyRequest;
import com.aionemu.gameserver.services.LegionBuffService.UserLegionBuff;
import com.aionemu.gameserver.services.PetitionService;
import com.aionemu.gameserver.services.SkillSkinService;
import com.aionemu.gameserver.services.SkillSkinService.SkillSkinEntry;
import com.aionemu.gameserver.services.ranking.RankingService;

/**
 * End-to-end Classic 5.0 CM/SM protocol parity, wire layout, opcode registration, and service flow tests.
 *
 * @author Lost Academy Group
 */
class Classic50ProtocolParityAndFlowTest {

	private static final HexFormat HEX = HexFormat.of();

	@Test
	void packetHandlerFactoryRegistersAllBatchesInExpectedStates() {
		AionPacketHandler handler = AionPacketHandlerFactory.getInstance().getPacketHandler();
		Map<State, Map<Integer, AionClientPacket>> map = handler.getPacketsPrototypes();
		Map<Integer, AionClientPacket> authed = map.get(State.AUTHED);
		Map<Integer, AionClientPacket> inGame = map.get(State.IN_GAME);
		assertNotNull(authed);
		assertNotNull(inGame);

		// Batch 1: Core combat, maintain skills, keepalive, revive, movement
		assertEquals(CM_PING.class, authed.get(0x00FE).getClass());
		assertEquals(CM_PING.class, inGame.get(0x00FE).getClass());
		assertEquals(CM_TURN_OFF_MAINTAIN_SKILL.class, inGame.get(0x00C6).getClass());
		assertEquals(CM_POSITION_SELF.class, inGame.get(0x00E3).getClass());
		assertEquals(CM_CLIENTSIDE_NPC_BLINK.class, inGame.get(0x015F).getClass());
		assertEquals(CM_REJECT_REVIVE.class, inGame.get(0x0160).getClass());
		assertEquals(CM_SPIN.class, inGame.get(0x0161).getClass());

		// Batch 2: World, Trade, Craft, Mail, Pet, Captcha, Abyss, Brand
		assertEquals(CM_PET.class, inGame.get(0x0094).getClass());
		assertEquals(CM_OPEN_STATICDOOR.class, inGame.get(0x0095).getClass());
		assertEquals(CM_PET_EMOTE.class, inGame.get(0x0097).getClass());
		assertEquals(CM_CAPTCHA.class, inGame.get(0x009C).getClass());
		assertEquals(CM_CHECK_LEVEL_DATA_VERSION.class, authed.get(0x00E4).getClass());
		assertEquals(CM_CHECK_LEVEL_DATA_VERSION.class, inGame.get(0x00E4).getClass());
		assertEquals(CM_INSTANCE_LEAVE.class, inGame.get(0x00FC).getClass());
		assertEquals(CM_CRAFT.class, inGame.get(0x011F).getClass());
		assertEquals(CM_WINDSTREAM.class, inGame.get(0x0124).getClass());
		assertEquals(CM_EXCHANGE_OK.class, inGame.get(0x0126).getClass());
		assertEquals(CM_EXCHANGE_CANCEL.class, inGame.get(0x0127).getClass());
		assertEquals(CM_EXCHANGE_REQUEST.class, inGame.get(0x012D).getClass());
		assertEquals(CM_ABYSS_RANKING_LEGIONS.class, inGame.get(0x0134).getClass());
		assertEquals(CM_PRIVATE_STORE.class, inGame.get(0x0135).getClass());
		assertEquals(CM_FUSION_WEAPONS.class, inGame.get(0x015D).getClass());
		assertEquals(CM_SEND_MAIL.class, inGame.get(0x0166).getClass());
		assertEquals(CM_SHOW_BRAND.class, inGame.get(0x0177).getClass());
		assertEquals(CM_CHANGE_CHANNEL.class, inGame.get(0x017E).getClass());
		assertEquals(CM_ABYSS_RANKING_PLAYERS.class, authed.get(0x01AF).getClass());
		assertEquals(CM_ABYSS_RANKING_PLAYERS.class, inGame.get(0x01AF).getClass());
		assertEquals(CM_ITEM_REMODEL.class, inGame.get(0x02D8).getClass());
		assertEquals(CM_BUY_TRADE_IN_TRADE.class, inGame.get(0x02DA).getClass());
		assertEquals(CM_LEGION_WH_KINAH.class, inGame.get(0x02DE).getClass());

		// Batch 3: Social, Legion emblem, Petition, GM, PvP, Away
		assertEquals(CM_PETITION.class, inGame.get(0x0098).getClass());
		assertEquals(CM_CHAT_MESSAGE_PUBLIC.class, inGame.get(0x0099).getClass());
		assertEquals(CM_CHAT_PLAYER_INFO.class, inGame.get(0x00C5).getClass());
		assertEquals(CM_FIND_NPC_POS.class, inGame.get(0x00E9).getClass());
		assertEquals(CM_LEGION_MODIFY_EMBLEM.class, inGame.get(0x00F9).getClass());
		assertEquals(CM_LOCATION.class, inGame.get(0x011C).getClass());
		assertEquals(CM_REMOVE_TITLE.class, inGame.get(0x011E).getClass());
		assertEquals(CM_GROUP_DISTRIBUTION.class, inGame.get(0x013E).getClass());
		assertEquals(CM_QUEST_SHARE.class, inGame.get(0x0146).getClass());
		assertEquals(CM_CHANGE_BLOCK_NAME.class, inGame.get(0x014B).getClass());
		assertEquals(CM_LEGION_UPLOAD_INFO.class, inGame.get(0x0152).getClass());
		assertEquals(CM_LEGION_UPLOAD_EMBLEM.class, inGame.get(0x0153).getClass());
		assertEquals(CM_RECALLED_BY_OTHER_ANSWER.class, inGame.get(0x01A6).getClass());
		assertEquals(CM_SERIAL_KILLER_LIST.class, inGame.get(0x01A7).getClass());
		assertEquals(CM_REPORT_PLAYER.class, inGame.get(0x01B2).getClass());
		assertEquals(CM_CLIENT_PERF_METRICS.class, inGame.get(0x01BF).getClass());
		assertEquals(CM_AWAY_STATE.class, inGame.get(0x03DC).getClass());

		// Batch 4: Classic 5.0 Native Systems
		assertEquals(CM_LEGION_BUY_BUFF.class, inGame.get(0x019C).getClass());
		assertEquals(CM_LEGION_ACTIVE_TREE.class, inGame.get(0x019D).getClass());
		assertEquals(CM_LEGION_OPEN_BUFF.class, inGame.get(0x019F).getClass());
		assertEquals(CM_RANKING_BADGE_LIST.class, inGame.get(0x01BB).getClass());
		assertEquals(CM_LEGION_CLEAN_LOBBY.class, authed.get(0x01E9).getClass());
		assertEquals(CM_LEGION_CLEAN_LOBBY.class, inGame.get(0x01E9).getClass());
		assertEquals(CM_COMBAT_POWER_RANK_COMMENT.class, inGame.get(0x01F4).getClass());
		assertEquals(CM_DISASSEMBLY_RETRY.class, inGame.get(0x0223).getClass());
		assertEquals(CM_CHARACTER_CHANGE_REQUEST.class, inGame.get(0x0228).getClass());
		assertEquals(CM_CHARACTER_CHANGE_APPLY.class, inGame.get(0x0229).getClass());
		assertEquals(CM_REQ_EXP_REWARD.class, inGame.get(0x022A).getClass());
		assertEquals(CM_REQ_LOGIN_EVENT_REWARD.class, inGame.get(0x022D).getClass());
		assertEquals(CM_ITEM_COMPOSE_CANCEL.class, inGame.get(0x022F).getClass());
		assertEquals(CM_REQ_LOGIN_EVENT_INAROW_REWARD.class, inGame.get(0x0232).getClass());
		assertEquals(CM_REQ_LOGIN_EVENT_REPLENISH_REWARD.class, inGame.get(0x0233).getClass());
		assertEquals(CM_ACCOUNT_INSTANTDUNGEON.class, inGame.get(0x02D6).getClass());
		assertEquals(CM_CHANGE_SKILL_SKIN.class, inGame.get(0x03DD).getClass());
		assertEquals(CM_CHARACTER_CHANGE_CANCEL.class, inGame.get(0x03DE).getClass());
	}

	@Test
	void serverPacketOpcodesMatchGameDllTable() {
		assertEquals(47, ServerPacketsOpcodes.getOpcode(SM_ADD_MAINTAIN_SKILL.class));
		assertEquals(48, ServerPacketsOpcodes.getOpcode(SM_DELETE_MAINTAIN_SKILL.class));
		assertEquals(56, ServerPacketsOpcodes.getOpcode(SM_MOVE_OBJECT.class));
		assertEquals(62, ServerPacketsOpcodes.getOpcode(SM_GM_SHOW_LEGION_INFO.class));
		assertEquals(63, ServerPacketsOpcodes.getOpcode(SM_GM_BOOKMARK_ADD.class));
		assertEquals(65, ServerPacketsOpcodes.getOpcode(SM_GM_SHOW_LEGION_MEMBERLIST.class));
		assertEquals(68, ServerPacketsOpcodes.getOpcode(SM_RECALLED_BY_OTHER.class));
		assertEquals(75, ServerPacketsOpcodes.getOpcode(SM_EXCHANGE_REMOVE_ITEM.class));
		assertEquals(83, ServerPacketsOpcodes.getOpcode(SM_CONQUEROR_PROTECTOR.class));
		assertEquals(108, ServerPacketsOpcodes.getOpcode(SM_KICK.class));
		assertEquals(159, ServerPacketsOpcodes.getOpcode(SM_CHANGE_NPC_STATUS.class));
		assertEquals(185, ServerPacketsOpcodes.getOpcode(SM_CLIENTSIDE_NPC_BLINK.class));
		assertEquals(189, ServerPacketsOpcodes.getOpcode(SM_CHANGE_PVP_ENV.class));
		assertEquals(211, ServerPacketsOpcodes.getOpcode(SM_LEGION_EMBLEM_UPLOAD_RESULT.class));
		assertEquals(239, ServerPacketsOpcodes.getOpcode(SM_PETITION_STATUS.class));
		assertEquals(267, ServerPacketsOpcodes.getOpcode(SM_NPSHOP_GOODS_CHANGE.class));
		assertEquals(298, ServerPacketsOpcodes.getOpcode(SM_CHANNEL_CHAT_TELLER.class));
		assertEquals(299, ServerPacketsOpcodes.getOpcode(SM_CHANNEL_CHAT_BLACKLIST_ADD.class));
		assertEquals(301, ServerPacketsOpcodes.getOpcode(SM_CHANNEL_CHAT_BLACKLIST_REMOVE.class));
		assertEquals(306, ServerPacketsOpcodes.getOpcode(SM_RESULT_PASSPORT_FIRST.class));
		assertEquals(308, ServerPacketsOpcodes.getOpcode(SM_ADD_INSTANCE_ENTRANCE_COUNT_ASK.class));
		assertEquals(335, ServerPacketsOpcodes.getOpcode(SM_STORYBOOK_RESET.class));
		assertEquals(341, ServerPacketsOpcodes.getOpcode(SM_LEGION_APPLICANT_UPDATE.class));
		assertEquals(347, ServerPacketsOpcodes.getOpcode(SM_LEGION_CLEAN_LOBBY.class));
		assertEquals(350, ServerPacketsOpcodes.getOpcode(SM_LEGION_TERRITORY_INFO.class));
		assertEquals(351, ServerPacketsOpcodes.getOpcode(SM_LEGION_TREE_OPENED.class));
		assertEquals(352, ServerPacketsOpcodes.getOpcode(SM_LEGION_BUFF_OPENED.class));
		assertEquals(353, ServerPacketsOpcodes.getOpcode(SM_USER_LEGION_BUFF_INFO.class));
		assertEquals(354, ServerPacketsOpcodes.getOpcode(SM_LEGION_TREE_ACTIVE_INFO.class));
		assertEquals(415, ServerPacketsOpcodes.getOpcode(S_DAEVA_PASS_DATA.class));
		assertEquals(417, ServerPacketsOpcodes.getOpcode(SM_COMBAT_POWER_RANK_COMMENT_RESULT.class));
		assertEquals(428, ServerPacketsOpcodes.getOpcode(SM_MAP_ZONE_BOUNDS.class));
		assertEquals(435, ServerPacketsOpcodes.getOpcode(SM_MAILBOX_INITIAL_STATUS.class));
		assertEquals(436, ServerPacketsOpcodes.getOpcode(SM_RES_EXP_REWARD_RESULT.class));
		assertEquals(438, ServerPacketsOpcodes.getOpcode(SM_CHARACTER_CHANGE_RESULT.class));
		assertEquals(442, ServerPacketsOpcodes.getOpcode(SM_REGION_CHAT_CHANNEL_INFO.class));
		assertEquals(443, ServerPacketsOpcodes.getOpcode(SM_REMOVE_SKILL_SKIN.class));
		assertEquals(447, ServerPacketsOpcodes.getOpcode(SM_TARGETLOCK_INFO.class));
		assertEquals(448, ServerPacketsOpcodes.getOpcode(SM_TUTORIAL_LOAD_COMPLETED.class));
		assertEquals(449, ServerPacketsOpcodes.getOpcode(SM_DISASSEMBLY_RETRY_RESULT.class));
	}

	@Test
	void fixedAndNewServerPacketsMatchExactClassic50WireSizes() throws Exception {
		// Batch 1 wire fixes & new SMs
		assertEquals(14, body(new SM_ACTION_ANIMATION(1001, ActionAnimation.values()[0], 1)).length);
		assertEquals(11, body(new SM_PLAYER_ZONES(0)).length);
		assertEquals(2, body(new SM_ADD_MAINTAIN_SKILL(2042)).length);
		assertEquals(3, body(new SM_DELETE_MAINTAIN_SKILL(0, 2042)).length);
		assertEquals(17, body(new SM_MOVE_OBJECT(100, 1.0f, 2.0f, 3.0f, (byte) 60, false)).length);
		assertEquals(13, body(new SM_CHANGE_NPC_STATUS(100, 1, 200, 0)).length);
		assertEquals(17, body(new SM_CLIENTSIDE_NPC_BLINK(100, 1.0f, 2.0f, 3.0f, (byte) 10)).length);
		assertEquals(8, body(new SM_TARGETLOCK_INFO(100, 1)).length);

		// Batch 2 & 3 wire fixes & new SMs
		assertEquals(5, body(new SM_EXCHANGE_REMOVE_ITEM(false, 555)).length);
		assertEquals(2, body(new SM_PACKAGE_INFO_NOTIFY()).length);
		assertEquals(7, body(new SM_PACKAGE_INFO_NOTIFY(Map.of(1, 3600))).length);
		assertEquals(27, body(new SM_HUNT_OBJECTIVE_PROGRESS(SM_HUNT_OBJECTIVE_PROGRESS.NORMAL, 3)).length);
		assertEquals(2, body(new SM_DEFAULT_EMOTION_LIST()).length);
		assertEquals(11, body(new SM_DEFAULT_EMOTION_LIST(List.of(new PvpEnvEntry(1, 10, 20)))).length);
		assertEquals(10, body(new SM_CHANGE_PVP_ENV(true, 1, 10, 20)).length);
		assertEquals(18, body(new SM_CONQUEROR_PROTECTOR(2)).length);
		assertEquals(14, body(SM_CONQUEROR_PROTECTOR.emptyList()).length);
		assertEquals(7, body(new SM_KICK(1, 0, 0)).length);
		assertEquals(1, body(new SM_LEGION_EMBLEM_UPLOAD_RESULT(true)).length);

		// Batch 4 Classic 5.0 SMs & upgraded former placeholders
		assertEquals(4, body(new SM_NPSHOP_GOODS_CHANGE(SM_NPSHOP_GOODS_CHANGE.TYPE_ADDED)).length);
		assertEquals(13, body(new SM_RESULT_PASSPORT_FIRST(1, 1, 1, 0)).length);
		assertEquals(8, body(new SM_ADD_INSTANCE_ENTRANCE_COUNT_ASK(300030000, 1)).length);
		assertEquals(8, body(new SM_STORYBOOK_RESET(100, 1)).length);
		assertEquals(6, body(new SM_LEGION_CLEAN_LOBBY(2, 1, 50)).length);
		assertEquals(6, body(new SM_LEGION_TERRITORY_INFO()).length);
		assertEquals(22, body(new SM_LEGION_TERRITORY_INFO(1, List.of(new BuffNode(1, 10, 1, 0)))).length);
		assertEquals(17, body(new SM_LEGION_TREE_OPENED(1, 0, 1, 0, true)).length);
		assertEquals(17, body(new SM_LEGION_BUFF_OPENED(1, 10, 1, 0, true)).length);
		assertEquals(2, body(new SM_USER_LEGION_BUFF_INFO()).length);
		assertEquals(33, body(new SM_USER_LEGION_BUFF_INFO(List.of(new UserLegionBuff(1, 10, 1, 0, 9999L, 0, 0, true)))).length);
		assertEquals(8, body(new SM_LEGION_TREE_ACTIVE_INFO(50, 1)).length);
		assertEquals(6, body(new SM_LEGION_HOUSING_NOTICE()).length);
		assertEquals(18, body(new SM_LEGION_HOUSING_NOTICE(100201, List.of(new BadgeEntry(100201, 1, 0)))).length);
		assertEquals(3, body(new S_DAEVA_PASS_DATA()).length);
		assertEquals(3 + 16 + 10 + 1, body(new S_DAEVA_PASS_DATA(true, List.of(new CombatPowerBuffEntry(1000, 1, -1, 3900, "Hero", false)))).length);
		assertEquals(8, body(new SM_MAP_ZONE_BOUNDS()).length);
		assertEquals(8 + 6 + 8, body(new SM_MAP_ZONE_BOUNDS(List.of(new TopUserGroup(1002, List.of(101, 102))))).length);
		assertEquals(2, body(new SM_MAILBOX_INITIAL_STATUS()).length);
		assertEquals(6, body(new SM_MAILBOX_INITIAL_STATUS(List.of(42))).length);
		assertEquals(7, body(new SM_RES_EXP_REWARD_RESULT(List.of(new ExpRewardResult(42, true)))).length);
		assertEquals(37, body(new SM_CHARACTER_CHANGE_RESULT(1)).length);
		assertEquals("010000", HEX.formatHex(body(new SM_REGION_CHAT_CHANNEL_INFO())));
		assertEquals(10, body(new SM_REGION_CHAT_CHANNEL_INFO(false, List.of(new SkillSkinEntry(501, 200, 3600, true)))).length);
		assertEquals(2, body(new SM_REMOVE_SKILL_SKIN(501)).length);
		assertEquals(2, body(new SM_TUTORIAL_LOAD_COMPLETED()).length);
		assertEquals(254, body(new SM_TUTORIAL_LOAD_COMPLETED(List.of(new RetryEntry(1L, 0, 0, 0L, List.of(new RetrySlot(167000267, 1L)))))).length);
		assertEquals(252, body(new SM_DISASSEMBLY_RETRY_RESULT(1L, 0, 0, 0L, List.of(new RetrySlot(167000267, 1L)))).length);
		assertEquals("01480069000000", HEX.formatHex(body(new SM_COMBAT_POWER_RANK_COMMENT_RESULT(true, "Hi"))));
	}

	@Test
	void fixedAndNewClientPacketsParseExactClassic50Payloads() throws Exception {
		// CM_CRAFT Classic 5.0 (no stray 4.8 craftType byte): [C unk][D targetTemplate][D recipeId][D targetObjId][H 0]
		CM_CRAFT craft = read(new CM_CRAFT(0x011F, EnumSet.of(State.IN_GAME)), "010000000064000000c80000000000");
		assertEquals(1, field(craft, "unk"));
		assertEquals(100, field(craft, "recipeId"));
		assertEquals(200, field(craft, "targetObjId"));

		// CM_BUY_TRADE_IN_TRADE Classic 5.0 (no stray 4.8 mask byte): [D seller][D itemId][D count][H 1][D objId]
		CM_BUY_TRADE_IN_TRADE tradeIn = read(new CM_BUY_TRADE_IN_TRADE(0x02DA, EnumSet.of(State.IN_GAME)), "0a000000140000000200000001001e000000");
		assertEquals(10, field(tradeIn, "sellerObjId"));
		assertEquals(20, field(tradeIn, "itemId"));
		assertEquals(2, field(tradeIn, "count"));

		// CM_ITEM_REMODEL Classic 5.0 (12 bytes): [D npcId][D keepId][D extractId]
		CM_ITEM_REMODEL remodel = read(new CM_ITEM_REMODEL(0x02D8, EnumSet.of(State.IN_GAME)), "010000000200000003000000");
		assertEquals(2, field(remodel, "keepItemId"));
		assertEquals(3, field(remodel, "extractItemId"));

		// CM_PRIVATE_STORE Classic 5.0 (4-byte price): [H 1][D objId][D itemId][H count][D price]
		CM_PRIVATE_STORE store = read(new CM_PRIVATE_STORE(0x0135, EnumSet.of(State.IN_GAME)), "010005000000060000000300e8030000");
		Object[] items = (Object[]) field(store, "tradePSItems");
		assertEquals(1, items.length);

		// Batch 1 & 4 CMs
		CM_TURN_OFF_MAINTAIN_SKILL maintain = read(new CM_TURN_OFF_MAINTAIN_SKILL(0x00C6, EnumSet.of(State.IN_GAME)), "02");
		assertEquals(2, field(maintain, "index"));

		CM_SPIN spin = read(new CM_SPIN(0x0161, EnumSet.of(State.IN_GAME)), "3c");
		assertEquals((byte) 0x3c, field(spin, "heading"));

		CM_ITEM_COMPOSE_CANCEL cancelCompose = read(new CM_ITEM_COMPOSE_CANCEL(0x022F, EnumSet.of(State.IN_GAME)), "10000000");
		assertEquals(16, field(cancelCompose, "recipeId"));

		// C_GUILD_OPEN_BUFF (wire 0x019F, decoded 0x010D @ Game.dll 0x18089b3b0): 16 bytes [D tree][D step][D choice][D enchant]
		CM_LEGION_OPEN_BUFF openBuff = read(new CM_LEGION_OPEN_BUFF(0x019F, EnumSet.of(State.IN_GAME)),
			"010000000a0000000200000003000000");
		assertEquals(1, field(openBuff, "treeId"));
		assertEquals(10, field(openBuff, "stepId"));
		assertEquals(2, field(openBuff, "choiceId"));
		assertEquals(3, field(openBuff, "enchantLevel"));

		CM_LEGION_BUY_BUFF buyBuff = read(new CM_LEGION_BUY_BUFF(0x019C, EnumSet.of(State.IN_GAME)), "0100010000000a0000000200000000000000");
		assertEquals(1, ((List<?>) field(buyBuff, "requests")).size());

		CM_CHANGE_SKILL_SKIN skin = read(new CM_CHANGE_SKILL_SKIN(0x03DD, EnumSet.of(State.IN_GAME)), "c800f501");
		assertEquals(200, field(skin, "skillId"));
		assertEquals(501, field(skin, "skinId"));

		CM_DISASSEMBLY_RETRY retry = read(new CM_DISASSEMBLY_RETRY(0x0223, EnumSet.of(State.IN_GAME)), "09000000000000000200000001");
		assertEquals(9L, field(retry, "itemUniqueId"));
		assertEquals(2, field(retry, "retryIndex"));

		CM_REQ_EXP_REWARD expReward = read(new CM_REQ_EXP_REWARD(0x022A, EnumSet.of(State.IN_GAME)), "07000000");
		assertEquals(7, field(expReward, "rewardId"));

		CM_AWAY_STATE away = read(new CM_AWAY_STATE(0x03DC, EnumSet.of(State.IN_GAME)), "0105000000");
		assertTrue(away.isAway());
	}

	@Test
	void malformedPacketsAreSafelyBoundedWithoutOomOrUnderflow() throws Exception {
		// CM_LEGION_UPLOAD_EMBLEM: 2GB spoofed size and negative size must NOT allocate or throw
		CM_LEGION_UPLOAD_EMBLEM hugeEmblem = new CM_LEGION_UPLOAD_EMBLEM(0x0153, EnumSet.of(State.IN_GAME));
		hugeEmblem.setBuffer(ByteBuffer.wrap(HexFormat.of().parseHex("ffffff7f01020304")).order(ByteOrder.LITTLE_ENDIAN));
		assertTrue(hugeEmblem.read());
		assertEquals(0, field(hugeEmblem, "size"));
		assertNull(field(hugeEmblem, "data"));

		CM_LEGION_UPLOAD_EMBLEM negEmblem = new CM_LEGION_UPLOAD_EMBLEM(0x0153, EnumSet.of(State.IN_GAME));
		negEmblem.setBuffer(ByteBuffer.wrap(HexFormat.of().parseHex("ffffffff")).order(ByteOrder.LITTLE_ENDIAN));
		assertTrue(negEmblem.read());
		assertEquals(0, field(negEmblem, "size"));
		assertNull(field(negEmblem, "data"));

		// CM_PRIVATE_STORE: spoofed itemCount=65535 with only 14 bytes remaining caps safely to 1
		CM_PRIVATE_STORE spoofStore = new CM_PRIVATE_STORE(0x0135, EnumSet.of(State.IN_GAME));
		spoofStore.setBuffer(ByteBuffer.wrap(HexFormat.of().parseHex("ffff05000000060000000300e8030000")).order(ByteOrder.LITTLE_ENDIAN));
		assertTrue(spoofStore.read());
		assertEquals(1, ((Object[]) field(spoofStore, "tradePSItems")).length);

		// CM_PETITION: empty 0-byte payload must NOT silently trigger cancel (action=0)
		CM_PETITION emptyPetition = new CM_PETITION(0x0098, EnumSet.of(State.IN_GAME));
		emptyPetition.setBuffer(ByteBuffer.allocate(0).order(ByteOrder.LITTLE_ENDIAN));
		assertTrue(emptyPetition.read());
		assertEquals(false, field(emptyPetition, "hasPayload"));

		// CM_SPIN: heading wraps cleanly modulo 120
		CM_SPIN wrappedSpin = read(new CM_SPIN(0x0161, EnumSet.of(State.IN_GAME)), "96"); // 150 % 120 = 30
		assertEquals((byte) 30, field(wrappedSpin, "heading"));
	}

	@Test
	void servicesEnforceAuthorizationLifecycleAndExploitRejection() {
		Player leader = stubPlayer(999101, "QaLeader");
		Player member = stubPlayer(999102, "QaMember");
		Legion legion = new Legion(999201, "QaLegion");
		LegionMember leaderLm = new LegionMember(leader.getObjectId(), legion);
		leaderLm.setRank(LegionRank.BRIGADE_GENERAL);
		leader.setLegionMember(leaderLm);
		LegionMember memberLm = new LegionMember(member.getObjectId(), legion);
		memberLm.setRank(LegionRank.VOLUNTEER);
		member.setLegionMember(memberLm);

		LegionBuffService buffs = LegionBuffService.getInstance();
		try {
			// Non-officer cannot open legion buff
			assertFalse(buffs.openBuff(member, 1, 3900));
			// Cannot buy arbitrary unopened skill IDs (prevents GM/boss skill exploit)
			assertTrue(buffs.buyBuffs(member, List.of(new BuyRequest(1, 3900, 1, 0), new BuyRequest(1, 99999, 99, 0))).isEmpty());
			assertTrue(buffs.getUserBuffs(member.getObjectId()).isEmpty());

			// Brigade General opens node (tree=1, step=1, choice=1, enchant=5)
			assertTrue(buffs.openBuff(leader, 1, 1, 1, 5));
			assertEquals(1, buffs.getActiveTreeId(legion.getLegionId()));
			assertEquals(1, buffs.getOpenedNodes(legion.getLegionId()).size());

			// Member buys opened buff + attempts to sneak unopened step 99999 and spoofed enchant 50 in same packet
			List<UserLegionBuff> bought = buffs.buyBuffs(member, List.of(
				new BuyRequest(1, 1, 1, 50),
				new BuyRequest(1, 99999, 1, 1)
			));
			assertEquals(1, bought.size());
			assertEquals(1, bought.get(0).buffId());
			assertEquals(1, bought.get(0).level()); // choiceId
			assertEquals(5, bought.get(0).param4()); // enchantLevel clamped to opened MAX_ENCHANT_LEVEL=5

			// Logout & disband cleanup prevent memory leaks
			buffs.onPlayerLogout(member.getObjectId());
			assertTrue(buffs.getUserBuffs(member.getObjectId()).isEmpty());
			buffs.onLegionDisband(legion.getLegionId());
			assertEquals(0, buffs.getActiveTreeId(legion.getLegionId()));
			assertTrue(buffs.getOpenedNodes(legion.getLegionId()).isEmpty());
		} finally {
			buffs.onPlayerLogout(member.getObjectId());
			buffs.onLegionDisband(legion.getLegionId());
		}

		// PetitionService submit / truncate / cancel lifecycle
		PetitionService petitions = PetitionService.getInstance();
		String longTitle = "T".repeat(120);
		String longContent = "C".repeat(800);
		petitions.handlePetition(member, 1, 3, longTitle, longContent);
		PetitionService.PetitionEntry pe = petitions.getPetition(member.getObjectId());
		assertNotNull(pe);
		assertEquals(64, pe.title().length());
		assertEquals(512, pe.content().length());
		petitions.handlePetition(member, 0, 0, "", "");
		assertNull(petitions.getPetition(member.getObjectId()));

		// SkillSkinService grant / equip / remove / logout lifecycle
		SkillSkinService skins = SkillSkinService.getInstance();
		skins.grantSkillSkin(member, 200, 501, 3600);
		assertEquals(1, skins.getSkins(member.getObjectId()).size());
		assertTrue(skins.changeSkillSkin(member, 200, 501));
		assertTrue(skins.getSkins(member.getObjectId()).get(0).equipped());
		assertTrue(skins.removeSkillSkin(member, 501));
		assertTrue(skins.getSkins(member.getObjectId()).isEmpty());
		skins.grantSkillSkin(member, 200, 502, 3600);
		skins.onLogout(member.getObjectId());
		assertTrue(skins.getSkins(member.getObjectId()).isEmpty());

		// RankingService rejects Rank #1 comment from non-Rank-1 non-staff player
		assertFalse(RankingService.getInstance().isRankOne(member.getObjectId()));
		assertFalse(RankingService.getInstance().setRankComment(member, "Unauthorized"));
		assertEquals("", RankingService.getInstance().getRankComment(member.getObjectId()));
	}

	private static Player stubPlayer(int objId, String name) {
		PlayerCommonData pcd = new PlayerCommonData(objId);
		pcd.setName(name);
		pcd.setPlayerClass(PlayerClass.GLADIATOR);
		pcd.setRace(Race.ELYOS);
		pcd.setGender(Gender.MALE);
		PlayerAccountData pad = new PlayerAccountData(pcd, null);
		Account acc = new Account(objId);
		return new Player(pad, acc);
	}

	private static byte[] body(AionServerPacket packet) throws Exception {
		ByteBuffer buffer = ByteBuffer.allocate(8192).order(ByteOrder.LITTLE_ENDIAN);
		packet.setBuf(buffer);
		Method method = null;
		for (Class<?> c = packet.getClass(); method == null; c = c.getSuperclass()) {
			method = Arrays.stream(c.getDeclaredMethods()).filter(m -> m.getName().equals("writeImpl")).findFirst().orElse(null);
		}
		method.setAccessible(true);
		method.invoke(packet, new Object[] { (AionConnection) null });
		return Arrays.copyOf(buffer.array(), buffer.position());
	}

	private static <T extends AionClientPacket> T read(T packet, String hex) {
		packet.setBuffer(ByteBuffer.wrap(HexFormat.of().parseHex(hex)).order(ByteOrder.LITTLE_ENDIAN));
		assertTrue(packet.read());
		assertEquals(0, packet.getRemainingBytes());
		return packet;
	}

	private static Object field(Object packet, String name) throws Exception {
		Field f = packet.getClass().getDeclaredField(name);
		f.setAccessible(true);
		return f.get(packet);
	}
}
