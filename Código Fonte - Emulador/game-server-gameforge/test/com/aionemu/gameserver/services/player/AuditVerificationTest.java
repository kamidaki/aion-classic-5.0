package com.aionemu.gameserver.services.player;

import static org.junit.jupiter.api.Assertions.*;

import java.lang.reflect.Field;
import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import java.util.List;
import java.util.Set;
import java.util.stream.Collectors;

import org.junit.jupiter.api.Test;

import com.aionemu.gameserver.dao.AppearanceCooldownDAO;
import com.aionemu.gameserver.dao.DaevaPassDAO.MissionDef;
import com.aionemu.gameserver.dao.DaevaPassDAO.RewardDef;
import com.aionemu.gameserver.model.account.Account;
import com.aionemu.gameserver.model.templates.battle_pass.BattleQuestType;
import com.aionemu.gameserver.network.aion.AionConnection.State;
import com.aionemu.gameserver.network.aion.clientpackets.CM_AIONLOOK_SHOP_BUY;
import com.aionemu.gameserver.services.player.DaevaPassGenerator.GeneratedSeason;
import com.aionemu.gameserver.services.shop.AionLookShopService.PurchaseOrder;

/**
 * End-to-end verification tests for core audit requirements:
 * <ul>
 *   <li>Separate 5-hour Modify Appearance &amp; Change Gender cooldowns</li>
 *   <li>Hardcoded Membership 5 with VIP/Premium removed</li>
 *   <li>Daeva Pass 30-day automatic Standard Pass generator (Kinah XOR Quna + PvP-only Season missions)</li>
 *   <li>CM_AIONLOOK_SHOP_BUY prototype isolation (no cart accumulation across purchases)</li>
 * </ul>
 */
class AuditVerificationTest {

	@Test
	void appearanceAndGenderCooldownsAreFiveHoursIndependent() {
		long fiveHoursMs = 5L * 3_600_000L;
		long t0 = 1_700_000_000_000L;

		// Appearance used at t0 -> active cooldown at t0 + 1h, expired at t0 + 5h
		assertEquals(4L * 3_600_000L, AppearanceCooldownDAO.computeRemainingMs(t0, t0 + 3_600_000L, fiveHoursMs));
		assertEquals(0L, AppearanceCooldownDAO.computeRemainingMs(t0, t0 + fiveHoursMs, fiveHoursMs));
		// Gender never used (lastEditMs == 0) -> immediately available even while Appearance is on cooldown
		assertEquals(0L, AppearanceCooldownDAO.computeRemainingMs(0L, t0 + 3_600_000L, fiveHoursMs));
	}

	@Test
	void membershipIsHardcodedToFiveAcrossAccounts() {
		assertEquals((byte) 5, Account.DEFAULT_MEMBERSHIP);
		Account acc = new Account(9999);
		assertEquals((byte) 5, acc.getMembership());
	}

	@Test
	void daevaPassGeneratorCreatesSingleStandardPassWithExclusiveKinahOrQunaAndPvpSeasons() {
		long start1 = 1_704_067_200L;
		long end1 = start1 + 30L * 86_400L;
		GeneratedSeason s1 = DaevaPassGenerator.generate(1L, start1, end1, false);
		GeneratedSeason s2 = DaevaPassGenerator.generate(2L, end1, end1 + 30L * 86_400L, false);

		assertEquals(DaevaPassGenerator.STANDARD_SEASON_ID, s1.season().seasonId());
		assertEquals(40, s1.rewards().size());
		assertFalse(s1.missions().isEmpty());

		int kinahOnlyTiers = 0;
		int qunaOnlyTiers = 0;
		for (RewardDef r : s1.rewards()) {
			assertEquals(DaevaPassGenerator.STANDARD_SEASON_ID, r.seasonId());
			boolean hasKinah = isKinah(r.basicItem1()) || isKinah(r.basicItem2()) || isKinah(r.unlockItem1()) || isKinah(r.unlockItem2());
			boolean hasQuna = isQuna(r.basicItem1()) || isQuna(r.basicItem2()) || isQuna(r.unlockItem1()) || isQuna(r.unlockItem2());
			assertTrue(hasKinah ^ hasQuna, "Tier " + r.passLevel() + " must offer Kinah XOR Quna, never both!");
			if (hasKinah) {
				kinahOnlyTiers++;
				long totalKinah = kinahSum(r);
				assertTrue(totalKinah >= 50_000L && totalKinah <= 100_000L,
					"Tier " + r.passLevel() + " Kinah out of [50k, 100k]: " + totalKinah);
			} else {
				qunaOnlyTiers++;
				long totalQuna = qunaSum(r);
				assertTrue(totalQuna >= 2L && totalQuna <= 5L,
					"Tier " + r.passLevel() + " Quna out of [2, 5]: " + totalQuna);
			}
		}
		assertTrue(kinahOnlyTiers > 0 && qunaOnlyTiers > 0, "Pass must contain both Kinah-only and Quna-only categories");

		List<MissionDef> seasonMissions1 = s1.missions().stream()
			.filter(m -> m.category() == BattleQuestType.SEASON)
			.toList();
		assertFalse(seasonMissions1.isEmpty(), "Season missions must be generated");
		for (MissionDef m : seasonMissions1) {
			assertTrue(DaevaPassGenerator.PVP_MISSION_TYPES.contains(m.missionType()),
				"Season mission must be strictly PvP, got: " + m.missionType());
		}
		for (MissionDef m : s1.missions()) {
			assertFalse(DaevaPassGenerator.DEPRECATED_MISSION_TYPES.contains(m.missionType()),
				"Deprecated spend/exploit mission type found: " + m.missionType());
		}

		// Consecutive 30-day seasons produce different randomized seeds / combinations
		assertNotEquals(s1.state().seed(), s2.state().seed());
		Set<String> sig1 = s1.missions().stream().map(m -> m.missionType() + ":" + m.mapId() + ":" + m.targetCount()).collect(Collectors.toSet());
		Set<String> sig2 = s2.missions().stream().map(m -> m.missionType() + ":" + m.mapId() + ":" + m.targetCount()).collect(Collectors.toSet());
		assertNotEquals(sig1, sig2, "Season N and Season N+1 should vary generated missions");
	}

