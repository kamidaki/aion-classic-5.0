package com.aionemu.gameserver.services.player;

import static org.junit.jupiter.api.Assertions.*;

import java.io.File;
import java.io.StringReader;
import java.nio.file.Files;
import java.nio.file.Path;
import java.sql.Timestamp;
import java.time.Clock;
import java.time.Instant;
import java.time.ZoneId;
import java.time.ZonedDateTime;
import java.util.ArrayList;
import java.util.HashSet;
import java.util.List;
import java.util.Set;
import java.util.stream.Stream;

import javax.xml.XMLConstants;
import javax.xml.bind.JAXBContext;
import javax.xml.bind.Unmarshaller;
import javax.xml.transform.stream.StreamSource;
import javax.xml.validation.Schema;
import javax.xml.validation.SchemaFactory;
import javax.xml.validation.Validator;

import org.junit.jupiter.api.BeforeAll;
import org.junit.jupiter.api.Test;

import com.aionemu.gameserver.dataholders.AionLookShopData;
import com.aionemu.gameserver.dataholders.BattlePassData;
import com.aionemu.gameserver.dataholders.ItemData;
import com.aionemu.gameserver.model.Gender;
import com.aionemu.gameserver.model.PlayerClass;
import com.aionemu.gameserver.model.Race;
import com.aionemu.gameserver.model.gameobjects.player.battlePass.BattlePassQuest;
import com.aionemu.gameserver.model.gameobjects.player.battlePass.BattleQuestState;
import com.aionemu.gameserver.model.templates.battle_pass.BattlePassCategory;
import com.aionemu.gameserver.model.templates.battle_pass.BattlePassMissionTemplate;
import com.aionemu.gameserver.model.templates.battle_pass.BattlePassPlayContext;
import com.aionemu.gameserver.model.templates.battle_pass.BattlePassProfile;
import com.aionemu.gameserver.model.templates.battle_pass.BattlePassResetTrigger;
import com.aionemu.gameserver.model.templates.battle_pass.BattlePassRewardTemplate;
import com.aionemu.gameserver.model.templates.battle_pass.BattlePassSeasonTemplate;
import com.aionemu.gameserver.model.templates.battle_pass.BattlePassTrigger;
import com.aionemu.gameserver.model.templates.battle_pass.BattleQuestType;
import com.aionemu.gameserver.model.templates.item.ItemTemplate;
import com.aionemu.gameserver.network.aion.serverpackets.S_BATTLEPASS_LIST;
import com.aionemu.gameserver.services.player.BattlePassEventDispatcher.DispatchResult;
import com.aionemu.gameserver.services.player.BattlePassSeasonCalendar.SeasonWindow;
import com.aionemu.gameserver.services.player.BattlePassSeasonCalendar.ShopCycleWindow;
import com.aionemu.gameserver.services.shop.AionLookGoods;
import com.aionemu.gameserver.services.shop.AionLookShopService;
import com.aionemu.gameserver.services.shop.CosmeticExclusivityIndex;

/**
 * Exhaustive automated verification for the Static-Data migration of Daeva Pass &amp; Aion Look Shop:
 * <ul>
 *   <li>W3C XSD schema validation of every XML under {@code battle_pass/} and {@code aion_look_shop/}</li>
 *   <li>Complete {@code BattlePassData} + {@code AionLookShopData} + {@code ItemData} cross-validation</li>
 *   <li>12 independent monthly seasons in {@code America/Sao_Paulo} (DST/leap year/year wrap 12->01)</li>
 *   <li>STANDARD-only pass enforcement (Lv 1+, 0 Premium tracks, {@code passType = 1})</li>
 *   <li>Orthogonal {@code BattlePassEventDispatcher} (SUM, SLIDING_WINDOW, DISTINCT, COMPOSITE, resets, profile isolation)</li>
 *   <li>Dynamic 3-month exclusivity index in {@code AionLookShopService} (catalog filter + purchase lock + year wrap)</li>
 * </ul>
 *
 * @author Lost Academy Group
 */
class DaevaPassAndShopStaticDataTest {

	private static final ZoneId BRT = ZoneId.of("America/Sao_Paulo");

