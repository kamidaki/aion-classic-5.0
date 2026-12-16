package com.aionemu.gameserver;

import static org.junit.jupiter.api.Assertions.*;

import java.io.File;
import java.lang.reflect.Field;
import java.lang.reflect.Method;
import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import java.sql.Timestamp;
import java.util.List;
import java.util.Set;

import javax.xml.bind.JAXBContext;
import javax.xml.bind.Unmarshaller;

import org.junit.jupiter.api.AfterAll;
import org.junit.jupiter.api.BeforeAll;
import org.junit.jupiter.api.Test;

import com.aionemu.gameserver.configs.main.GSConfig;
import com.aionemu.gameserver.dataholders.DataManager;
import com.aionemu.gameserver.dataholders.ItemData;
import com.aionemu.gameserver.dataholders.PlayerExperienceTable;
import com.aionemu.gameserver.dataholders.PlayerInitialData;
import com.aionemu.gameserver.dataholders.RecipeData;
import com.aionemu.gameserver.dataholders.SkillData;
import com.aionemu.gameserver.dataholders.SkillTreeData;
import com.aionemu.gameserver.model.Gender;
import com.aionemu.gameserver.model.PlayerClass;
import com.aionemu.gameserver.model.Race;
import com.aionemu.gameserver.model.account.Account;
import com.aionemu.gameserver.model.account.PlayerAccountData;
import com.aionemu.gameserver.model.animations.ActionAnimation;
import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.model.gameobjects.player.PlayerAppearance;
import com.aionemu.gameserver.model.gameobjects.player.PlayerCommonData;
import com.aionemu.gameserver.model.gameobjects.player.PlayerSettings;
import com.aionemu.gameserver.model.gameobjects.player.RecipeList;
import com.aionemu.gameserver.model.skill.PlayerSkillList;
import com.aionemu.gameserver.network.aion.AionConnection;
import com.aionemu.gameserver.network.aion.AionServerPacket;
import com.aionemu.gameserver.network.aion.clientpackets.CM_CREATE_CHARACTER;
import com.aionemu.gameserver.network.aion.serverpackets.SM_ACTION_ANIMATION;
import com.aionemu.gameserver.network.aion.serverpackets.SM_CHARACTER_LIST;
import com.aionemu.gameserver.network.aion.serverpackets.SM_CREATE_CHARACTER;
import com.aionemu.gameserver.network.aion.serverpackets.SM_DELETE_CHARACTER;
import com.aionemu.gameserver.services.RecipeService;
import com.aionemu.gameserver.services.SkillLearnService;
import com.aionemu.gameserver.services.player.QuickbarPresetService;
import com.aionemu.gameserver.utils.PacketSendUtility;

/**
 * Regression tests for character creation (CM_CREATE_CHARACTER / PlayerService.newPlayer / RecipeService /
 * SkillLearnService / PacketSendUtility) and character deletion / lobby UI sync
 * (SM_DELETE_CHARACTER / SM_CHARACTER_LIST / Account sorting / PlayerAccountData date sync).
 *
 * @author Lost Academy Group
 */
class CharacterCreationAndDeletionTest {

	private static ItemData prevItemData;
	private static SkillData prevSkillData;
	private static SkillTreeData prevSkillTreeData;
	private static RecipeData prevRecipeData;
	private static PlayerExperienceTable prevExpTable;
	private static PlayerInitialData prevInitialData;

	private static final PlayerClass[] CLASSIC_50_CLASSES = {
		PlayerClass.GLADIATOR, PlayerClass.TEMPLAR,
		PlayerClass.ASSASSIN, PlayerClass.RANGER,
		PlayerClass.SORCERER, PlayerClass.SPIRIT_MASTER,
		PlayerClass.CLERIC, PlayerClass.CHANTER,
		PlayerClass.REVENANT, PlayerClass.BRAWLER,
		PlayerClass.LUMINESS, PlayerClass.PHOENIX,
		PlayerClass.SOUL_REAPER, PlayerClass.BARD
	};

