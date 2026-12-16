package com.aionemu.gameserver.services;

import java.util.ArrayList;
import java.util.Collections;
import java.util.List;
import java.util.Map;
import java.util.concurrent.ConcurrentHashMap;

import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.network.aion.serverpackets.SM_REGION_CHAT_CHANNEL_INFO;
import com.aionemu.gameserver.network.aion.serverpackets.SM_REMOVE_SKILL_SKIN;
import com.aionemu.gameserver.utils.PacketSendUtility;

/**
 * Classic 5.0 Skill Skin service (C 0x03DD C_CHANGE_SKILL_SKIN, S 0x01BA S_ADD_SKILL_SKIN, S 0x01BB S_REMOVE_SKILL_SKIN).
 *
 * @author Lost Academy Group
 */
public class SkillSkinService {

	public record SkillSkinEntry(int skinId, int skillId, int remainingSeconds, boolean equipped) {
	}

	private final Map<Integer, Map<Integer, SkillSkinEntry>> playerSkins = new ConcurrentHashMap<>();

	private SkillSkinService() {
	}

	public static SkillSkinService getInstance() {
		return SingletonHolder.INSTANCE;
	}

	public void grantSkillSkin(Player player, int skillId, int skinId, int remainingSeconds) {
		if (player == null || skinId <= 0)
			return;
		Map<Integer, SkillSkinEntry> map = playerSkins.computeIfAbsent(player.getObjectId(), id -> new ConcurrentHashMap<>());
		SkillSkinEntry entry = new SkillSkinEntry(skinId, skillId, Math.max(0, remainingSeconds), false);
		map.put(skinId, entry);
		PacketSendUtility.sendPacket(player, new SM_REGION_CHAT_CHANNEL_INFO(false, List.of(entry)));
	}

	public boolean changeSkillSkin(Player player, int skillId, int skinId) {
		if (player == null)
			return false;
		Map<Integer, SkillSkinEntry> map = playerSkins.get(player.getObjectId());
		if (map == null || map.isEmpty()) {
			PacketSendUtility.sendPacket(player, new SM_REGION_CHAT_CHANNEL_INFO(false, Collections.emptyList()));
			return false;
		}
		List<SkillSkinEntry> updated = new ArrayList<>();
		boolean foundTarget = (skinId == 0);
		for (SkillSkinEntry current : new ArrayList<>(map.values())) {
			if (current.skinId() == skinId) {
				foundTarget = true;
				SkillSkinEntry equipped = new SkillSkinEntry(current.skinId(), skillId != 0 ? skillId : current.skillId(), current.remainingSeconds(), true);
				map.put(current.skinId(), equipped);
				updated.add(equipped);
			} else if (current.equipped() && (skillId == 0 || current.skillId() == skillId)) {
				SkillSkinEntry unequipped = new SkillSkinEntry(current.skinId(), current.skillId(), current.remainingSeconds(), false);
				map.put(current.skinId(), unequipped);
				updated.add(unequipped);
			}
		}
		if (!updated.isEmpty()) {
			PacketSendUtility.sendPacket(player, new SM_REGION_CHAT_CHANNEL_INFO(false, updated));
		}
		return foundTarget;
	}

	public boolean removeSkillSkin(Player player, int skinId) {
		if (player == null || skinId <= 0)
			return false;
		Map<Integer, SkillSkinEntry> map = playerSkins.get(player.getObjectId());
		if (map == null || map.remove(skinId) == null)
			return false;
		PacketSendUtility.sendPacket(player, new SM_REMOVE_SKILL_SKIN(skinId));
		return true;
	}

	public List<SkillSkinEntry> getSkins(int playerObjId) {
		Map<Integer, SkillSkinEntry> map = playerSkins.get(playerObjId);
		return map == null ? Collections.emptyList() : new ArrayList<>(map.values());
	}

	public void sendAllSkins(Player player) {
		if (player == null)
			return;
		PacketSendUtility.sendPacket(player, new SM_REGION_CHAT_CHANNEL_INFO(true, getSkins(player.getObjectId())));
	}

	public void onLogout(int playerObjId) {
		playerSkins.remove(playerObjId);
	}

	private static class SingletonHolder {
		private static final SkillSkinService INSTANCE = new SkillSkinService();
	}
}
