package com.aionemu.gameserver;

import static org.junit.jupiter.api.Assertions.*;

import java.io.File;
import java.nio.file.Files;
import java.nio.file.Path;
import java.time.LocalDate;
import java.time.ZoneId;
import java.time.ZonedDateTime;
import java.util.List;
import java.util.Map;
import java.util.Set;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

import javax.xml.bind.JAXBContext;
import javax.xml.parsers.DocumentBuilderFactory;

import org.junit.jupiter.api.Test;
import org.w3c.dom.Document;
import org.w3c.dom.Element;
import org.w3c.dom.NodeList;

import com.aionemu.gameserver.configs.schedule.SiegeSchedules;
import com.aionemu.gameserver.dao.LoginEventDAO.LoginEventProgress;
import com.aionemu.gameserver.dataholders.LoginEventData;
import com.aionemu.gameserver.dataholders.LoginEventData.LoginEventTemplate;
import com.aionemu.gameserver.dataholders.SiegeLocationData;
import com.aionemu.gameserver.model.DialogAction;
import com.aionemu.gameserver.model.DialogPage;
import com.aionemu.gameserver.network.aion.serverpackets.SM_QUESTION_WINDOW;
import com.aionemu.gameserver.questEngine.handlers.CampaignQuestHandler;
import com.aionemu.gameserver.services.ClassChangeService;
import com.aionemu.gameserver.services.LoginEventService;
import com.aionemu.gameserver.services.teleport.TeleportService;

/**
 * Regressao consolidada da Auditoria Geral Aion Classic 5.0 (Secoes 4 a 16).
 *
 * @author Lost Academy Group
 */
class Classic50GeneralAuditRegressionTest {

	@Test
	void sec04_daevaAttendanceUses0900RolloverSingleCountAndEuRefillRules() throws Exception {
		ZoneId utc = ZoneId.of("UTC");
		// 08:59 pertence ao dia anterior; 09:00 inicia o novo dia de presenca
		assertEquals(LocalDate.of(2026, 4, 10), LoginEventService.toAttendanceDate(ZonedDateTime.of(2026, 4, 11, 8, 59, 0, 0, utc)));
		assertEquals(LocalDate.of(2026, 4, 11), LoginEventService.toAttendanceDate(ZonedDateTime.of(2026, 4, 11, 9, 0, 0, 0, utc)));

		LoginEventProgress p = new LoginEventProgress(1, 10041, 4, 1, "2026-04-11", 0, 0);
		assertTrue(LoginEventService.isAlreadyClaimedToday(p, LocalDate.of(2026, 4, 11)), "Mesmo dia nao pode ser coletado 2x");
		assertFalse(LoginEventService.isAlreadyClaimedToday(p, LocalDate.of(2026, 4, 12)), "Proximo dia deve liberar nova coleta");

		LoginEventData data = (LoginEventData) JAXBContext.newInstance(LoginEventData.class).createUnmarshaller()
			.unmarshal(new File("data/static_data/login_event/login_events.xml"));
		LoginEventTemplate eu10041 = data.getEvent(10041);
		assertNotNull(eu10041, "Categoria EU Classic 5.0 10041 deve existir em login_events.xml");
		assertTrue(eu10041.isActive(), "Categoria EU 10041 deve estar ativa");
		assertFalse(eu10041.supportsReplenish(), "Categoria EU 10041 nao permite refill (replenish_cost_type=none)");
	}

