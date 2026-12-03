package com.aionemu.gameserver.network.aion.serverpackets;

import java.util.*;
import java.util.stream.Collectors;

import com.aionemu.gameserver.dataholders.DataManager;
import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.model.skill.PlayerSkillEntry;
import com.aionemu.gameserver.network.aion.AionConnection;
import com.aionemu.gameserver.network.aion.AionServerPacket;
import com.aionemu.gameserver.skillengine.model.SkillTemplate;
import com.aionemu.gameserver.utils.PacketSendUtility;

/**
 * @author Lost Academy Team & Durak
 */
public class SM_SKILL_COOLDOWN extends AionServerPacket {

	private final List<Cooldown> cooldowns = new ArrayList<>();
	private final boolean notify;

	public SM_SKILL_COOLDOWN(int skillId, long expirationTimeMillis) {
		cooldowns.add(new Cooldown(skillId, expirationTimeMillis));
		notify = true;
	}

	public SM_SKILL_COOLDOWN(Player player, Map<Integer, Long> cooldownExpirationMillisByCooldownId, boolean notify) {
		long now = System.currentTimeMillis();
		Set<Integer> matchedCooldownIds = new HashSet<>();
		for (PlayerSkillEntry skill : player.getSkillList().getAllSkills()) {
			SkillTemplate tpl = DataManager.SKILL_DATA.getSkillTemplate(skill.getSkillId());
			if (tpl == null) {
				continue;
			}
			int cooldownId = tpl.getCooldownId();
			Long cooldownExpirationMillis = cooldownExpirationMillisByCooldownId.get(cooldownId);
			if (cooldownExpirationMillis != null && (notify || cooldownExpirationMillis > now)) {
				cooldowns.add(new Cooldown(skill.getSkillId(), cooldownExpirationMillis));
				matchedCooldownIds.add(cooldownId);
			}
		}
		// Include active cooldowns on private non-learned skills (e.g. transform SkillPanel / context skills)
		for (Map.Entry<Integer, Long> entry : cooldownExpirationMillisByCooldownId.entrySet()) {
			int cooldownId = entry.getKey();
			Long expirationMillis = entry.getValue();
			if (matchedCooldownIds.contains(cooldownId) || expirationMillis == null || (!notify && expirationMillis <= now)) {
				continue;
			}
			if (cooldownId >= SkillTemplate.PRIVATE_COOLDOWN_ID_OFFSET) {
				int skillId = cooldownId - SkillTemplate.PRIVATE_COOLDOWN_ID_OFFSET;
				if (DataManager.SKILL_DATA.getSkillTemplate(skillId) != null) {
					cooldowns.add(new Cooldown(skillId, expirationMillis));
				}
			}
		}
		// The game plays the same icon cooldown animation for all skills that share a cooldownId and the last entry per cooldownId wins, so we sort by
		// animation duration to avoid animations that are shorter than the remaining cooldown time.
		cooldowns.sort(Comparator.comparingInt(Cooldown::getDurationMillis));
		this.notify = notify;
	}

	/**
	 * Creates a skill cooldown reset packet
	 */
	public SM_SKILL_COOLDOWN(Player player, Collection<Integer> resettableCooldownIds) {
		this(player, resettableCooldownIds.stream().collect(Collectors.toMap(c -> c, _ -> 0L)), true);
	}

	/**
	 * Synchronizes active server-side cooldowns with the Classic 5.0 client.
	 * <p>
	 * In {@code Game.dll} (0x1808A14B2 -> 0x18081BEC0), {@code S_LOAD_SKILL_COOLTIME (0x33)} writes ONLY {@code [skill+0x54]} (endTimeMs)
	 * and NEVER writes {@code [skill+0x50]} (totalDurationMs). When {@code [skill+0x50] == 0} (after login, map transition, or cast cancel),
	 * {@code CastSkill} (0x18081C244) skips the client cooldown check and Quickbar/AutoCast treats the skill as ready.
	 * Sending {@code S_RESET_SKILL_COOLING_TIME (0x48)} ({@link SM_SUMMON_PANEL_REMOVE}, 0x18081BBA0) first populates {@code [skill+0x50]}
	 * for the skill/delay group, and {@code S_LOAD_SKILL_COOLTIME (0x33)} immediately sets the exact remaining endTimeMs.
	 */
	public static void sendActiveCooldowns(Player player) {
		if (player == null) {
			return;
		}
		Map<Integer, Long> skillCoolDowns = player.getSkillCoolDowns();
		if (skillCoolDowns == null || skillCoolDowns.isEmpty()) {
			return;
		}
		sendActiveCooldowns(player, skillCoolDowns, false);
	}

