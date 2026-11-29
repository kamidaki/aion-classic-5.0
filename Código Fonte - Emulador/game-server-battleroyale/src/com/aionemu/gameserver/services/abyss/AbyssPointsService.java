package com.aionemu.gameserver.services.abyss;

import java.util.function.IntFunction;

import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

import com.aionemu.gameserver.model.gameobjects.VisibleObject;
import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.network.aion.serverpackets.SM_ABYSS_RANK;
import com.aionemu.gameserver.network.aion.serverpackets.SM_ABYSS_RANK_UPDATE;
import com.aionemu.gameserver.network.aion.serverpackets.SM_SYSTEM_MESSAGE;
import com.aionemu.gameserver.utils.PacketSendUtility;
import com.aionemu.gameserver.utils.stats.AbyssRankEnum;

/**
 * @author Lost Academy Team & Durak
 */
public class AbyssPointsService {

	private static final Logger log = LoggerFactory.getLogger(AbyssPointsService.class);

	public static void addAp(Player player, VisibleObject obj, int value) {
		if (value > 30000) {
			log.warn("WARN BIG COUNT AP: " + value + " for " + player + " from " + obj);
		}
		addAp(player, value);
	}

	public static void addAp(Player player, int amount) {
		addAp(player, amount, SM_SYSTEM_MESSAGE::STR_MSG_COMBAT_MY_ABYSS_POINT_GAIN);
	}

	public static void addAp(Player player, int amount, IntFunction<SM_SYSTEM_MESSAGE> gainMessage) {
		if (player == null)
			return;

		int oldAp = player.getAbyssRank().getAp();
		AbyssRankEnum oldAbyssRank = player.getAbyssRank().getRank();
		player.getAbyssRank().addAp(amount);
		int added = player.getAbyssRank().getAp() - oldAp;

		SM_SYSTEM_MESSAGE msg = amount >= 0 ? gainMessage.apply(added) : SM_SYSTEM_MESSAGE.STR_MSG_USE_ABYSSPOINT(-added);
		PacketSendUtility.sendPacket(player, msg);
		onRankChanged(player, added != 0, oldAbyssRank != player.getAbyssRank().getRank(), null);
	}

	public static void onRankChanged(Player player, boolean abyssPointChanged, boolean abyssRankChanged, Integer newRankingListPosition) {
		if (abyssPointChanged || abyssRankChanged || newRankingListPosition != null)
			PacketSendUtility.sendPacket(player, new SM_ABYSS_RANK(player, newRankingListPosition));
		if (abyssRankChanged) {
			PacketSendUtility.broadcastPacket(player, new SM_ABYSS_RANK_UPDATE(0, player));
			player.getEquipment().checkRankLimitItems();
			AbyssSkillService.updateSkills(player);
		}
	}

}