	@Test
	void sec05_classic50SiegeHas120Locations14FortressesAndZeroRetail48Ids() throws Exception {
		SiegeLocationData siegeData = (SiegeLocationData) JAXBContext.newInstance(SiegeLocationData.class).createUnmarshaller()
			.unmarshal(new File("data/static_data/siege/siege_locations.xml"));
		assertEquals(14, siegeData.getFortress().size(), "Classic 5.0 possui exatamente 14 fortalezas");
		assertEquals(63, siegeData.getArtifacts().size(), "Classic 5.0 possui 63 artefatos (49 standalone + 14 internos das fortalezas)");
		assertEquals(2, siegeData.getOutpost().size(), "Classic 5.0 possui exatamente 2 outposts (2111/3111)");
		assertEquals(55, siegeData.getCamps().size(), "Classic 5.0 possui exatamente 55 camps");
		assertEquals(120, siegeData.getSiegeLocations().size(), "Classic 5.0 possui exatamente 120 siege_locations");

		Set<Integer> forbiddenRetail48 = Set.of(5011, 6011, 6021, 7011, 8011, 9011);
		for (int id : forbiddenRetail48) {
			assertFalse(siegeData.getSiegeLocations().containsKey(id), "Localidade Retail 4.8 proibida encontrada: " + id);
		}

		SiegeSchedules schedules = SiegeSchedules.load();
		assertNotNull(schedules);
		assertEquals(14, schedules.getFortresses().size(), "siege_schedule.xml deve agendar exatamente as 14 fortalezas Classic 5.0");

		// Verificar integridade XSD e presenca de todos os 41 artefatos ativos + 14 fortalezas + 2 outposts em spawns/Siege/*.xml
		Set<Integer> spawnedSiegeIds = new java.util.HashSet<>();
		for (String fn : List.of("400010000_Reshanta.xml", "210050000_Inggison.xml",
				"220070000_Gelkmaros.xml", "800010000_Apheta_Beluslan.xml")) {
			String xml = Files.readString(Path.of("data/static_data/spawns/Siege/" + fn));
			assertFalse(xml.contains("<siege_spawn id="), fn + " deve usar atributo siege_id= (spawns.xsd), nao id=");
			Matcher m = Pattern.compile("<siege_spawn\\s+siege_id=\"(\\d+)\"").matcher(xml);
			while (m.find()) {
				spawnedSiegeIds.add(Integer.parseInt(m.group(1)));
			}
		}
		for (int activeBalaureaArt : List.of(2012, 2013, 2022, 2023, 3012, 3013, 3022, 3023)) {
			assertTrue(spawnedSiegeIds.contains(activeBalaureaArt),
				"Artefato ativo de Balaurea ausente em spawns/Siege: " + activeBalaureaArt);
		}
		assertEquals(57, spawnedSiegeIds.size(),
			"spawns/Siege deve conter exatamente 57 blocos ativos (14 fortalezas + 2 outposts + 41 artefatos standalone ativos)");

		String aphetaNpcs = Files.readString(Path.of("data/static_data/spawns/Npcs/800010000_Apheta_Beluslan.xml"));
		assertFalse(aphetaNpcs.contains("npc_id=\"279846\""),
			"NPC siege_shieldnpc 279846 nao deve estar em spawns/Npcs/800010000_Apheta_Beluslan.xml (causa ClassCastException)");
	}

	@Test
	void sec07_jucleasAndClassic50DialogActionIdsMatchClientHyperlinks() {
		assertEquals(79, DialogAction.PURIFY, "HACTION_PURIFY deve ser 79");
		assertEquals(83, DialogAction.ALTER_PURIFY, "HACTION_ALTER_PURIFY deve ser 83");
		assertEquals(130, DialogAction.RECOVERY_WITH_HEAL_FREE, "HACTION_RECOVERY_WITH_HEAL_FREE deve ser 130");
		assertEquals(909383, SM_QUESTION_WINDOW.STR_ASK_RECOVER_EXPERIENCE3, "String ID de recuperacao gratuita deve ser 909383");
		assertEquals(904584, SM_QUESTION_WINDOW.STR_UI_PURIFY, "String ID de PURIFY deve ser 904584");
		assertEquals(908040, SM_QUESTION_WINDOW.STR_UI_ALTER_PURIFY, "String ID de ALTER_PURIFY deve ser 908040");

		assertEquals(5, DialogPage.SELECT_QUEST_REWARD_WINDOW1.id());
		assertEquals(6, DialogPage.SELECT_QUEST_REWARD_WINDOW2.id());
		assertEquals(7, DialogPage.SELECT_QUEST_REWARD_WINDOW3.id());
		assertEquals(8, DialogPage.SELECT_QUEST_REWARD_WINDOW4.id());
		assertEquals(57, DialogPage.SELECT_QUEST_REWARD_WINDOW5.id());
		assertEquals(58, DialogPage.SELECT_QUEST_REWARD_WINDOW6.id());
	}

