package com.aionemu.gameserver.questEngine;

import static org.junit.jupiter.api.Assertions.*;

import java.io.File;
import java.util.List;
import java.util.concurrent.atomic.AtomicInteger;

import javax.xml.XMLConstants;
import javax.xml.bind.JAXBContext;
import javax.xml.bind.Unmarshaller;
import javax.xml.validation.Schema;
import javax.xml.validation.SchemaFactory;

import org.junit.jupiter.api.BeforeAll;
import org.junit.jupiter.api.Test;

import com.aionemu.gameserver.dataholders.DataManager;
import com.aionemu.gameserver.dataholders.PlayerExperienceTable;
import com.aionemu.gameserver.dataholders.QuestsData;
import com.aionemu.gameserver.dataholders.XMLQuests;
import com.aionemu.gameserver.model.DialogAction;
import com.aionemu.gameserver.model.Gender;
import com.aionemu.gameserver.model.PlayerClass;
import com.aionemu.gameserver.model.Race;
import com.aionemu.gameserver.model.account.Account;
import com.aionemu.gameserver.model.account.PlayerAccountData;
import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.model.gameobjects.player.PlayerAppearance;
import com.aionemu.gameserver.model.gameobjects.player.PlayerCommonData;
import com.aionemu.gameserver.model.templates.QuestTemplate;
import com.aionemu.gameserver.model.templates.quest.QuestCategory;
import com.aionemu.gameserver.questEngine.handlers.AbstractQuestHandler;
import com.aionemu.gameserver.questEngine.handlers.models.XMLQuest;
import com.aionemu.gameserver.questEngine.model.QuestEnv;

/**
 * Audit verification for Classic 5.0 secondary quests availability, XML schema compliance,
 * class_permitted mapping, PC_ALL level-up registration, and Classic 5.0 dialog fallback
 * (Part I §6 of the Classic 5.0 General Audit).
 *
 * @author Lost Academy Group
 */
class SecondaryQuestsAuditTest {

	private static QuestsData questsData;
	private static Schema questScriptSchema;
	private static JAXBContext xmlQuestsContext;

	@BeforeAll
	static void load() throws Exception {
		SchemaFactory sf = SchemaFactory.newInstance(XMLConstants.W3C_XML_SCHEMA_NS_URI);
		Schema questDataSchema = sf.newSchema(new File("data/static_data/quest_data/quest_data.xsd"));
		Unmarshaller qdUnmarshaller = JAXBContext.newInstance(QuestsData.class).createUnmarshaller();
		qdUnmarshaller.setSchema(questDataSchema);
		questsData = (QuestsData) qdUnmarshaller.unmarshal(new File("data/static_data/quest_data/quest_data.xml"));
		DataManager.QUEST_DATA = questsData;
		DataManager.PLAYER_EXPERIENCE_TABLE = (PlayerExperienceTable) JAXBContext.newInstance(PlayerExperienceTable.class).createUnmarshaller()
			.unmarshal(new File("data/static_data/player_experience_table.xml"));

		questScriptSchema = sf.newSchema(new File("data/static_data/quest_script_data/quest_script_data.xsd"));
		xmlQuestsContext = JAXBContext.newInstance(XMLQuests.class);
	}

