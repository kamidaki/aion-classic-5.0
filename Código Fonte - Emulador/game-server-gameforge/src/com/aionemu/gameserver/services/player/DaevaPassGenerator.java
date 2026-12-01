package com.aionemu.gameserver.services.player;

import java.util.ArrayList;
import java.util.Collections;
import java.util.List;
import java.util.Random;
import java.util.Set;

import com.aionemu.gameserver.configs.main.DaevaPassConfig;
import com.aionemu.gameserver.dao.DaevaPassDAO.MissionDef;
import com.aionemu.gameserver.dao.DaevaPassDAO.RewardDef;
import com.aionemu.gameserver.dao.DaevaPassDAO.SeasonDef;
import com.aionemu.gameserver.dao.DaevaPassDAO.SeasonState;
import com.aionemu.gameserver.model.items.ItemId;
import com.aionemu.gameserver.model.templates.battle_pass.BattleQuestType;

/**
 * Automatic 30-day Daeva Pass Category (Reward) & Mission Generator.
 * <ul>
 *   <li>Produces ONLY the single Standard Pass ({@code season_id = 2027}).</li>
 *   <li>Each reward tier offers EXCLUSIVELY Kinah (50k-100k) OR EXCLUSIVELY Quna (2-5), never both.</li>
 *   <li>Generates randomized, verifiable Daily & Weekly gameplay missions every season.</li>
 *   <li>Generates EXCLUSIVELY high-difficulty map-based PvP Season missions with varied conditions and windows.</li>
 * </ul>
 */
public final class DaevaPassGenerator {

	public static final int STANDARD_SEASON_ID = 2027;
	public static final int BASE_REWARD_ID = 1394; // 1394..1433 for levels 1..40
	public static final int KINAH_ITEM_ID = ItemId.KINAH; // 182400001
	public static final int QUNA_ITEM_ID = 182499000;

	public static final int[] DAILY_SLOTS = { 752, 753, 754, 755, 756 };
	public static final int[] WEEKLY_SLOTS = { 757, 758, 759, 760, 761 };
	public static final int[] SEASON_SLOTS = { 764, 765, 766, 767, 768 };

	public static final Set<String> PVP_MISSION_TYPES = Set.of(
		"PVP_KILLS_MAP",
		"PVP_TIMED_HUNT",
		"PVP_FAST_KILL_WINDOW",
		"PVP_KILL_STREAK",
		"PVP_UNIQUE_VICTIMS",
		"PVP_TOTAL_KILLS"
	);

	public static final Set<String> DEPRECATED_MISSION_TYPES = Set.of(
		"SPEND_QUNA",
		"SPEND_KINAH",
		"KILL_PLAYERS_WINDOW",
		"FAST_KILL_PLAYERS",
		"KILL_STREAK"
	);

	public record MapTarget(int mapId, String nameEn, String namePt) {}

	public record ItemTarget(int itemId, String nameEn, String namePt) {}

	public record GeneratedSeason(
		SeasonState state,
		SeasonDef season,
		List<RewardDef> rewards,
		List<MissionDef> missions
	) {}

	private static final MapTarget[] STANDARD_GAMEPLAY_MAPS = {
		new MapTarget(400010000, "Reshanta", "Reshanta"),
		new MapTarget(210050000, "Inggison", "Inggison"),
		new MapTarget(220070000, "Gelkmaros", "Gelkmaros"),
		new MapTarget(600010000, "Silentera Canyon", "Cânion Silentera"),
		new MapTarget(800010000, "Apheta Beluslan", "Apheta Beluslan"),
		new MapTarget(800040000, "Tiamaranta Mesa", "Platô de Tiamaranta"),
		new MapTarget(800060000, "Teva", "Teva")
	};