	@BeforeAll
	static void loadStaticData() throws Exception {
		prevItemData = DataManager.ITEM_DATA;
		prevSkillData = DataManager.SKILL_DATA;
		prevSkillTreeData = DataManager.SKILL_TREE_DATA;
		prevRecipeData = DataManager.RECIPE_DATA;
		prevExpTable = DataManager.PLAYER_EXPERIENCE_TABLE;
		prevInitialData = DataManager.PLAYER_INITIAL_DATA;

		DataManager.ITEM_DATA = unmarshal(ItemData.class, "data/static_data/items/item_templates.xml");
		DataManager.SKILL_DATA = unmarshal(SkillData.class, "data/static_data/skills/skill_templates.xml");
		DataManager.SKILL_TREE_DATA = unmarshal(SkillTreeData.class, "data/static_data/skill_tree/craft_skill_tree.xml");
		DataManager.RECIPE_DATA = unmarshal(RecipeData.class, "data/static_data/recipe/recipe_templates.xml");
		DataManager.PLAYER_EXPERIENCE_TABLE = unmarshal(PlayerExperienceTable.class, "data/static_data/player_experience_table.xml");
		DataManager.PLAYER_INITIAL_DATA = unmarshal(PlayerInitialData.class, "data/static_data/player_initial_data.xml");
	}

	@AfterAll
	static void restoreStaticData() {
		DataManager.ITEM_DATA = prevItemData;
		DataManager.SKILL_DATA = prevSkillData;
		DataManager.SKILL_TREE_DATA = prevSkillTreeData;
		DataManager.RECIPE_DATA = prevRecipeData;
		DataManager.PLAYER_EXPERIENCE_TABLE = prevExpTable;
		DataManager.PLAYER_INITIAL_DATA = prevInitialData;
	}

	@SuppressWarnings("unchecked")
	private static <T> T unmarshal(Class<T> clazz, String xmlPath) throws Exception {
		JAXBContext jc = JAXBContext.newInstance(clazz);
		Unmarshaller unmarshaller = jc.createUnmarshaller();
		return (T) unmarshaller.unmarshal(new File(xmlPath));
	}

	private static byte[] serializePacketBody(AionServerPacket packet) throws Exception {
		ByteBuffer buf = ByteBuffer.allocate(8192).order(ByteOrder.LITTLE_ENDIAN);
		packet.setBuf(buf);
		Method writeImpl = null;
		for (Class<?> c = packet.getClass(); c != null && writeImpl == null; c = c.getSuperclass()) {
			try {
				writeImpl = c.getDeclaredMethod("writeImpl", AionConnection.class);
			} catch (NoSuchMethodException ignored) {
			}
		}
		assertNotNull(writeImpl, "writeImpl not found on " + packet.getClass().getName());
		writeImpl.setAccessible(true);
		writeImpl.invoke(packet, new Object[] { null });
		buf.flip();
		byte[] out = new byte[buf.remaining()];
		buf.get(out);
		return out;
	}

	private static Player buildCreationPhasePlayer(int objId, String name, Race race, PlayerClass playerClass) {
		PlayerCommonData pcd = new PlayerCommonData(objId);
		pcd.setName(name);
		pcd.setGender(Gender.MALE);
		pcd.setRace(race);
		pcd.setPlayerClass(playerClass);
		pcd.setLevel(1);
		PlayerAccountData pad = new PlayerAccountData(pcd, new PlayerAppearance());
		pad.setCreationDate(new Timestamp(1796340000_000L));
		Account acc = new Account(6);
		acc.setName("testacc");
		Player player = new Player(pad, acc);
		player.setRecipeList(new RecipeList());
		player.setSkillList(new PlayerSkillList());
		player.setPlayerSettings(new PlayerSettings());
		return player;
	}