	@Test
	void sec08_09_allTimedEventsRemainDeactivatedWithPastEndDates() throws Exception {
		LocalDate maxAllowedEnd = LocalDate.of(2025, 12, 31);
		for (String rel : List.of("data/static_data/events/timed_events/retail_events.xml",
				"data/static_data/events/timed_events/custom_events.xml")) {
			String rawXml = Files.readString(Path.of(rel));
			assertFalse(Pattern.compile("<event_drops\\s*/>|<event_drops\\s*>\\s*</event_drops>").matcher(rawXml).find(),
				rel + " nao pode conter <event_drops/> vazio (viola events_config.xsd minOccurs=1)");
			Document doc = DocumentBuilderFactory.newInstance().newDocumentBuilder().parse(new File(rel));
			NodeList events = doc.getElementsByTagName("event");
			assertTrue(events.getLength() > 0, rel + " deve manter eventos catalogados");
			for (int i = 0; i < events.getLength(); i++) {
				Element ev = (Element) events.item(i);
				String endRaw = ev.getAttribute("end");
				assertFalse(endRaw.isBlank(), "Evento sem atributo end em " + rel);
				LocalDate endDate = LocalDate.parse(endRaw.substring(0, 10));
				assertFalse(endDate.isAfter(maxAllowedEnd),
					"Evento '" + ev.getAttribute("name") + "' em " + rel + " deve permanecer desativado com data passada: " + endRaw);
			}
		}
	}

	@Test
	void sec10_computeHeadingTowardsFacesTargetNpcInAllQuadrants() {
		// +X (East) -> 0, +Y (North) -> 30, -X (West) -> 60, -Y (South) -> 90 (Aion 120-unit heading)
		assertEquals(0, TeleportService.computeHeadingTowards(0f, 0f, 10f, 0f));
		assertEquals(30, TeleportService.computeHeadingTowards(0f, 0f, 0f, 10f));
		assertEquals(60, TeleportService.computeHeadingTowards(0f, 0f, -10f, 0f));
		assertEquals(90, TeleportService.computeHeadingTowards(0f, 0f, 0f, -10f));
	}

	@Test
	void sec12_ascendAutoCompletionMethodExistsAndIsScopedTo1010And2010() throws Exception {
		assertNotNull(ClassChangeService.class.getMethod("ensureClassic50AscensionCompleted",
			com.aionemu.gameserver.model.gameobjects.player.Player.class, boolean.class));
		String src = Files.readString(Path.of("src/com/aionemu/gameserver/services/ClassChangeService.java"))
			.replaceAll("(?s)/\\*.*?\\*/", "").replaceAll("//.*", "");
		assertFalse(src.contains("10153") || src.contains("10155") || src.contains("20153") || src.contains("20155"),
			"ensureClassic50AscensionCompleted nunca deve auto-completar missoes fora de 1010/2010");
	}

	@Test
	void sec13_gotoCoversActiveClassic50MapsWithoutDeadRetail48OrPlaceholders() throws Exception {
		String src = Files.readString(Path.of("data/handlers/admincommands/GoTo.java"));
		assertFalse(src.contains("1500, 1500, 250"), "GoTo nao pode conter coordenadas placeholder (1500, 1500, 250)");
		for (String dead : List.of("ATURAM_SKY_FORTRESS", "TEST_BASIC", "TEST_SERVER", "TEST_GIANTMONSTER", "ID_TEST_DUNGEON")) {
			assertFalse(src.contains("addLocation(" + dead), "Mapa morto Retail 4.8 nao pode estar em GoTo: " + dead);
		}
		for (String required : List.of("Lacrima", "GRIFFOEN", "HABROK", "LAND_OF_SHADOWS", "TIAMARANTA_MESA", "TEVA")) {
			assertTrue(src.contains(required), "Mapa ativo Classic 5.0 obrigatorio ausente em GoTo: " + required);
		}
	}

	@Test
	void sec14_10156And20156UseOfficialScriptDllCoordinatesAndValidPages() throws Exception {
		String q10156 = Files.readString(Path.of("data/handlers/quest/cloister_of_kaisinel/_10156BoundForInggison.java"));
		assertTrue(q10156.contains("1283") && q10156.contains("210") && q10156.contains("597") && q10156.contains("77"),
			"_10156 deve usar coordenadas oficiais do ScriptDLL64.dll (1283, 210, 597, H=77)");
		assertTrue(q10156.contains("onEnterWorldEvent"), "_10156 deve promover para REWARD ao entrar em Inggison");

		String q20156 = Files.readString(Path.of("data/handlers/quest/convent_of_marchutan/_20156TravelingToGelkmaros.java"));
		assertTrue(q20156.contains("1769") && q20156.contains("2958") && q20156.contains("556") && q20156.contains("39"),
			"_20156 deve usar coordenadas oficiais do ScriptDLL64.dll (1769, 2958, 556, H=39)");
		assertTrue(q20156.contains("2802") && !q20156.contains("sendQuestDialog(env, 2718)"),
			"_20156 deve usar pagina oficial 2802 (select6_2) e nao 2718 invalida");
	}

