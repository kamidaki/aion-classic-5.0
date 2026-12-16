package com.aionemu.gameserver.dataholders;

import static org.junit.jupiter.api.Assertions.*;

import java.io.File;
import java.util.List;

import javax.xml.bind.JAXBContext;

import org.junit.jupiter.api.BeforeAll;
import org.junit.jupiter.api.Test;

import com.aionemu.gameserver.model.Gender;
import com.aionemu.gameserver.model.PlayerClass;
import com.aionemu.gameserver.model.Race;
import com.aionemu.gameserver.model.account.Account;
import com.aionemu.gameserver.model.account.PlayerAccountData;
import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.model.gameobjects.player.PlayerAppearance;
import com.aionemu.gameserver.model.gameobjects.player.PlayerCommonData;
import com.aionemu.gameserver.model.templates.QuestTemplate;
import com.aionemu.gameserver.model.templates.portal.PortalLoc;
import com.aionemu.gameserver.model.templates.portal.PortalPath;
import com.aionemu.gameserver.model.templates.portal.QuestReq;

/**
 * Audit verification for Sanctum/Kaisinel -> Inggison (and Pandaemonium/Marchutan -> Gelkmaros) portals
 * (Part I §5 of the Classic 5.0 General Audit).
 *
 * @author Lost Academy Group
 */
class InggisonPortalsAuditTest {

	private static Portal2Data portal2;
	private static PortalLocData portalLoc;
	private static QuestsData questsData;

	@BeforeAll
	static void load() throws Exception {
		portal2 = (Portal2Data) JAXBContext.newInstance(Portal2Data.class).createUnmarshaller()
			.unmarshal(new File("data/static_data/portals/portal_template2.xml"));
		portalLoc = (PortalLocData) JAXBContext.newInstance(PortalLocData.class).createUnmarshaller()
			.unmarshal(new File("data/static_data/portals/portal_loc.xml"));
		questsData = (QuestsData) JAXBContext.newInstance(QuestsData.class).createUnmarshaller()
			.unmarshal(new File("data/static_data/quest_data/quest_data.xml"));
		DataManager.PLAYER_EXPERIENCE_TABLE = (PlayerExperienceTable) JAXBContext.newInstance(PlayerExperienceTable.class).createUnmarshaller()
			.unmarshal(new File("data/static_data/player_experience_table.xml"));
	}

	private static Player mockPlayer(Race race) {
		PlayerCommonData pcd = new PlayerCommonData(90001);
		pcd.setRace(race);
		pcd.setGender(Gender.MALE);
		pcd.setPlayerClass(PlayerClass.GLADIATOR);
		pcd.setLevel(50);
		return new Player(new PlayerAccountData(pcd, new PlayerAppearance()), new Account(1));
	}

	@Test
	void sanctumAndKaisinelInggisonPortalsUseActiveClassic50Quest10156() {
		Player elyos = mockPlayer(Race.ELYOS);
		QuestTemplate q10156 = questsData.getQuestById(10156);
		assertNotNull(q10156, "Classic 5.0 campaign 10156 (Bound for Inggison!) must exist");
		assertTrue(q10156.getMinlevelPermitted() < 99, "Quest 10156 must be active (not disabled Lv99)");

		for (int[] pair : new int[][] { { 730218, 104 }, { 730425, 104 }, { 730529, 10000 } }) {
			int npcId = pair[0];
			int dialog = pair[1];
			PortalPath path = portal2.getPortalDialogPath(npcId, dialog, elyos);
			assertNotNull(path, "Portal path missing for npcId=" + npcId + " dialog=" + dialog);
			assertEquals(2100500, path.getLocId());
			PortalLoc loc = portalLoc.getPortalLoc(path.getLocId());
			assertNotNull(loc);
			assertEquals(210050000, loc.getWorldId(), "Destination must be Inggison (210050000)");

			List<QuestReq> reqs = path.getQuestReq();
			assertNotNull(reqs);
			assertEquals(1, reqs.size());
			assertEquals(10156, reqs.get(0).getQuestId(), "Portal " + npcId + " must require Classic 5.0 quest 10156 (not disabled 10001/10031)");
			assertEquals(8, reqs.get(0).getQuestStep());
		}

		// Cloister of Kaisinel / Kaisinel Academy statues (730265 and overlapping 804457) both resolve cleanly
		for (int statueId : new int[] { 730265, 804457 }) {
			PortalPath toCloister = portal2.getPortalDialogPath(statueId, 10000, elyos);
			PortalPath toAcademy = portal2.getPortalDialogPath(statueId, 10001, elyos);
			assertNotNull(toCloister, "Statue " + statueId + " -> Cloister of Kaisinel missing");
			assertNotNull(toAcademy, "Statue " + statueId + " -> Kaisinel Academy missing");
			assertEquals(110020000, portalLoc.getPortalLoc(toCloister.getLocId()).getWorldId());
			assertEquals(110070000, portalLoc.getPortalLoc(toAcademy.getLocId()).getWorldId());
		}
	}

	@Test
	void pandaemoniumAndMarchutanGelkmarosPortalsUseActiveClassic50Quest20156() {
		Player asmo = mockPlayer(Race.ASMODIANS);
		QuestTemplate q20156 = questsData.getQuestById(20156);
		assertNotNull(q20156, "Classic 5.0 campaign 20156 (Traveling to Gelkmaros) must exist");
		assertTrue(q20156.getMinlevelPermitted() < 99, "Quest 20156 must be active (not disabled Lv99)");

		for (int[] pair : new int[][] { { 730219, 104 }, { 730428, 104 }, { 730530, 10000 } }) {
			int npcId = pair[0];
			int dialog = pair[1];
			PortalPath path = portal2.getPortalDialogPath(npcId, dialog, asmo);
			assertNotNull(path, "Portal path missing for npcId=" + npcId + " dialog=" + dialog);
			assertEquals(2200700, path.getLocId());
			assertEquals(220070000, portalLoc.getPortalLoc(path.getLocId()).getWorldId());
			assertEquals(1, path.getQuestReq().size());
			assertEquals(20156, path.getQuestReq().get(0).getQuestId());
			assertEquals(6, path.getQuestReq().get(0).getQuestStep());
		}

		for (int statueId : new int[] { 730268, 804458 }) {
			assertNotNull(portal2.getPortalDialogPath(statueId, 10000, asmo));
			assertNotNull(portal2.getPortalDialogPath(statueId, 10001, asmo));
		}
	}
}