	@Test
	void characterCreationLearnsCraftSkillsAndMorphRecipesWithoutNpeOrDbCallForAllClasses() {
		for (Race race : new Race[] { Race.ELYOS, Race.ASMODIANS }) {
			int expectedMorphRecipes = DataManager.RECIPE_DATA.getAutolearnRecipes(race, 40009, 1).size();
			assertTrue(expectedMorphRecipes > 0, "Expected auto-learned Lv 1 Morph Substances recipes for " + race);

			int objId = 10000;
			for (PlayerClass cls : CLASSIC_50_CLASSES) {
				Player player = buildCreationPhasePlayer(++objId, "Test" + cls.name().substring(0, 3), race, cls);
				assertNull(player.getEffectController(), "EffectController must be null during character creation");
				assertNull(player.getKnownList(), "KnownList must be null during character creation");

				assertDoesNotThrow(() -> SkillLearnService.learnNewSkills(player, 1, 1),
					"learnNewSkills threw during character creation for " + race + " " + cls);

				assertTrue(player.getSkillList().isSkillPresent(30002), cls + " must learn Essencetapping (30002) at Lv 1");
				assertTrue(player.getSkillList().isSkillPresent(30003), cls + " must learn Aethertapping (30003) at Lv 1");
				assertTrue(player.getSkillList().isSkillPresent(40009), cls + " must learn Morph Substances (40009) at Lv 1");
				assertEquals(expectedMorphRecipes, player.getRecipeList().size(),
					cls + " (" + race + ") must record all Lv 1 auto-learned Morph recipes in memory for storeNewPlayer()");

				assertTrue(QuickbarPresetService.initializeNewPlayerQuickbar(player));
				assertNotNull(player.getPlayerSettings().getShortcuts());
				assertTrue(player.getPlayerSettings().getShortcuts().length > 8);
			}
		}
	}

	@Test
	void craftingSkillLearnRemoveAndBroadcastAreNullSafeDuringCreation() {
		Player player = buildCreationPhasePlayer(20001, "CraftTest", Race.ELYOS, PlayerClass.TEMPLAR);
		// Learning Lv 1 Alchemy (40001) triggers SM_ACTION_ANIMATION broadcast + autoLearnRecipes.
		// Both must be completely safe when knownList == null and effectController == null.
		assertDoesNotThrow(() -> player.getSkillList().addSkill(player, 40001, 1));
		assertTrue(player.getSkillList().isSkillPresent(40001));

		// Removing a skill when effectController == null must not NPE
		assertDoesNotThrow(() -> SkillLearnService.removeSkill(player, 40001));
		assertFalse(player.getSkillList().isSkillPresent(40001));

		// Direct broadcastPacket with null knownList must not NPE
		assertDoesNotThrow(() -> PacketSendUtility.broadcastPacket(player,
			new SM_ACTION_ANIMATION(player.getObjectId(), ActionAnimation.CRAFT_LEVEL_UP), true));

		// Null recipeList safety in RecipeService.autoLearnRecipes
		player.setRecipeList(null);
		assertDoesNotThrow(() -> RecipeService.autoLearnRecipes(player, 40009, 1));
	}

	@Test
	void playerAccountDataSyncsCreationAndDeletionDatesToCommonData() {
		PlayerCommonData pcd = new PlayerCommonData(30001);
		pcd.setName("DateSync");
		pcd.setGender(Gender.FEMALE);
		pcd.setRace(Race.ELYOS);
		pcd.setPlayerClass(PlayerClass.CLERIC);
		pcd.setLevel(1);

		PlayerAccountData pad = new PlayerAccountData(pcd, new PlayerAppearance());
		Timestamp created = new Timestamp(1796340000_000L);
		Timestamp deleted = new Timestamp(1796340300_000L);
		pad.setCreationDate(created);
		pad.setDeletionDate(deleted);

		assertEquals(created, pad.getCreationDate());
		assertEquals(created, pcd.getCreationDate(), "PlayerCommonData.creationDate must stay synced for SM_CREATE_CHARACTER");
		assertEquals(deleted, pad.getDeletionDate());
		assertEquals(deleted, pcd.getDeletionDate(), "PlayerCommonData.deletionDate must stay synced");
		assertEquals(1796340300, pad.getDeletionTimeInSeconds());

		pad.setDeletionDate(null);
		assertNull(pcd.getDeletionDate());
		assertEquals(0, pad.getDeletionTimeInSeconds());
	}