	@Test
	void reconstructedSecondaryQuestScriptFilesPassStrictXsdAndRegisterStartNpcs() throws Exception {
		String[] files = {
			"classic_reconstructed_report.xml",
			"classic_reconstructed_collect.xml",
			"classic_reconstructed_hunt.xml",
			"tiamaranta_mesa.xml",
			"teva.xml",
			"balic_treasury.xml",
			"apheta_beluslan.xml",
			"laphsaran.xml",
			"dokkaebi_realm.xml"
		};

		QuestEngine qe = QuestEngine.getInstance();
		qe.clear();
		Unmarshaller u = xmlQuestsContext.createUnmarshaller();
		u.setSchema(questScriptSchema);

		int totalRegistered = 0;
		for (String fn : files) {
			XMLQuests xq = (XMLQuests) u.unmarshal(new File("data/static_data/quest_script_data/" + fn));
			assertNotNull(xq, "Failed to unmarshal " + fn);
			for (XMLQuest q : xq.getAllQuests()) {
				if (questsData.getQuestById(q.getId()) != null) {
					q.register(qe);
					totalRegistered++;
				}
			}
		}
		assertTrue(totalRegistered >= 580, "Expected >= 580 reconstructed XML quest handlers registered, got " + totalRegistered);

		// Verify key Classic 5.0 secondary quests across visual categories (IMPORTANT, QUEST, SIGNIFICANT, SEEN_MARKER)
		// Inggison (IMPORTANT dark blue) on Veloso (798950) & Ambred (798951)
		assertTrue(qe.getQuestNpc(798950).getOnQuestStart().contains(14600), "Q14600 (IMPORTANT) must start at Veloso 798950");
		assertTrue(qe.getQuestNpc(798950).getOnQuestStart().contains(14601), "Q14601 (IMPORTANT) must start at Veloso 798950");
		assertTrue(qe.getQuestNpc(798951).getOnQuestStart().contains(14605), "Q14605 (IMPORTANT) must start at Ambred 798951");
		assertTrue(qe.getQuestNpc(798951).getOnQuestStart().contains(14606), "Q14606 (IMPORTANT) must start at Ambred 798951");

		// Gelkmaros (matching official PCAP 01_Login_World_Asmodians S_UPDATE_ZONE_QUEST 0x7E)
		assertTrue(qe.getQuestNpc(799409).getOnQuestStart().contains(24600), "Q24600 must start at Gyorvin 799409");
		assertTrue(qe.getQuestNpc(799409).getOnQuestStart().contains(24601), "Q24601 must start at Gyorvin 799409");
		assertTrue(qe.getQuestNpc(799249).getOnQuestStart().contains(24605), "Q24605 must start at Irkale 799249");
		assertTrue(qe.getQuestNpc(799249).getOnQuestStart().contains(24606), "Q24606 must start at Irkale 799249");
		assertTrue(qe.getQuestNpc(799258).getOnQuestStart().contains(24702), "Q24702 must start at Denskel 799258");

		// Tiamaranta Mesa (SEEN_MARKER purple & SIGNIFICANT pink)
		assertTrue(qe.getQuestNpc(802230).getOnQuestStart().contains(12137), "Q12137 (SEEN_MARKER) must start at 1st Greater Watching Eye 802230");
		assertTrue(qe.getQuestNpc(802251).getOnTalkEvent().contains(12137), "Q12137 must turn in at Completion Quartermaster 802251");
		assertTrue(qe.getQuestNpc(802073).getOnQuestStart().contains(14320), "Q14320 (SIGNIFICANT) must start at Altar Shugo 802073");

		// Sanctum (SIGNIFICANT pink & QUEST light blue)
		assertTrue(qe.getQuestNpc(801567).getOnQuestStart().contains(19105), "Q19105 (SIGNIFICANT) must start at Delphina 801567");
		assertTrue(qe.getQuestNpc(203807).getOnQuestStart().contains(19508), "Q19508 (QUEST) must start at Inofe 203807");

		// Balic Treasury (SEEN_MARKER purple) & Laphsaran (QUEST light blue) & Dokkaebi Realm (SIGNIFICANT pink)
		assertTrue(qe.getQuestNpc(209398).getOnQuestStart().contains(14500), "Q14500 (SEEN_MARKER) must start at Marmara 209398");
		assertTrue(qe.getQuestNpc(801815).getOnQuestStart().contains(60110), "Q60110 (QUEST) must start at Israphel's Apostle 801815");
		assertTrue(qe.getQuestNpc(801752).getOnQuestStart().contains(31000), "Q31000 (SIGNIFICANT) must start at Bhulra Imoog 801752");

		// Category sanity checks across visual colors
		assertEquals(QuestCategory.IMPORTANT, questsData.getQuestById(14600).getCategory());
		assertEquals(QuestCategory.SIGNIFICANT, questsData.getQuestById(14320).getCategory());
		assertEquals(QuestCategory.SEEN_MARKER, questsData.getQuestById(12137).getCategory());
		assertEquals(QuestCategory.QUEST, questsData.getQuestById(19508).getCategory());

		qe.clear();
	}