	@Test
	@SuppressWarnings("unchecked")
	void aionLookShopBuyPacketDoesNotAccumulateOrdersAcrossConsecutivePurchases() throws Exception {
		CM_AIONLOOK_SHOP_BUY prototype = new CM_AIONLOOK_SHOP_BUY(0x0195, Set.of(State.IN_GAME));

		CM_AIONLOOK_SHOP_BUY buy1 = (CM_AIONLOOK_SHOP_BUY) prototype.clonePacket();
		buy1.setBuffer(buildBuyPayload(101, 1));
		buy1.read();

		CM_AIONLOOK_SHOP_BUY buy2 = (CM_AIONLOOK_SHOP_BUY) prototype.clonePacket();
		buy2.setBuffer(buildBuyPayload(202, 1));
		buy2.read();

		CM_AIONLOOK_SHOP_BUY buy3 = (CM_AIONLOOK_SHOP_BUY) prototype.clonePacket();
		buy3.setBuffer(buildBuyPayload(303, 1));
		buy3.read();

		Field f = CM_AIONLOOK_SHOP_BUY.class.getDeclaredField("orders");
		f.setAccessible(true);
		List<PurchaseOrder> o1 = (List<PurchaseOrder>) f.get(buy1);
		List<PurchaseOrder> o2 = (List<PurchaseOrder>) f.get(buy2);
		List<PurchaseOrder> o3 = (List<PurchaseOrder>) f.get(buy3);

		assertEquals(1, o1.size());
		assertEquals(101, o1.get(0).goodsId());
		assertEquals(1, o2.size(), "Second purchase must NOT accumulate orders from first purchase!");
		assertEquals(202, o2.get(0).goodsId());
		assertEquals(1, o3.size(), "Third purchase must NOT accumulate orders from prior purchases!");
		assertEquals(303, o3.get(0).goodsId());
	}

	private static ByteBuffer buildBuyPayload(int goodsId, int qty) {
		ByteBuffer bb = ByteBuffer.allocate(8).order(ByteOrder.LITTLE_ENDIAN);
		bb.putShort((short) 1);
		bb.putInt(goodsId);
		bb.putShort((short) qty);
		bb.flip();
		return bb;
	}

	private static boolean isKinah(int itemId) {
		return itemId == DaevaPassGenerator.KINAH_ITEM_ID;
	}

	private static boolean isQuna(int itemId) {
		return itemId == DaevaPassGenerator.QUNA_ITEM_ID || itemId == 182499001;
	}

	private static long kinahSum(RewardDef r) {
		long sum = 0;
		if (isKinah(r.basicItem1())) sum += r.basicCount1();
		if (isKinah(r.basicItem2())) sum += r.basicCount2();
		if (isKinah(r.unlockItem1())) sum += r.unlockCount1();
		if (isKinah(r.unlockItem2())) sum += r.unlockCount2();
		return sum;
	}

	private static long qunaSum(RewardDef r) {
		long sum = 0;
		if (isQuna(r.basicItem1())) sum += r.basicCount1();
		if (isQuna(r.basicItem2())) sum += r.basicCount2();
		if (isQuna(r.unlockItem1())) sum += r.unlockCount1();
		if (isQuna(r.unlockItem2())) sum += r.unlockCount2();
		return sum;
	}
}