	@Test
	void smDeleteCharacterMatchesGameDllWireLayoutAndResultCodes() throws Exception {
		int[] codes = {
			SM_DELETE_CHARACTER.RESULT_OK,
			SM_DELETE_CHARACTER.RESULT_FAILED,
			SM_DELETE_CHARACTER.RESULT_CHAR_NOT_EXIST,
			SM_DELETE_CHARACTER.RESULT_ALREADY_DELETED,
			SM_DELETE_CHARACTER.RESULT_GUILD_MEMBER,
			SM_DELETE_CHARACTER.RESULT_UNPURCHASED_CASH,
			SM_DELETE_CHARACTER.RESULT_AUCTION_LISTING,
			SM_DELETE_CHARACTER.RESULT_CREATION_COOLDOWN
		};
		for (int code : codes) {
			int delEpoch = (code == SM_DELETE_CHARACTER.RESULT_OK) ? 1796341500 : 0;
			SM_DELETE_CHARACTER pkt = new SM_DELETE_CHARACTER(code, 181, delEpoch);
			byte[] bytes = serializePacketBody(pkt);
			assertEquals(12, bytes.length, "Game.dll 0x1808C0430 reads exactly 12 bytes [D result][D oid][D deletionTime]");
			ByteBuffer bb = ByteBuffer.wrap(bytes).order(ByteOrder.LITTLE_ENDIAN);
			assertEquals(code, bb.getInt());
			assertEquals(181, bb.getInt());
			assertEquals(delEpoch, bb.getInt());
		}
	}

	@Test
	void accountSortedListPlacesValidNonDeletingCharactersBeforePendingDeletion() {
		Account account = new Account(6);

		PlayerCommonData deletingRecent = new PlayerCommonData(101);
		deletingRecent.setName("OldRecent");
		deletingRecent.setRace(Race.ELYOS);
		deletingRecent.setPlayerClass(PlayerClass.TEMPLAR);
		deletingRecent.setLevel(79);
		deletingRecent.setLastOnline(new Timestamp(1796340000_000L));
		PlayerAccountData padDeleting = new PlayerAccountData(deletingRecent, new PlayerAppearance());
		padDeleting.setDeletionDate(new Timestamp(1796340300_000L));

		PlayerCommonData validOlder = new PlayerCommonData(102);
		validOlder.setName("ValidChar");
		validOlder.setRace(Race.ELYOS);
		validOlder.setPlayerClass(PlayerClass.SORCERER);
		validOlder.setLevel(65);
		validOlder.setLastOnline(new Timestamp(1796300000_000L));
		PlayerAccountData padValidOlder = new PlayerAccountData(validOlder, new PlayerAppearance());

		PlayerCommonData validNeverPlayed = new PlayerCommonData(103);
		validNeverPlayed.setName("NewValid");
		validNeverPlayed.setRace(Race.ELYOS);
		validNeverPlayed.setPlayerClass(PlayerClass.GLADIATOR);
		validNeverPlayed.setLevel(1);
		PlayerAccountData padValidNew = new PlayerAccountData(validNeverPlayed, new PlayerAppearance());

		account.addPlayerAccountData(padDeleting);
		account.addPlayerAccountData(padValidNew);
		account.addPlayerAccountData(padValidOlder);

		List<PlayerAccountData> sorted = account.getSortedAccountsList();
		assertEquals(3, sorted.size());
		// Index 0 (selected automatically by Game.dll 0x18089FB8A) MUST be the most recent valid non-deleting character
		assertEquals(102, sorted.get(0).getPlayerCommonData().getPlayerObjId());
		assertEquals(103, sorted.get(1).getPlayerCommonData().getPlayerObjId());
		assertEquals(101, sorted.get(2).getPlayerCommonData().getPlayerObjId());
	}

