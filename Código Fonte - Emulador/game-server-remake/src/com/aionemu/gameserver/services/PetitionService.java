package com.aionemu.gameserver.services;

import java.util.Map;
import java.util.concurrent.ConcurrentHashMap;
import java.util.concurrent.atomic.AtomicInteger;

import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.network.aion.serverpackets.SM_PETITION_STATUS;
import com.aionemu.gameserver.utils.PacketSendUtility;

/**
 * In-memory GM petition queue service supporting Classic 5.0 C_PETITION (0x0098) and S_PETITION_STATUS (0x00EF).
 *
 * @author Lost Academy Group
 */
public class PetitionService {

	private static final Logger log = LoggerFactory.getLogger(PetitionService.class);
	private static final int MAX_TITLE_LENGTH = 64;
	private static final int MAX_CONTENT_LENGTH = 512;
	private static final int MAX_ACTIVE_PETITIONS = 2000;

	public record PetitionEntry(int id, int playerObjId, int subType, String title, String content, long createdAt) {
	}

	private final AtomicInteger idGenerator = new AtomicInteger(1);
	private final Map<Integer, PetitionEntry> petitionsByPlayer = new ConcurrentHashMap<>();

	public static PetitionService getInstance() {
		return SingletonHolder.instance;
	}

	public void handlePetition(Player player, int action, int subType, String title, String content) {
		if (player == null) {
			return;
		}
		if (action == 0) {
			// Cancel/delete active petition
			petitionsByPlayer.remove(player.getObjectId());
			sendStatus(player);
			return;
		}
		if (action == 2) {
			// Query current petition status
			sendStatus(player);
			return;
		}
		if (action != 1) {
			return;
		}
		// Action 1: register/update petition
		PetitionEntry existing = petitionsByPlayer.get(player.getObjectId());
		if (existing == null && petitionsByPlayer.size() >= MAX_ACTIVE_PETITIONS) {
			sendStatus(player);
			return;
		}
		String safeTitle = title != null && !title.isBlank() ? title.trim() : "Petition";
		if (safeTitle.length() > MAX_TITLE_LENGTH) {
			safeTitle = safeTitle.substring(0, MAX_TITLE_LENGTH);
		}
		String safeContent = content != null ? content.trim() : "";
		if (safeContent.length() > MAX_CONTENT_LENGTH) {
			safeContent = safeContent.substring(0, MAX_CONTENT_LENGTH);
		}
		int petitionId = existing != null ? existing.id() : idGenerator.getAndIncrement();
		PetitionEntry entry = new PetitionEntry(petitionId, player.getObjectId(), subType, safeTitle, safeContent, System.currentTimeMillis());
		petitionsByPlayer.put(player.getObjectId(), entry);
		log.info("[PETITION] Player {} submitted petition #{} (type={}, title={})", player.getName(), petitionId, subType, safeTitle);
		sendStatus(player);
	}

	public void sendStatus(Player player) {
		if (player == null) {
			return;
		}
		PetitionEntry entry = petitionsByPlayer.get(player.getObjectId());
		if (entry == null) {
			PacketSendUtility.sendPacket(player, new SM_PETITION_STATUS());
			return;
		}
		int queuePos = 1;
		for (PetitionEntry other : petitionsByPlayer.values()) {
			if (other.createdAt() < entry.createdAt()) {
				queuePos++;
			}
		}
		PacketSendUtility.sendPacket(player,
			new SM_PETITION_STATUS(1, entry.id(), queuePos, entry.title(), entry.content(), 0, 0, Math.max(1, queuePos * 5), entry.content()));
	}

	public PetitionEntry getPetition(int playerObjId) {
		return petitionsByPlayer.get(playerObjId);
	}

	private static class SingletonHolder {
		private static final PetitionService instance = new PetitionService();
	}
}