	public static void sendActiveCooldowns(Player player, Map<Integer, Long> cooldownsByCooldownId, boolean notify) {
		if (player == null || cooldownsByCooldownId == null || cooldownsByCooldownId.isEmpty()) {
			return;
		}
		long now = System.currentTimeMillis();
		List<Integer> primeSkillIds = collectPrimeSkillIds(player, cooldownsByCooldownId, now);
		for (int skillId : primeSkillIds) {
			PacketSendUtility.sendPacket(player, new SM_SUMMON_PANEL_REMOVE(skillId));
		}
		PacketSendUtility.sendPacket(player, new SM_SKILL_COOLDOWN(player, cooldownsByCooldownId, notify));
	}

	public static List<Integer> collectPrimeSkillIds(Player player, Map<Integer, Long> cooldownsByCooldownId, long nowMillis) {
		Map<Integer, Integer> bestSharedSkillByCooldownId = new LinkedHashMap<>();
		Map<Integer, Integer> bestSharedDurationByCooldownId = new HashMap<>();
		Set<Integer> individualSkillIds = new LinkedHashSet<>();
		Set<Integer> matchedCooldownIds = new HashSet<>();

		for (PlayerSkillEntry skill : player.getSkillList().getAllSkills()) {
			SkillTemplate tpl = DataManager.SKILL_DATA.getSkillTemplate(skill.getSkillId());
			if (tpl == null) {
				continue;
			}
			int cooldownId = tpl.getCooldownId();
			Long expirationMillis = cooldownsByCooldownId.get(cooldownId);
			if (expirationMillis == null || expirationMillis <= nowMillis) {
				continue;
			}
			matchedCooldownIds.add(cooldownId);
			if (tpl.getRawDelayId() > 0) {
				// Game.dll 0x18081BBA0 propagates totalDurationMs to every skill in the same delay_id group; pick longest duration.
				int duration = tpl.getCooldown();
				Integer prevDur = bestSharedDurationByCooldownId.get(cooldownId);
				if (prevDur == null || duration >= prevDur) {
					bestSharedDurationByCooldownId.put(cooldownId, duration);
					bestSharedSkillByCooldownId.put(cooldownId, skill.getSkillId());
				}
			} else {
				individualSkillIds.add(skill.getSkillId());
			}
		}

		for (Map.Entry<Integer, Long> entry : cooldownsByCooldownId.entrySet()) {
			int cooldownId = entry.getKey();
			Long expirationMillis = entry.getValue();
			if (matchedCooldownIds.contains(cooldownId) || expirationMillis == null || expirationMillis <= nowMillis) {
				continue;
			}
			if (cooldownId >= SkillTemplate.PRIVATE_COOLDOWN_ID_OFFSET) {
				int skillId = cooldownId - SkillTemplate.PRIVATE_COOLDOWN_ID_OFFSET;
				if (DataManager.SKILL_DATA.getSkillTemplate(skillId) != null) {
					individualSkillIds.add(skillId);
				}
			}
		}

		List<Integer> result = new ArrayList<>(bestSharedSkillByCooldownId.size() + individualSkillIds.size());
		result.addAll(bestSharedSkillByCooldownId.values());
		result.addAll(individualSkillIds);
		return result;
	}

	@Override
	protected void writeImpl(AionConnection con) {
		writeH(cooldowns.size());
		writeC(notify ? 1 : 0); // 1 will trigger a notification sound and animation on all sent skills
		for (Cooldown cooldown : cooldowns) {
			// 5.0 oficial: 6 b por skill (92 pacotes 0x33 de 33 capturas, sempre 3 + 6n, D sempre 0 nelas); o D da duração da 4.x desalinhava a lista
			writeH(cooldown.skillId);
			writeD(cooldown.getRemainingSeconds());
		}
	}

	static int remainingSecondsCeil(long expirationTimeMillis, long nowMillis) {
		if (expirationTimeMillis <= 0L) {
			return 0;
		}
		long remainingMillis = expirationTimeMillis - nowMillis;
		return remainingMillis <= 0L ? 0 : (int) ((remainingMillis + 999L) / 1000L);
	}

	private record Cooldown(int skillId, long expirationTimeMillis) {

		int getRemainingSeconds() {
			return remainingSecondsCeil(expirationTimeMillis, System.currentTimeMillis());
		}

		int getDurationMillis() {
			SkillTemplate tpl = DataManager.SKILL_DATA.getSkillTemplate(skillId);
			return tpl == null ? 0 : tpl.getCooldown() * 100;
		}
	}
}