	private static final MapTarget[] STANDARD_PVP_MAPS = {
		new MapTarget(400010000, "Reshanta", "Reshanta"),
		new MapTarget(600010000, "Silentera Canyon", "Cânion Silentera"),
		new MapTarget(800010000, "Apheta Beluslan", "Apheta Beluslan"),
		new MapTarget(800040000, "Tiamaranta Mesa", "Platô de Tiamaranta"),
		new MapTarget(210050000, "Inggison", "Inggison"),
		new MapTarget(220070000, "Gelkmaros", "Gelkmaros")
	};

	private static final MapTarget BR_ARENA_MAP = new MapTarget(800040000, "Tiamaranta Mesa", "Platô de Tiamaranta");

	private static final ItemTarget[] STANDARD_TARGET_ITEMS = {
		new ItemTarget(162000003, "Lesser Life Potion", "Poção de Vida Menor"),
		new ItemTarget(162000004, "Life Potion", "Poção de Vida"),
		new ItemTarget(162000044, "Greater Healing Potion", "Poção de Cura Maior"),
		new ItemTarget(164000073, "Greater Courage Scroll", "Pergaminho de Coragem Maior"),
		new ItemTarget(164000076, "Greater Running Scroll", "Pergaminho de Corrida Maior"),
		new ItemTarget(162000077, "Fine Life Serum", "Soro de Vida Fino"),
		new ItemTarget(162000080, "Fine Recovery Serum", "Soro de Recuperação Fino")
	};

	private DaevaPassGenerator() {
	}

	public static boolean isPvpMissionType(String missionType) {
		return missionType != null && PVP_MISSION_TYPES.contains(missionType.trim().toUpperCase());
	}

	public static boolean isDeprecatedMissionType(String missionType) {
		return missionType != null && DEPRECATED_MISSION_TYPES.contains(missionType.trim().toUpperCase());
	}

	public static GeneratedSeason generate(long cycleIndex, long startSec, long endSec, boolean battleRoyaleMode) {
		return generate(
			cycleIndex,
			startSec,
			endSec,
			battleRoyaleMode,
			DaevaPassConfig.SEASON_DURATION_DAYS,
			DaevaPassConfig.MAX_LEVEL,
			DaevaPassConfig.REWARD_KINAH_MIN,
			DaevaPassConfig.REWARD_KINAH_MAX,
			DaevaPassConfig.REWARD_QUNA_MIN,
			DaevaPassConfig.REWARD_QUNA_MAX,
			DaevaPassConfig.REWARD_QUNA_LEVEL_PERCENT,
			DaevaPassConfig.DAILY_MISSIONS_MIN,
			DaevaPassConfig.DAILY_MISSIONS_MAX,
			DaevaPassConfig.WEEKLY_MISSIONS_MIN,
			DaevaPassConfig.WEEKLY_MISSIONS_MAX,
			DaevaPassConfig.SEASON_PVP_MISSIONS_MIN,
			DaevaPassConfig.SEASON_PVP_MISSIONS_MAX
		);
	}

