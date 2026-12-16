package com.aionemu.gameserver.services;

import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.network.aion.serverpackets.SM_QUESTIONNAIRE;
import com.aionemu.gameserver.utils.PacketSendUtility;
import com.aionemu.gameserver.utils.idfactory.IDFactory;
import com.aionemu.gameserver.world.World;

/**
 * @author Lost Academy Group
 */
public class HTMLService {

	private static final Logger log = LoggerFactory.getLogger("ITEM_HTML_LOG");

	public static void pushSurvey(String html) {
		int messageId = IDFactory.getInstance().nextId();
		World.getInstance().forEachPlayer(player -> sendData(player, messageId, html));
	}

	public static void showHTML(Player player, String html) {
		sendData(player, IDFactory.getInstance().nextId(), html);
	}

	public static void sendData(Player player, int messageId, String html) {
		int packetCount = (int) (html.length() / (Short.MAX_VALUE - 8f)) + 1;
		if (packetCount > 255) { // max byte number (0xFF)
			log.warn("HTML message could not be sent to client, since its content is too long", new Throwable()); // attach throwable for stacktrace
			return;
		}
		for (int partNo = 0; partNo < packetCount; partNo++) {
			try {
				int from = Math.max(0, partNo * (Short.MAX_VALUE - 8));
				int to = Math.min(html.length(), (partNo + 1) * (Short.MAX_VALUE - 8));
				PacketSendUtility.sendPacket(player, new SM_QUESTIONNAIRE(messageId, (byte) partNo, (byte) packetCount, html.substring(from, to)));
			} catch (Exception e) {
				log.error("htmlservice.sendData", e);
			}
		}
	}
}
