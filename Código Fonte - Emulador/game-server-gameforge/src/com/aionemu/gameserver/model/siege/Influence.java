package com.aionemu.gameserver.model.siege;

import java.util.Collections;
import java.util.EnumMap;
import java.util.LinkedHashMap;
import java.util.Map;
import java.util.Set;
import java.util.stream.Collectors;

import com.aionemu.gameserver.model.Race;
import com.aionemu.gameserver.services.SiegeService;

/**
 * @author Lost Academy Team & Durak
 */
public class Influence {

	private static final Influence instance = new Influence();
	private Map<Integer, Map<SiegeRace, Integer>> influencesByWorld;
	private Map<SiegeRace, Integer> globalInfluences;
	private float elyosInfluenceRate;
	private float asmoInfluenceRate;
	private float balaurInfluenceRate;

	private Influence() {
		recalculateInfluence();
	}

	public static Influence getInstance() {
		return instance;
	}

	public void recalculateInfluence() {
		influencesByWorld = calculateFortressWorldInfluences();
		globalInfluences = calculateGlobalInfluences(influencesByWorld);
		int total = getInfluence(SiegeRace.ELYOS) + getInfluence(SiegeRace.ASMODIANS) + getInfluence(SiegeRace.BALAUR);
		if (total > 0) {
			elyosInfluenceRate = getInfluence(SiegeRace.ELYOS) / (float) total;
			asmoInfluenceRate = getInfluence(SiegeRace.ASMODIANS) / (float) total;
			balaurInfluenceRate = getInfluence(SiegeRace.BALAUR) / (float) total;
		} else {
			elyosInfluenceRate = 0f;
			asmoInfluenceRate = 0f;
			balaurInfluenceRate = 1f;
		}
	}

	private Map<Integer, Map<SiegeRace, Integer>> calculateFortressWorldInfluences() {
		Map<Integer, Map<SiegeRace, Integer>> fortressWorldInfluences = new LinkedHashMap<>();
		for (SiegeLocation sLoc : SiegeService.getInstance().getSiegeLocations().values()) {
			int influence = sLoc.getInfluenceValue();
			if (influence > 0) {
				fortressWorldInfluences.compute(sLoc.getWorldId(), (worldId, influences) -> {
					if (influences == null)
						influences = new EnumMap<>(SiegeRace.class);
					influences.compute(sLoc.getRace(), (k, value) -> value == null ? influence : value + influence);
					return influences;
				});
			}
		}
		return fortressWorldInfluences;
	}

	private Map<SiegeRace, Integer> calculateGlobalInfluences(Map<Integer, Map<SiegeRace, Integer>> influencesByWorld) {
		if (influencesByWorld.isEmpty())
			return Collections.emptyMap();
		return influencesByWorld.values().stream().flatMap(e -> e.entrySet().stream())
			.collect(Collectors.groupingBy(Map.Entry::getKey, () -> new EnumMap<>(SiegeRace.class), Collectors.summingInt(Map.Entry::getValue)));
	}

	public float getElyosInfluenceRate() {
		return elyosInfluenceRate;
	}

	public float getAsmodianInfluenceRate() {
		return asmoInfluenceRate;
	}

	public float getBalaurInfluenceRate() {
		return balaurInfluenceRate;
	}

	public int getInfluence(SiegeRace race) {
		return globalInfluences.getOrDefault(race, 0);
	}

	public int getInfluence(int worldId, SiegeRace race) {
		return influencesByWorld.getOrDefault(worldId, Collections.emptyMap()).getOrDefault(race, 0);
	}

	/**
	 * Classic 5.0 S_ABYSS_NEXT_PVP_CHANGE_TIME expects normalized per-world influence ratios in [0.0, 1.0].
	 */
	public float getWorldInfluenceRate(int worldId, SiegeRace race) {
		Map<SiegeRace, Integer> map = influencesByWorld.get(worldId);
		if (map == null || map.isEmpty())
			return race == SiegeRace.BALAUR ? 1f : 0f;
		int total = map.getOrDefault(SiegeRace.ELYOS, 0) + map.getOrDefault(SiegeRace.ASMODIANS, 0) + map.getOrDefault(SiegeRace.BALAUR, 0);
		if (total <= 0)
			return race == SiegeRace.BALAUR ? 1f : 0f;
		return map.getOrDefault(race, 0) / (float) total;
	}

	public Set<Integer> getInfluenceRelevantWorldIds() {
		return influencesByWorld.keySet();
	}

	/**
	 * @return int containing dmg modifier for disadvantaged race
	 */
	public int getPvpRaceBonusRatio(Race attRace) {
		return switch (attRace) {
			case ASMODIANS -> calculatePvpRaceBonusRatio(getAsmodianInfluenceRate(), getElyosInfluenceRate());
			case ELYOS -> calculatePvpRaceBonusRatio(getElyosInfluenceRate(), getAsmodianInfluenceRate());
			default -> 0;
		};
	}

	private int calculatePvpRaceBonusRatio(float ownInfluence, float enemyInfluence) {
		if (enemyInfluence >= 0.81f && ownInfluence <= 0.10f)
			return 200;
		else if (enemyInfluence >= 0.81f || (enemyInfluence >= 0.71f && ownInfluence <= 0.10f))
			return 150;
		else if (enemyInfluence >= 0.71f)
			return 100;
		return 0;
	}
}