	public static GeneratedSeason generate(
		long cycleIndex,
		long startSec,
		long endSec,
		boolean battleRoyaleMode,
		int durationDays,
		int rawMaxLevel,
		int rawKinahMin,
		int rawKinahMax,
		int rawQunaMin,
		int rawQunaMax,
		int rawQunaPercent,
		int rawDailyMin,
		int rawDailyMax,
		int rawWeeklyMin,
		int rawWeeklyMax,
		int rawSeasonPvpMin,
		int rawSeasonPvpMax
	) {
		int maxLevel = clamp(rawMaxLevel, 1, 40);
		int kinahMin = Math.max(1_000, rawKinahMin);
		int kinahMax = Math.max(kinahMin, rawKinahMax);
		int qunaMin = Math.max(1, rawQunaMin);
		int qunaMax = Math.max(qunaMin, rawQunaMax);
		int qunaPercent = clamp(rawQunaPercent, 10, 90);

		int dailyMin = clamp(rawDailyMin, 1, DAILY_SLOTS.length);
		int dailyMax = clamp(Math.max(dailyMin, rawDailyMax), dailyMin, DAILY_SLOTS.length);
		int weeklyMin = clamp(rawWeeklyMin, 1, WEEKLY_SLOTS.length);
		int weeklyMax = clamp(Math.max(weeklyMin, rawWeeklyMax), weeklyMin, WEEKLY_SLOTS.length);
		int seasonMin = clamp(rawSeasonPvpMin, 1, SEASON_SLOTS.length);
		int seasonMax = clamp(Math.max(seasonMin, rawSeasonPvpMax), seasonMin, SEASON_SLOTS.length);

		long salt = battleRoyaleMode ? 0x5B2A_91E7_4C3D_8811L : 0x3A9C_77D1_1F42_6605L;
		long seed = mix64(cycleIndex * 0x9E3779B97F4A7C15L ^ salt);
		Random rng = new Random(seed);

		SeasonDef season = new SeasonDef(
			STANDARD_SEASON_ID,
			"Standard Pass",
			maxLevel,
			Math.max(1, durationDays)
		);

		List<RewardDef> rewards = generateRewards(rng, maxLevel, kinahMin, kinahMax, qunaMin, qunaMax, qunaPercent);
		List<MissionDef> missions = generateMissions(rng, battleRoyaleMode, dailyMin, dailyMax, weeklyMin, weeklyMax, seasonMin, seasonMax);

		SeasonState state = new SeasonState(
			cycleIndex,
			STANDARD_SEASON_ID,
			seed,
			startSec,
			endSec,
			System.currentTimeMillis() / 1000L
		);

		return new GeneratedSeason(state, season, rewards, missions);
	}

	/**
	 * Category / Reward Generator:
	 * Randomly assigns each level (1..maxLevel) to EITHER Kinah-only ([kinahMin..kinahMax])
	 * OR Quna-only ([qunaMin..qunaMax]). NEVER puts Kinah and Quna on the same level.
	 */
	public static List<RewardDef> generateRewards(
		Random rng,
		int maxLevel,
		int kinahMin,
		int kinahMax,
		int qunaMin,
		int qunaMax,
		int qunaPercent
	) {
		int minSlice = maxLevel >= 4 ? Math.max(1, maxLevel / 4) : (maxLevel >= 2 ? 1 : 0);
		int desiredQuna = (int) Math.round(maxLevel * (qunaPercent / 100.0));
		int qunaLevels = maxLevel >= 2 ? clamp(desiredQuna, minSlice, maxLevel - minSlice) : 0;

		List<Boolean> isQunaTier = new ArrayList<>(maxLevel);
		for (int i = 0; i < maxLevel; i++) {
			isQunaTier.add(i < qunaLevels);
		}
		Collections.shuffle(isQunaTier, rng);

		List<RewardDef> out = new ArrayList<>(maxLevel);
		for (int level = 1; level <= maxLevel; level++) {
			int rewardId = BASE_REWARD_ID + (level - 1);
			if (isQunaTier.get(level - 1)) {
				int totalQuna = randBetween(rng, qunaMin, qunaMax);
				int basicQuna;
				int unlockQuna;
				if (totalQuna <= 1) {
					basicQuna = 1;
					unlockQuna = 0;
				} else {
					basicQuna = Math.max(1, totalQuna / 2);
					unlockQuna = totalQuna - basicQuna;
				}
				out.add(new RewardDef(
					rewardId,
					STANDARD_SEASON_ID,
					level,
					QUNA_ITEM_ID, basicQuna,
					0, 0,
					unlockQuna > 0 ? QUNA_ITEM_ID : 0, unlockQuna,
					0, 0
				));
			} else {
				int rawKinah = randBetween(rng, kinahMin, kinahMax);
				int rounded = ((rawKinah + 500) / 1000) * 1000;
				int totalKinah = clamp(rounded, kinahMin, kinahMax);
				int basicKinah = Math.max(1_000, ((int) Math.round(totalKinah * 0.40) / 500) * 500);
				if (basicKinah >= totalKinah) {
					basicKinah = totalKinah / 2;
				}
				int unlockKinah = totalKinah - basicKinah;
				out.add(new RewardDef(
					rewardId,
					STANDARD_SEASON_ID,
					level,
					KINAH_ITEM_ID, basicKinah,
					0, 0,
					KINAH_ITEM_ID, unlockKinah,
					0, 0
				));
			}
		}
		return out;
	}