	@Test
	void sec15_calibratedNpcTemplatesMatchOfficialClassic50LevelsAndHp() throws Exception {
		String xml = Files.readString(Path.of("data/static_data/npcs/npc_templates.xml"));
		Map<Integer, Integer> expectedLevels = Map.of(
			215502, 7,    // Inggison Greenwood Sludger (Q10160)
			215503, 8,    // Inggison Greenwood Sludger (Q10160)
			219205, 3,    // Telos Water Splashing Brax (era Lv65 ELITE 174k HP)
			219238, 6,    // Telos Clodworm (era Lv99)
			221244, 70,   // Teva Nagolem (era Lv1 HP=1000)
			279672, 60,   // Apheta Beluslan Balaur Guardian General (era Lv1)
			258214, 55,   // Inggison Narasimha (era Lv1)
			257107, 65,   // Inggison Artefact Guardian 2012 Asmodian (alinhado com os 23 irmaos Lv65)
			210582, 16,   // Gigantic Box (era Lv80)
			211801, 35    // Mysterious Crate (era Lv80)
		);
		for (var e : expectedLevels.entrySet()) {
			Pattern p = Pattern.compile("<npc_template\\b[^>]*\\bnpc_id=\"" + e.getKey() + "\"[^>]*\\blevel=\"(\\d+)\"");
			Matcher m = p.matcher(xml);
			assertTrue(m.find(), "Template ausente para npc_id=" + e.getKey());
			assertEquals(e.getValue().intValue(), Integer.parseInt(m.group(1)),
				"Nivel divergente para npc_id=" + e.getKey());
		}
	}

	@Test
	void sec16_campaignQuestHandlerPageIdsAndQuestScriptsEliminateLoadFail() throws Exception {
		// select1..select10: 1011 + (N-1)*341
		assertEquals(1011, CampaignQuestHandler.page(1));
		assertEquals(4080, CampaignQuestHandler.page(10));
		// select11..select15: 6500 + (N-11)*341 (faixa 4421..6499 reservada a select_none e especiais)
		assertEquals(6500, CampaignQuestHandler.page(11));
		assertEquals(6841, CampaignQuestHandler.page(12));
		assertEquals(7182, CampaignQuestHandler.page(13)); // Veloso (10160) e Sherockian (20160)
		assertEquals(7523, CampaignQuestHandler.page(14));
		assertEquals(7864, CampaignQuestHandler.page(15));

		String ingXml = Files.readString(Path.of("data/static_data/quest_script_data/inggison.xml"));
		for (int qid : List.of(11296, 11298, 11300)) {
			assertTrue(ingXml.contains("id=\"" + qid + "\"") && !ingXml.matches("(?s).*id=\"" + qid + "\"[^>]*start_dialog_id=\"4762\".*"),
				"Quest " + qid + " em inggison.xml nao pode usar start_dialog_id=4762 inexistente");
		}
		String q1989 = Files.readString(Path.of("data/handlers/quest/daevanion/_1989ASagesTeachings.java"));
		assertTrue(q1989.contains("2631") && !q1989.contains("sendQuestDialog(env, 2651)"),
			"_1989ASagesTeachings deve usar pagina 2631 (nao 2651 invalida)");
		String q2989 = Files.readString(Path.of("data/handlers/quest/daevanion/_2989CeremonyOfTheWise.java"));
		assertTrue(q2989.contains("2631") && !q2989.contains("sendQuestDialog(env, 2651)"),
			"_2989CeremonyOfTheWise deve usar pagina 2631 (nao 2651 invalida)");
		String q3933 = Files.readString(Path.of("data/handlers/quest/miragent_holy_templar/_3933ClassPreceptorConsent.java"));
		assertTrue(q3933.contains("2461") && !q3933.contains("sendQuestDialog(env, 2460)"),
			"_3933ClassPreceptorConsent deve usar pagina 2461 (nao 2460 invalida)");
	}
}
