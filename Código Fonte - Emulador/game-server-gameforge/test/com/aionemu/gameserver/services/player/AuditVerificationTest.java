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
import com.aionemu.gameserver.model.account.Account;
import com.aionemu.gameserver.network.aion.AionConnection.State;
import com.aionemu.gameserver.network.aion.clientpackets.CM_AIONLOOK_SHOP_BUY;
import com.aionemu.gameserver.network.aion.serverpackets.S_BATTLEPASS_LIST;
import com.aionemu.gameserver.services.shop.AionLookShopService.PurchaseOrder;

/**
 * End-to-end verification tests for core audit requirements:
 * <ul>
 *   <li>Separate 5-hour Modify Appearance &amp; Change Gender cooldowns</li>
 *   <li>Hardcoded Membership 5 with VIP/Premium removed</li>
 *   <li>Daeva Pass strictly STANDARD-only protocol ({@code passType = 1})</li>
 *   <li>CM_AIONLOOK_SHOP_BUY prototype isolation (no cart accumulation across purchases)</li>
 * </ul>
 *
 * @author Lost Academy Group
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
	void daevaPassProtocolEnforcesStandardOnlyTrack() {
		assertEquals(1, S_BATTLEPASS_LIST.STANDARD_PASS_TYPE,
			"S_BATTLEPASS_LIST must advertise passType=1 (Standard track only, verified in Game.dll 0x48D27D)");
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
}