	/**
	 * Mission Generator:
	 * Generates randomized verifiable Daily & Weekly gameplay missions and
	 * EXCLUSIVELY high-difficulty map-based PvP Season missions.
	 */
	public static List<MissionDef> generateMissions(
		Random rng,
		boolean battleRoyaleMode,
		int dailyMin,
		int dailyMax,
		int weeklyMin,
		int weeklyMax,
		int seasonMin,
		int seasonMax
	) {
		List<MissionDef> all = new ArrayList<>();

		int dailyCount = randBetween(rng, dailyMin, dailyMax);
		int weeklyCount = randBetween(rng, weeklyMin, weeklyMax);
		int seasonCount = randBetween(rng, seasonMin, seasonMax);

		// 1. Daily missions
		List<String> dailyPool = new ArrayList<>(battleRoyaleMode
			? List.of("BR_PLAY_MATCH", "BR_TOP_FINISH", "ONLINE_MINUTES", "KILL_MOBS", "ACQUIRE_ITEM", "ENTER_MAP", "PVP_TOTAL_KILLS", "FAST_KILL_MOBS")
			: List.of("KILL_MOBS", "KILL_MOBS_MAP", "ENTER_MAP", "NPC_BUY", "ACQUIRE_ITEM", "ONLINE_MINUTES", "CRAFT_ITEMS", "GATHER_NODES", "FAST_KILL_MOBS"));
		Collections.shuffle(dailyPool, rng);
		for (int i = 0; i < dailyCount; i++) {
			String archetype = dailyPool.get(i % dailyPool.size());
			all.add(buildGameplayMission(rng, DAILY_SLOTS[i], BattleQuestType.DAILY, archetype, battleRoyaleMode));
		}

		// 2. Weekly missions
		List<String> weeklyPool = new ArrayList<>(battleRoyaleMode
			? List.of("BR_PLAY_MATCH", "BR_TOP_FINISH", "ONLINE_MINUTES", "KILL_MOBS", "ACQUIRE_ITEM", "ENTER_MAP", "PVP_TOTAL_KILLS", "FAST_KILL_MOBS")
			: List.of("KILL_MOBS", "KILL_MOBS_MAP", "ENTER_MAP", "NPC_BUY", "ACQUIRE_ITEM", "ONLINE_MINUTES", "CRAFT_ITEMS", "GATHER_NODES", "FAST_KILL_MOBS"));
		Collections.shuffle(weeklyPool, rng);
		for (int i = 0; i < weeklyCount; i++) {
			String archetype = weeklyPool.get(i % weeklyPool.size());
			all.add(buildGameplayMission(rng, WEEKLY_SLOTS[i], BattleQuestType.WEEKLY, archetype, battleRoyaleMode));
		}

		// 3. Season missions — EXCLUSIVELY PvP, high difficulty, map-based, varied conditions & windows
		List<String> pvpPool = new ArrayList<>(List.of(
			"PVP_KILLS_MAP",
			"PVP_TIMED_HUNT",
			"PVP_FAST_KILL_WINDOW",
			"PVP_KILL_STREAK",
			"PVP_UNIQUE_VICTIMS",
			"PVP_TOTAL_KILLS"
		));
		Collections.shuffle(pvpPool, rng);

		List<MapTarget> pvpMaps = new ArrayList<>();
		if (battleRoyaleMode) {
			pvpMaps.add(BR_ARENA_MAP);
		} else {
			Collections.addAll(pvpMaps, STANDARD_PVP_MAPS);
			Collections.shuffle(pvpMaps, rng);
		}

		for (int i = 0; i < seasonCount; i++) {
			String archetype = pvpPool.get(i % pvpPool.size());
			MapTarget map = pvpMaps.get(i % pvpMaps.size());
			all.add(buildSeasonPvpMission(rng, SEASON_SLOTS[i], archetype, map, battleRoyaleMode));
		}

		return all;
	}