	@Test
	void classic50ClassPermittedAndPhoenixSelectableRewardsWorkCorrectly() {
		// Q10130 / Q20130 must allow REVENANT (not only legacy THUNDERER)
		assertTrue(questsData.getQuestById(10130).getClassPermitted().contains(PlayerClass.REVENANT));
		assertTrue(questsData.getQuestById(20130).getClassPermitted().contains(PlayerClass.REVENANT));

		// Q3901 / Q4901 must allow REAPER and SOUL_REAPER (replacing invalid RIDER)
		assertTrue(questsData.getQuestById(3901).getClassPermitted().contains(PlayerClass.REAPER));
		assertTrue(questsData.getQuestById(3901).getClassPermitted().contains(PlayerClass.SOUL_REAPER));
		assertFalse(questsData.getQuestById(3901).getClassPermitted().contains(null));

		// Q1010 / Q2010 must allow STRIKER and ORCHESTRATOR without null tokens
		List<PlayerClass> q1010Classes = questsData.getQuestById(1010).getClassPermitted();
		assertTrue(q1010Classes.contains(PlayerClass.STRIKER));
		assertTrue(q1010Classes.contains(PlayerClass.ORCHESTRATOR));
		assertFalse(q1010Classes.contains(null));

		// Phoenix must resolve the same selectable rewards as Gunner when a quest defines gunner_selectable_reward
		QuestTemplate withGunnerReward = questsData.getQuestTemplates().stream()
			.filter(q -> q.getMinlevelPermitted() < 99 && !q.getSelectableRewardByClass(PlayerClass.GUNNER).isEmpty())
			.findFirst()
			.orElseThrow(() -> new AssertionError("Expected at least one active quest with gunner_selectable_reward"));
		assertEquals(
			withGunnerReward.getSelectableRewardByClass(PlayerClass.GUNNER),
			withGunnerReward.getSelectableRewardByClass(PlayerClass.PHOENIX),
			"PHOENIX must resolve gunner_selectable_reward entries"
		);
	}

	@Test
	void pcAllQuestRegistersForBothRacesOnLevelChangedAndClassicDialogFallbackWorks() {
		QuestEngine qe = QuestEngine.getInstance();
		qe.clear();

		// Find an active PC_ALL quest to test registerOnLevelChanged for both Elyos and Asmodians
		QuestTemplate pcAllQuest = questsData.getQuestTemplates().stream()
			.filter(q -> q.getMinlevelPermitted() < 99 && q.getRacePermitted() == Race.PC_ALL)
			.findFirst()
			.orElseThrow(() -> new AssertionError("Expected at least one active PC_ALL quest"));

		AtomicInteger levelCalls = new AtomicInteger();
		AtomicInteger acceptedViaFallback = new AtomicInteger();
		int qid = pcAllQuest.getId();

		qe.addQuestHandler(new AbstractQuestHandler(qid) {
			@Override
			public void register() {
				qe.registerOnLevelChanged(questId);
			}

			@Override
			public void onLevelChangedEvent(Player player) {
				levelCalls.incrementAndGet();
			}

			@Override
			public boolean onDialogEvent(QuestEnv env) {
				// Legacy handler pattern: handles QUEST_ACCEPT_1 only, not QUEST_ACCEPT_SIMPLE
				if (env.getDialogActionId() == DialogAction.QUEST_ACCEPT_1) {
					acceptedViaFallback.incrementAndGet();
					return true;
				}
				return false;
			}
		});

		Player elyos = new Player(new PlayerAccountData(newCommonData(90101, Race.ELYOS), new PlayerAppearance()), new Account(1));
		Player asmo = new Player(new PlayerAccountData(newCommonData(90102, Race.ASMODIANS), new PlayerAppearance()), new Account(2));
		qe.onLevelChanged(elyos, false);
		qe.onLevelChanged(asmo, false);
		assertEquals(2, levelCalls.get(), "PC_ALL quest must trigger onLevelChanged for BOTH Elyos and Asmodians");

		QuestEnv env = new QuestEnv(null, elyos, qid, DialogAction.QUEST_ACCEPT_SIMPLE);
		assertTrue(qe.onDialog(env), "QUEST_ACCEPT_SIMPLE must fall back to QUEST_ACCEPT_1 for legacy Java handlers");
		assertEquals(1, acceptedViaFallback.get());

		qe.clear();
	}

	private static PlayerCommonData newCommonData(int id, Race race) {
		PlayerCommonData pcd = new PlayerCommonData(id);
		pcd.setRace(race);
		pcd.setGender(Gender.MALE);
		pcd.setPlayerClass(PlayerClass.PHOENIX);
		pcd.setLevel(55);
		return pcd;
	}
}