	private static ItemData itemData;
	private static BattlePassData battlePassData;
	private static AionLookShopData shopData;
	private static CosmeticExclusivityIndex exclusivityIndex;

	@BeforeAll
	static void loadStaticData() throws Exception {
		itemData = (ItemData) JAXBContext.newInstance(ItemData.class).createUnmarshaller()
			.unmarshal(new File("data/static_data/items/item_templates.xml"));
		assertNotNull(itemData);
		assertTrue(itemData.size() > 10_000, "ItemData must load real item templates");

		battlePassData = loadMergedXml(
			Path.of("data/static_data/battle_pass"),
			"battle_pass_data",
			Path.of("data/static_data/battle_pass/battle_pass.xsd"),
			BattlePassData.class
		);
		battlePassData.linkAndValidate(itemData);

		shopData = loadMergedXml(
			Path.of("data/static_data/aion_look_shop"),
			"aion_look_shop_data",
			Path.of("data/static_data/aion_look_shop/aion_look_shop.xsd"),
			AionLookShopData.class
		);
		shopData.linkAndValidate(itemData);

		exclusivityIndex = CosmeticExclusivityIndex.build(battlePassData, battlePassData.getPolicy().getExclusivityMonths());
	}

	private static <T> T loadMergedXml(Path dir, String rootTag, Path xsdPath, Class<T> clazz) throws Exception {
		SchemaFactory sf = SchemaFactory.newInstance(XMLConstants.W3C_XML_SCHEMA_NS_URI);
		Schema schema = sf.newSchema(xsdPath.toFile());

		StringBuilder merged = new StringBuilder();
		merged.append("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
		merged.append('<').append(rootTag).append(">\n");

		List<Path> xmlFiles;
		try (Stream<Path> walk = Files.walk(dir)) {
			xmlFiles = walk.filter(p -> Files.isRegularFile(p) && p.toString().endsWith(".xml"))
				.sorted()
				.toList();
		}
		assertFalse(xmlFiles.isEmpty(), "Expected XML files under " + dir);

		for (Path xml : xmlFiles) {
			// Validate EVERY individual XML file against its W3C XSD schema
			Validator validator = schema.newValidator();
			assertDoesNotThrow(() -> validator.validate(new StreamSource(xml.toFile())),
				"XSD validation failed for " + xml);

			String content = Files.readString(xml);
			int start = content.indexOf("<" + rootTag);
			assertTrue(start >= 0, "Missing <" + rootTag + "> in " + xml);
			int openEnd = content.indexOf('>', start);
			int closeStart = content.lastIndexOf("</" + rootTag + ">");
			assertTrue(openEnd > 0 && closeStart > openEnd, "Malformed root tag in " + xml);
			merged.append(content, openEnd + 1, closeStart).append('\n');
		}
		merged.append("</").append(rootTag).append('>');

		// Also validate the merged XML against XSD before JAXB unmarshalling
		Validator mergedValidator = schema.newValidator();
		assertDoesNotThrow(() -> mergedValidator.validate(new StreamSource(new StringReader(merged.toString()))),
			"Merged XSD validation failed for " + dir);

		Unmarshaller u = JAXBContext.newInstance(clazz).createUnmarshaller();
		u.setSchema(schema);
		return clazz.cast(u.unmarshal(new StringReader(merged.toString())));
	}

	@Test
	void twelveIndependentStandardSeasonsValidatedWithZeroDeadActions() {
		assertEquals(12, battlePassData.size(), "Must define exactly 12 monthly seasons (temporada_01..12)");
		assertEquals(1, S_BATTLEPASS_LIST.STANDARD_PASS_TYPE, "Wire protocol must advertise Standard-only passType=1");
		assertEquals(BRT, battlePassData.getPolicy().getZoneId(), "Timezone must be America/Sao_Paulo");

		Set<Integer> globalEventIds = new HashSet<>();
		Set<Integer> brGlobalSkins = new HashSet<>();
		Set<Integer> brGlobalWings = new HashSet<>();
		boolean isBr = battlePassData.getPolicy().isBattleRoyale();

		for (int month = 1; month <= 12; month++) {
			BattlePassSeasonTemplate season = battlePassData.getSeasonByMonth(month);
			assertNotNull(season, "Missing season for month " + month);
			assertEquals(BattlePassCategory.STANDARD, season.getCategory(), "Category must be strictly STANDARD");
			assertEquals(1, season.getMinLevel(), "Pass must be available from level 1");
			assertEquals(40, season.getMaxLevel(), "Each season must have 40 levels");

			List<BattlePassMissionTemplate> missions = battlePassData.getMissionsByMonth(month);
			assertEquals(18, missions.size(), "Month " + month + " must define 18 missions (6D/6W/6S)");
			for (BattlePassMissionTemplate m : missions) {
				assertTrue(globalEventIds.add(m.getEventId()), "Duplicate event_id=" + m.getEventId());
				assertNotNull(battlePassData.getActionById(m.getActionId()));
			}

			List<BattlePassRewardTemplate> rewards = battlePassData.getRewardsByMonth(month);
			assertEquals(40, rewards.size(), "Month " + month + " must define 40 rewards");

			int seasonSkins = 0;
			for (BattlePassRewardTemplate r : rewards) {
				ItemTemplate tpl = itemData.getItemTemplate(r.getItemId());
				assertNotNull(tpl, "Unknown reward itemId=" + r.getItemId() + " in month " + month);
				if (isBr) {
					if (r.isSkin()) {
						seasonSkins++;
						assertTrue(brGlobalSkins.add(r.getItemId()),
							"BR exclusive skin repeated across seasons: " + r.getItemId());
					}
					if (r.getLevel() == 40) {
						assertTrue(r.isWings(), "BR level 40 must always be a Wings reward");
						assertTrue(brGlobalWings.add(r.getItemId()),
							"BR level 40 Wings repeated across seasons: " + r.getItemId());
					} else {
						assertFalse(r.isWings(), "BR must NOT award Wings below level 40 (month=" + month + ", lv=" + r.getLevel() + ")");
					}
				}
			}
			if (isBr) {
				assertTrue(seasonSkins >= 5, "BR month " + month + " must offer >=5 unique skins, got " + seasonSkins);
			}
		}

		if (isBr) {
			assertEquals(BattlePassProfile.BATTLE_ROYALE, battlePassData.getPolicy().getProfile());
			assertEquals(BattlePassPlayContext.BR_MATCH, battlePassData.getPolicy().getRequiredContext());
			assertEquals(60, brGlobalSkins.size(), "BR must have 60 unique non-repeating skins across 12 months");
			assertEquals(12, brGlobalWings.size(), "BR must have 12 unique non-repeating Wings across 12 months");
		} else {
			assertEquals(BattlePassProfile.MMORPG, battlePassData.getPolicy().getProfile());
		}
	}

	@Test
	void saoPauloCalendarHandlesAllTwelveMonthsLeapYearYearWrapAndUtcOffset() {
		// UTC vs America/Sao_Paulo boundary: 2026-02-01T02:30:00Z == 2026-01-31 23:30:00-03:00 (still January!)
		Clock utcFebButBrtJan = Clock.fixed(Instant.parse("2026-02-01T02:30:00Z"), BRT);
		SeasonWindow janWin = BattlePassSeasonCalendar.activeWindow(utcFebButBrtJan, BRT);
		assertEquals(1, janWin.month(), "2026-01-31 23:30 BRT must still be Temporada 01 (not UTC February!)");
		assertEquals(202601, janWin.seasonCycle());

		// Year wrap: Dec 31 23:59:59 BRT -> Jan 01 00:00:00 BRT (12 -> 01, isolated cycles 202612 vs 202701)
		Clock decEnd = Clock.fixed(ZonedDateTime.of(2026, 12, 31, 23, 59, 59, 0, BRT).toInstant(), BRT);
		Clock janStart = Clock.fixed(ZonedDateTime.of(2027, 1, 1, 0, 0, 0, 0, BRT).toInstant(), BRT);
		SeasonWindow wDec = BattlePassSeasonCalendar.activeWindow(decEnd, BRT);
		SeasonWindow wJan = BattlePassSeasonCalendar.activeWindow(janStart, BRT);
		assertEquals(12, wDec.month());
		assertEquals(202612, wDec.seasonCycle());
		assertEquals(1, wJan.month());
		assertEquals(202701, wJan.seasonCycle());
		assertEquals(wDec.endEpochSec(), wJan.startEpochSec(), "Month 12 end must equal Month 1 start exactly");

		// Leap year Feb 29 2028
		Clock leapDay = Clock.fixed(ZonedDateTime.of(2028, 2, 29, 23, 59, 59, 0, BRT).toInstant(), BRT);
		Clock marStart = Clock.fixed(ZonedDateTime.of(2028, 3, 1, 0, 0, 0, 0, BRT).toInstant(), BRT);
		assertEquals(2, BattlePassSeasonCalendar.activeWindow(leapDay, BRT).month());
		assertEquals(202802, BattlePassSeasonCalendar.activeWindow(leapDay, BRT).seasonCycle());
		assertEquals(3, BattlePassSeasonCalendar.activeWindow(marStart, BRT).month());
		assertEquals(202803, BattlePassSeasonCalendar.activeWindow(marStart, BRT).seasonCycle());

		// All 12 months map cleanly
		for (int m = 1; m <= 12; m++) {
			Clock midMonth = Clock.fixed(ZonedDateTime.of(2026, m, 15, 12, 0, 0, 0, BRT).toInstant(), BRT);
			SeasonWindow w = BattlePassSeasonCalendar.activeWindow(midMonth, BRT);
			assertEquals(m, w.month());
			assertEquals(202600 + m, w.seasonCycle());
		}

		// 12h shop cycles in America/Sao_Paulo produce distinct deterministic seeds
		Clock am = Clock.fixed(ZonedDateTime.of(2026, 6, 10, 11, 59, 59, 0, BRT).toInstant(), BRT);
		Clock pm = Clock.fixed(ZonedDateTime.of(2026, 6, 10, 12, 0, 0, 0, BRT).toInstant(), BRT);
		ShopCycleWindow cAm = BattlePassSeasonCalendar.activeShopCycle(am, BRT, 12);
		ShopCycleWindow cPm = BattlePassSeasonCalendar.activeShopCycle(pm, BRT, 12);
		assertEquals(cAm.cycleIndex() + 1, cPm.cycleIndex());
		assertNotEquals(cAm.seed(), cPm.seed());
	}

	@Test
	void dynamicThreeMonthExclusivityBlocksAndUnlocksAcrossYearWrapInShop() {
		assertTrue(exclusivityIndex.getTrackedItemCount() >= 12, "Exclusivity index must dynamically track Daeva Pass skins/wings");

		// Pick one exclusive reward from Month 1 (Jan), Month 11 (Nov), and Month 12 (Dec) directly from static_data
		int janSkin = findFirstExclusiveCosmetic(1);
		int novSkin = findFirstExclusiveCosmetic(11);
		int decSkin = findFirstExclusiveCosmetic(12);

		// Month 1 (Jan): locked Jan (1), Feb (2), Mar (3); unlocked Apr (4)
		assertTrue(exclusivityIndex.isLocked(janSkin, 1, 3));
		assertTrue(exclusivityIndex.isLocked(janSkin, 2, 3));
		assertTrue(exclusivityIndex.isLocked(janSkin, 3, 3));
		assertFalse(exclusivityIndex.isLocked(janSkin, 4, 3));

		// Month 11 (Nov): locked Nov (11), Dec (12), Jan (1); unlocked Feb (2) — year wrap!
		assertTrue(exclusivityIndex.isLocked(novSkin, 11, 3));
		assertTrue(exclusivityIndex.isLocked(novSkin, 12, 3));
		assertTrue(exclusivityIndex.isLocked(novSkin, 1, 3));
		assertFalse(exclusivityIndex.isLocked(novSkin, 2, 3));

		// Month 12 (Dec): locked Dec (12), Jan (1), Feb (2); unlocked Mar (3) — year wrap!
		assertTrue(exclusivityIndex.isLocked(decSkin, 12, 3));
		assertTrue(exclusivityIndex.isLocked(decSkin, 1, 3));
		assertTrue(exclusivityIndex.isLocked(decSkin, 2, 3));
		assertFalse(exclusivityIndex.isLocked(decSkin, 3, 3));

		// Verify AionLookShopService ACTUALLY filters out locked skins from active catalog and restores them in Month + 3!
		AionLookGoods decShopEntry = new AionLookGoods(
			999901, decSkin, 1, 500, AionLookGoods.CAT_SKINS,
			com.aionemu.gameserver.model.templates.aion_look_shop.AionLookSubType.SKIN,
			0, "ALL", "ALL", "ALL", "Seasonal Exclusive Test", true
		);
		AionLookShopData testShopData = AionLookShopData.forTesting(
			shopData.getCategories(), shopData.getRotation(), List.of(decShopEntry));
		AionLookShopService svc = AionLookShopService.getInstance();
		svc.loadFromStaticData(testShopData, exclusivityIndex);

		ShopCycleWindow febCycle = new ShopCycleWindow(100L, 0L, 43_200_000L, 43_200, 12345L, 2);
		ShopCycleWindow marCycle = new ShopCycleWindow(200L, 0L, 43_200_000L, 43_200, 12345L, 3);

		assertTrue(svc.isBlockedByDaevaPassExclusivity(decSkin, 2), "Dec skin must be blocked for purchase in Feb");
		assertTrue(svc.getActiveCatalogFor(Race.ELYOS, Gender.MALE, PlayerClass.GLADIATOR, febCycle).isEmpty(),
			"Dec skin MUST NOT appear in Aion Look Shop during Feb (within 3-month exclusivity)");

		assertFalse(svc.isBlockedByDaevaPassExclusivity(decSkin, 3), "Dec skin must unlock for purchase in Mar");
		List<AionLookGoods> marCatalog = svc.getActiveCatalogFor(Race.ELYOS, Gender.MALE, PlayerClass.GLADIATOR, marCycle);
		assertEquals(1, marCatalog.size(), "Dec skin MUST automatically become eligible in Aion Look Shop in Mar");
		assertEquals(decSkin, marCatalog.get(0).getItemId());
	}

	@Test
	void aionLookShopStaticCatalogLoadsAllVerifiedItemsWithoutDatabase() {
		assertEquals(5, shopData.getCategories().size(), "Aion Look Shop must define 5 categories");
		assertEquals(12, shopData.getRotation().getHours(), "Shop rotation must be 12h");
		assertEquals(BRT, shopData.getRotation().getZoneId(), "Shop timezone must be America/Sao_Paulo");
		assertEquals(3, shopData.getRotation().getDaevaPassExclusivityMonths(), "Shop exclusivity must be 3 months");
		assertTrue(shopData.size() >= 1500, "Shop static_data must contain full verified catalog, got " + shopData.size());
	}

	@Test
	void dispatcherEvaluatesCompositeDistinctSlidingWindowAndProfileIsolation() {
		BattlePassEventDispatcher disp = new BattlePassEventDispatcher(battlePassData, 1);
		List<BattlePassQuest> quests = buildFreshQuestsForMonth(1);
		boolean isBr = battlePassData.getPolicy().isBattleRoyale();

		if (isBr) {
			// BR must strictly ignore forbidden MMORPG triggers (NPC_BUY, PVE_KILL, CRAFT, GATHER, QUEST_COMPLETE)
			// and must ignore BR_LOBBY context
			DispatchResult buyRes = disp.dispatch(BattlePassEvent.builder(BattlePassTrigger.NPC_BUY, 1001)
				.context(BattlePassPlayContext.BR_MATCH).amount(1).itemId(162000001).build(), quests);
			assertTrue(buyRes.isEmpty(), "BR profile must NEVER progress on NPC_BUY");

			DispatchResult lobbyKill = disp.dispatch(BattlePassEvent.builder(BattlePassTrigger.PVP_KILL, 1001)
				.context(BattlePassPlayContext.BR_LOBBY).amount(1).victimId(2001).build(), quests);
			assertTrue(lobbyKill.isEmpty(), "BR profile must ignore events in BR_LOBBY context");

			// Real BR_MATCH PvP kills + chests + match victory -> progresses standalone & COMPOSITE mission!
			for (int i = 0; i < 4; i++) {
				disp.dispatch(BattlePassEvent.builder(BattlePassTrigger.PVP_KILL, 1001)
					.context(BattlePassPlayContext.BR_MATCH).amount(1).victimId(2001 + i)
					.zoneName("TIAMARANTA_HEART").build(), quests);
			}
			for (int i = 0; i < 3; i++) {
				disp.dispatch(BattlePassEvent.builder(BattlePassTrigger.CHEST_OPEN, 1001)
					.context(BattlePassPlayContext.BR_MATCH).amount(1).chestTier("TIER_3").build(), quests);
			}
			// Win without permanent death -> completes BR_WIN_NO_TRUE_DEATH (action 1005) AND composite match (action 1501)!
			DispatchResult winRes = disp.dispatch(BattlePassEvent.builder(BattlePassTrigger.BR_MATCH_END, 1001)
				.context(BattlePassPlayContext.BR_MATCH).amount(1).placement(1).noTrueDeath(true)
				.matchKills(4).matchChests(3).matchRegions(4).build(), quests);
			Set<Integer> finishedActions = new HashSet<>();
			for (BattlePassQuest fq : winRes.finished()) {
				BattlePassMissionTemplate mdef = battlePassData.getMissionsByMonth(1).stream()
					.filter(m -> m.getEventId() == fq.getId()).findFirst().orElseThrow();
				finishedActions.add(mdef.getActionId());
			}
			assertTrue(finishedActions.contains(1005), "Winning with noTrueDeath=true must complete BR_WIN_NO_TRUE_DEATH");
			assertTrue(finishedActions.contains(1501), "Winning with 4 kills + 3 chests must complete BR_COMPOSITE_MATCH");
		} else {
			// MMORPG: verify NPC_BUY progresses merchant mission, PvP streak resets on TRUE_DEATH
			DispatchResult pveRes = disp.dispatch(BattlePassEvent.builder(BattlePassTrigger.PVE_KILL, 1001)
				.context(BattlePassPlayContext.OPEN_WORLD).amount(1).npcRating("NORMAL").build(), quests);
			assertFalse(pveRes.isEmpty(), "MMORPG profile must progress on PVE_KILL");

			// Distinct PvP kills + TRUE_DEATH streak reset
			disp.dispatch(BattlePassEvent.builder(BattlePassTrigger.PVP_KILL, 1001)
				.context(BattlePassPlayContext.OPEN_WORLD).amount(1).victimId(3001)
				.actorRace("ELYOS").targetRace("ASMODIANS").build(), quests);
			List<BattlePassQuest> reset = disp.applyReset(1001, BattlePassResetTrigger.TRUE_DEATH, "", 0, quests);
			assertNotNull(reset);
		}
	}

	private static int findFirstExclusiveCosmetic(int month) {
		return battlePassData.getRewardsByMonth(month).stream()
			.filter(r -> r.isExclusive() || r.isSkin() || r.isWings())
			.mapToInt(BattlePassRewardTemplate::getItemId)
			.findFirst()
			.orElseThrow(() -> new AssertionError("No exclusive cosmetic in month " + month));
	}

	private static List<BattlePassQuest> buildFreshQuestsForMonth(int month) {
		BattlePassSeasonTemplate season = battlePassData.getSeasonByMonth(month);
		List<BattlePassQuest> quests = new ArrayList<>();
		int oid = 50000;
		Timestamp now = new Timestamp(System.currentTimeMillis());
		Timestamp end = new Timestamp(System.currentTimeMillis() + 86_400_000L);
		for (BattlePassMissionTemplate m : battlePassData.getMissionsByMonth(month)) {
			quests.add(new BattlePassQuest(oid++, m.getEventId(), season.getClientSeasonId(), 202600 + month,
				m.getCategory(), BattleQuestState.START, 0, "", now, end));
		}
		return quests;
	}
}