	private static MissionDef buildGameplayMission(
		Random rng,
		int eventId,
		BattleQuestType category,
		String archetype,
		boolean battleRoyaleMode
	) {
		boolean weekly = (category == BattleQuestType.WEEKLY);
		int exp = weekly ? randBetween(rng, 80, 100) : randBetween(rng, 25, 35);
		MapTarget map = battleRoyaleMode
			? BR_ARENA_MAP
			: STANDARD_GAMEPLAY_MAPS[rng.nextInt(STANDARD_GAMEPLAY_MAPS.length)];
		ItemTarget item = STANDARD_TARGET_ITEMS[rng.nextInt(STANDARD_TARGET_ITEMS.length)];

		return switch (archetype) {
			case "KILL_MOBS" -> {
				int target = weekly ? randBetween(rng, 45, 80) : randBetween(rng, 12, 25);
				yield new MissionDef(
					eventId, STANDARD_SEASON_ID, category, "KILL_MOBS", target, 0, 0, 0, exp,
					"Monster Hunter (" + target + ")",
					"Defeat " + target + " hostile monsters across Atreia.",
					"Caçador de Monstros (" + target + ")",
					"Derrote " + target + " monstros hostis em Atreia."
				);
			}
			case "KILL_MOBS_MAP" -> {
				int target = weekly ? randBetween(rng, 30, 55) : randBetween(rng, 10, 18);
				yield new MissionDef(
					eventId, STANDARD_SEASON_ID, category, "KILL_MOBS_MAP", target, 0, map.mapId(), 0, exp,
					map.nameEn() + " Hunt (" + target + ")",
					"Defeat " + target + " hostile monsters in " + map.nameEn() + ".",
					"Caçada em " + map.namePt() + " (" + target + ")",
					"Derrote " + target + " monstros hostis em " + map.namePt() + "."
				);
			}
			case "FAST_KILL_MOBS" -> {
				int target = weekly ? randBetween(rng, 7, 10) : randBetween(rng, 4, 6);
				int winSec = weekly ? 90 : 60;
				yield new MissionDef(
					eventId, STANDARD_SEASON_ID, category, "FAST_KILL_MOBS", target, winSec, 0, 0, exp,
					"Rapid Clear (" + target + " in " + winSec + "s)",
					"Defeat " + target + " hostile monsters within " + winSec + " seconds.",
					"Limpeza Veloz (" + target + " em " + winSec + "s)",
					"Derrote " + target + " monstros hostis em até " + winSec + " segundos."
				);
			}
			case "ENTER_MAP" -> {
				int target = weekly ? randBetween(rng, 2, 4) : 1;
				yield new MissionDef(
					eventId, STANDARD_SEASON_ID, category, "ENTER_MAP", target, 0, map.mapId(), 0, exp,
					"Explore " + map.nameEn() + " (" + target + "x)",
					"Travel to " + map.nameEn() + " " + target + (target == 1 ? " time." : " times."),
					"Explorar " + map.namePt() + " (" + target + "x)",
					"Entre em " + map.namePt() + " " + target + (target == 1 ? " vez." : " vezes.")
				);
			}
			case "NPC_BUY" -> {
				int target = weekly ? randBetween(rng, 8, 15) : randBetween(rng, 2, 5);
				yield new MissionDef(
					eventId, STANDARD_SEASON_ID, category, "NPC_BUY", target, 0, 0, 0, exp,
					"Merchant Supply (" + target + ")",
					"Purchase " + target + " items from NPC merchants.",
					"Suprimentos do Mercador (" + target + ")",
					"Compre " + target + " itens em mercadores NPC."
				);
			}
			case "ACQUIRE_ITEM" -> {
				if (battleRoyaleMode) {
					int target = weekly ? randBetween(rng, 20, 35) : randBetween(rng, 5, 10);
					yield new MissionDef(
						eventId, STANDARD_SEASON_ID, category, "ACQUIRE_ITEM", target, 0, 0, 0, exp,
						"Arena Scavenger (" + target + ")",
						"Loot " + target + " items from Battle Royale corpses or monsters.",
						"Saqueador da Arena (" + target + ")",
						"Saqueie " + target + " itens de corpos ou monstros no Battle Royale."
					);
				}
				int target = weekly ? randBetween(rng, 8, 15) : randBetween(rng, 3, 6);
				yield new MissionDef(
					eventId, STANDARD_SEASON_ID, category, "ACQUIRE_ITEM", target, 0, 0, item.itemId(), exp,
					"Acquire " + item.nameEn() + " (" + target + ")",
					"Obtain " + target + "x " + item.nameEn() + " via monsters, NPCs, or crafting.",
					"Obter " + item.namePt() + " (" + target + ")",
					"Adquira " + target + "x " + item.namePt() + " por monstros, NPCs ou fabricação."
				);
			}
			case "CRAFT_ITEMS" -> {
				int target = weekly ? randBetween(rng, 8, 16) : randBetween(rng, 2, 5);
				yield new MissionDef(
					eventId, STANDARD_SEASON_ID, category, "CRAFT_ITEMS", target, 0, 0, 0, exp,
					"Master Artisan (" + target + ")",
					"Successfully craft " + target + " items.",
					"Artesão de Atreia (" + target + ")",
					"Fabrique " + target + " itens com sucesso."
				);
			}
			case "GATHER_NODES" -> {
				int target = weekly ? randBetween(rng, 15, 25) : randBetween(rng, 4, 8);
				yield new MissionDef(
					eventId, STANDARD_SEASON_ID, category, "GATHER_NODES", target, 0, 0, 0, exp,
					"Field Harvester (" + target + ")",
					"Gather resources from " + target + " nodes.",
					"Coletor de Campo (" + target + ")",
					"Colete recursos em " + target + " pontos de extração."
				);
			}
			case "BR_PLAY_MATCH" -> {
				int target = weekly ? randBetween(rng, 5, 10) : randBetween(rng, 1, 3);
				yield new MissionDef(
					eventId, STANDARD_SEASON_ID, category, "BR_PLAY_MATCH", target, 0, 0, 0, exp,
					"Battle Royale Combatant (" + target + ")",
					"Complete " + target + " Battle Royale matches.",
					"Combatente Battle Royale (" + target + ")",
					"Complete " + target + " partidas de Battle Royale."
				);
			}
			case "BR_TOP_FINISH" -> {
				int target = weekly ? randBetween(rng, 2, 4) : 1;
				yield new MissionDef(
					eventId, STANDARD_SEASON_ID, category, "BR_TOP_FINISH", target, 0, 0, 0, exp,
					"Top 5 Survivor (" + target + "x)",
					"Finish in the Top 5 of a Battle Royale match " + target + (target == 1 ? " time." : " times."),
					"Sobrevivente Top 5 (" + target + "x)",
					"Termine no Top 5 do Battle Royale " + target + (target == 1 ? " vez." : " vezes.")
				);
			}
			case "PVP_TOTAL_KILLS" -> {
				int target = weekly ? randBetween(rng, 10, 18) : randBetween(rng, 2, 4);
				yield new MissionDef(
					eventId, STANDARD_SEASON_ID, category, "PVP_TOTAL_KILLS", target, 0, 0, 0, exp,
					"Arena Eliminations (" + target + ")",
					"Eliminate " + target + " enemy players in PvP combat.",
					"Eliminações na Arena (" + target + ")",
					"Elimine " + target + " jogadores inimigos em combate PvP."
				);
			}
			default -> {
				int target = weekly ? randBetween(rng, 150, 240) : randBetween(rng, 20, 40);
				yield new MissionDef(
					eventId, STANDARD_SEASON_ID, category, "ONLINE_MINUTES", target, 0, 0, 0, exp,
					"Stay Online (" + target + " min)",
					"Remain active in-game for " + target + " minutes.",
					"Tempo Online (" + target + " min)",
					"Permaneça ativo no jogo por " + target + " minutos."
				);
			}
		};
	}