	@Test
	void smCreateCharacterAndSmCharacterListWriteCreationAndDeletionAtOfficialOffsets() throws Exception {
		int createdEpoch = (int) (System.currentTimeMillis() / 1000L) - 3600;
		int deletionEpoch = (int) (System.currentTimeMillis() / 1000L) + 300;
		PlayerCommonData pcd = new PlayerCommonData(40001);
		pcd.setName("OffsetCheck");
		pcd.setGender(Gender.MALE);
		pcd.setRace(Race.ELYOS);
		pcd.setPlayerClass(PlayerClass.TEMPLAR);
		pcd.setLevel(25);
		PlayerAccountData pad = new PlayerAccountData(pcd, new PlayerAppearance());
		pad.setCreationDate(new Timestamp(createdEpoch * 1000L));
		pad.setDeletionDate(new Timestamp(deletionEpoch * 1000L));

		byte[] createBytes = serializePacketBody(new SM_CREATE_CHARACTER(pad, SM_CREATE_CHARACTER.RESPONSE_OK));
		// [D responseCode (4)] + writePlayerInfo (616) + 136 = 756 bytes
		assertEquals(756, createBytes.length);
		ByteBuffer cbb = ByteBuffer.wrap(createBytes).order(ByteOrder.LITTLE_ENDIAN);
		assertEquals(SM_CREATE_CHARACTER.RESPONSE_OK, cbb.getInt(0));
		assertEquals(createdEpoch, cbb.getInt(4 + 0x260), "creationDate must sit at entry offset 0x260 (608)");
		assertEquals(deletionEpoch, cbb.getInt(4 + 0x264), "deletionTime must sit at entry offset 0x264 (612)");

		Account account = new Account(6);
		account.addPlayerAccountData(pad);
		List<SM_CHARACTER_LIST> listPackets = SM_CHARACTER_LIST.of(account, 0x026F6C1B);
		assertEquals(2, listPackets.size(), "1 character must emit type 0 (empty) + type 2 (1 entry)");
		byte[] page0 = serializePacketBody(listPackets.get(0));
		byte[] page2 = serializePacketBody(listPackets.get(1));
		assertEquals(11, page0.length);
		assertEquals(0, page0[0]);
		assertEquals(0, page0[10]);

		assertEquals(2, page2[0]);
		assertEquals(1, page2[10]);
		ByteBuffer lbb = ByteBuffer.wrap(page2).order(ByteOrder.LITTLE_ENDIAN);
		assertEquals(0x026F6C1B, lbb.getInt(1));
		assertEquals(createdEpoch, lbb.getInt(11 + 0x260));
		assertEquals(deletionEpoch, lbb.getInt(11 + 0x264));
	}

	@Test
	void cmCreateCharacterRejectsWhenAccountAtCharacterLimit() throws Exception {
		int prevLimit = GSConfig.CHARACTER_LIMIT_COUNT;
		try {
			GSConfig.CHARACTER_LIMIT_COUNT = 2;
			Account account = new Account(6);
			for (int i = 1; i <= 2; i++) {
				PlayerCommonData pcd = new PlayerCommonData(50000 + i);
				pcd.setName("Slot" + i);
				pcd.setRace(Race.ELYOS);
				pcd.setPlayerClass(PlayerClass.TEMPLAR);
				pcd.setLevel(1);
				account.addPlayerAccountData(new PlayerAccountData(pcd, new PlayerAppearance()));
			}
			CM_CREATE_CHARACTER pkt = new CM_CREATE_CHARACTER(0x115, Set.of(AionConnection.State.AUTHED));
			Field clsField = pkt.getClass().getSuperclass().getDeclaredField("playerClass");
			clsField.setAccessible(true);
			clsField.set(pkt, PlayerClass.TEMPLAR);
			Method validate = CM_CREATE_CHARACTER.class.getDeclaredMethod("validateBasicInfo", Account.class);
			validate.setAccessible(true);
			int code = (int) validate.invoke(pkt, account);
			assertEquals(SM_CREATE_CHARACTER.RESPONSE_SERVER_LIMIT_EXCEEDED, code,
				"account.size() == CHARACTER_LIMIT_COUNT must return RESPONSE_SERVER_LIMIT_EXCEEDED (no off-by-one)");
		} finally {
			GSConfig.CHARACTER_LIMIT_COUNT = prevLimit;
		}
	}
}