	private static MissionDef buildSeasonPvpMission(
		Random rng,
		int eventId,
		String archetype,
		MapTarget map,
		boolean battleRoyaleMode
	) {
		int exp = randBetween(rng, 210, 260);
		return switch (archetype) {
			case "PVP_KILLS_MAP" -> {
				int target = randBetween(rng, 18, 32);
				yield new MissionDef(
					eventId, STANDARD_SEASON_ID, BattleQuestType.SEASON, "PVP_KILLS_MAP", target, 0, map.mapId(), 0, exp,
					"PvP Conqueror: " + map.nameEn() + " (" + target + ")",
					"Defeat " + target + " enemy players in " + map.nameEn() + " during the season.",
					"Conquistador PvP: " + map.namePt() + " (" + target + ")",
					"Elimine " + target + " jogadores inimigos em " + map.namePt() + " na temporada."
				);
			}
			case "PVP_TIMED_HUNT" -> {
				int target = randBetween(rng, 8, 15);
				int hours = randBetween(rng, 3, 6);
				int winSec = hours * 3600;
				yield new MissionDef(
					eventId, STANDARD_SEASON_ID, BattleQuestType.SEASON, "PVP_TIMED_HUNT", target, winSec, map.mapId(), 0, exp,
					"PvP Warlord: " + map.nameEn() + " (" + target + " in " + hours + "h)",
					"Defeat " + target + " enemy players in " + map.nameEn() + " within " + hours + " hours.",
					"Senhor da Guerra: " + map.namePt() + " (" + target + " em " + hours + "h)",
					"Elimine " + target + " jogadores inimigos em " + map.namePt() + " em até " + hours + " horas."
				);
			}
			case "PVP_FAST_KILL_WINDOW" -> {
				int target = randBetween(rng, 3, 5);
				int winSec = randBetween(rng, 2, 4) * 60;
				yield new MissionDef(
					eventId, STANDARD_SEASON_ID, BattleQuestType.SEASON, "PVP_FAST_KILL_WINDOW", target, winSec, map.mapId(), 0, exp,
					"PvP Blitz: " + map.nameEn() + " (" + target + " in " + winSec + "s)",
					"Defeat " + target + " enemy players in " + map.nameEn() + " within " + winSec + " seconds.",
					"Blitz PvP: " + map.namePt() + " (" + target + " em " + winSec + "s)",
					"Elimine " + target + " jogadores inimigos em " + map.namePt() + " em até " + winSec + " segundos."
				);
			}
			case "PVP_KILL_STREAK" -> {
				int target = randBetween(rng, 5, 8);
				yield new MissionDef(
					eventId, STANDARD_SEASON_ID, BattleQuestType.SEASON, "PVP_KILL_STREAK", target, 0, map.mapId(), 0, exp,
					"PvP Unstoppable (" + target + " Streak in " + map.nameEn() + ")",
					"Defeat " + target + " enemy players in a row without dying in " + map.nameEn() + ".",
					"Imparável no PvP (Sequência de " + target + " em " + map.namePt() + ")",
					"Elimine " + target + " jogadores inimigos seguidos sem morrer em " + map.namePt() + "."
				);
			}
			case "PVP_UNIQUE_VICTIMS" -> {
				int target = randBetween(rng, 10, 18);
				yield new MissionDef(
					eventId, STANDARD_SEASON_ID, BattleQuestType.SEASON, "PVP_UNIQUE_VICTIMS", target, 0, map.mapId(), 0, exp,
					"PvP Nemesis: " + map.nameEn() + " (" + target + " Rivals)",
					"Defeat " + target + " distinct enemy players in " + map.nameEn() + ".",
					"Nêmesis PvP: " + map.namePt() + " (" + target + " Rivais)",
					"Elimine " + target + " jogadores inimigos distintos em " + map.namePt() + "."
				);
			}
			default -> {
				int target = randBetween(rng, 25, 45);
				int mapId = battleRoyaleMode ? BR_ARENA_MAP.mapId() : 0;
				String locEn = battleRoyaleMode ? " in " + BR_ARENA_MAP.nameEn() : " across PvP zones";
				String locPt = battleRoyaleMode ? " em " + BR_ARENA_MAP.namePt() : " nas zonas PvP";
				yield new MissionDef(
					eventId, STANDARD_SEASON_ID, BattleQuestType.SEASON, "PVP_TOTAL_KILLS", target, 0, mapId, 0, exp,
					"Season PvP Champion (" + target + " Kills)",
					"Defeat " + target + " enemy players" + locEn + " this season.",
					"Campeão PvP da Temporada (" + target + " Abates)",
					"Elimine " + target + " jogadores inimigos" + locPt + " nesta temporada."
				);
			}
		};
	}

	/**
	 * Validates that loaded DB Daeva Pass data strictly complies with the redesigned rules:
	 * single Standard Pass (2027), mutually exclusive Kinah-only OR Quna-only reward tiers
	 * within configured bounds, zero deprecated spend missions, and exclusively PvP Season missions.
	 */
	public static boolean isValidSeasonConfig(
		List<SeasonDef> seasons,
		List<RewardDef> rewards,
		List<MissionDef> missions,
		int kinahMin,
		int kinahMax,
		int qunaMin,
		int qunaMax
	) {
		if (seasons == null || seasons.size() != 1 || seasons.get(0).seasonId() != STANDARD_SEASON_ID) {
			return false;
		}
		if (rewards == null || rewards.isEmpty() || missions == null || missions.isEmpty()) {
			return false;
		}
		int kinahLevels = 0;
		int qunaLevels = 0;
		for (RewardDef r : rewards) {
			if (r.seasonId() != STANDARD_SEASON_ID) {
				return false;
			}
			if (r.basicItem2() != 0 || r.basicCount2() != 0 || r.unlockItem2() != 0 || r.unlockCount2() != 0) {
				return false; // Never both currencies simultaneously
			}
			boolean hasKinah = r.basicItem1() == KINAH_ITEM_ID || r.unlockItem1() == KINAH_ITEM_ID;
			boolean hasQuna = r.basicItem1() == QUNA_ITEM_ID || r.unlockItem1() == QUNA_ITEM_ID;
			if (hasKinah == hasQuna) {
				return false; // Must be strictly XOR
			}
			int total = r.basicCount1() + r.unlockCount1();
			if (hasKinah) {
				if (total < kinahMin || total > kinahMax) {
					return false;
				}
				kinahLevels++;
			} else {
				if (total < qunaMin || total > qunaMax) {
					return false;
				}
				qunaLevels++;
			}
		}
		if (rewards.size() >= 2 && (kinahLevels == 0 || qunaLevels == 0)) {
			return false;
		}

		int daily = 0;
		int weekly = 0;
		int seasonPvp = 0;
		for (MissionDef m : missions) {
			if (m.seasonId() != STANDARD_SEASON_ID || isDeprecatedMissionType(m.missionType())) {
				return false;
			}
			switch (m.category()) {
				case DAILY -> daily++;
				case WEEKLY -> weekly++;
				case SEASON -> {
					if (!isPvpMissionType(m.missionType())) {
						return false; // Season missions MUST be exclusively PvP
					}
					seasonPvp++;
				}
			}
		}
		return daily > 0 && weekly > 0 && seasonPvp > 0;
	}

	private static int randBetween(Random rng, int min, int max) {
		if (max <= min) {
			return min;
		}
		return min + rng.nextInt(max - min + 1);
	}

	private static int clamp(int val, int min, int max) {
		return Math.max(min, Math.min(max, val));
	}

	private static long mix64(long z) {
		z = (z ^ (z >>> 30)) * 0xBF58476D1CE4E5B9L;
		z = (z ^ (z >>> 27)) * 0x94D049BB133111EBL;
		return z ^ (z >>> 31);
	}
}
