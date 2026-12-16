package com.aionemu.gameserver.services.player;

import static com.aionemu.gameserver.configs.main.SecurityConfig.MultiClientingRestrictionMode.SAME_FACTION;

import java.sql.Timestamp;
import java.util.Collections;
import java.util.List;
import java.util.Set;
import java.util.concurrent.ConcurrentHashMap;

import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

import com.aionemu.gameserver.world.geo.GeoService;
import com.aionemu.gameserver.configs.administration.AdminConfig;
import com.aionemu.gameserver.configs.main.GSConfig;
import com.aionemu.gameserver.configs.main.PeriodicSaveConfig;
import com.aionemu.gameserver.configs.main.SecurityConfig;
import com.aionemu.gameserver.dao.*;
import com.aionemu.gameserver.dataholders.DataManager;
import com.aionemu.gameserver.dataholders.PlayerInitialData;
import com.aionemu.gameserver.model.Expirable;
import com.aionemu.gameserver.model.TaskId;
import com.aionemu.gameserver.model.account.Account;
import com.aionemu.gameserver.model.account.CharacterPasskey.ConnectType;
import com.aionemu.gameserver.model.account.PlayerAccountData;
import com.aionemu.gameserver.model.gameobjects.Item;
import com.aionemu.gameserver.model.gameobjects.player.BindPointPosition;
import com.aionemu.gameserver.model.gameobjects.player.FriendList.Status;
import com.aionemu.gameserver.model.gameobjects.player.Macros;
import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.model.gameobjects.player.PlayerCommonData;
import com.aionemu.gameserver.model.gameobjects.player.emotion.Emotion;
import com.aionemu.gameserver.model.gameobjects.player.motion.Motion;
import com.aionemu.gameserver.model.gameobjects.player.title.Title;
import com.aionemu.gameserver.model.gameobjects.state.CreatureState;
import com.aionemu.gameserver.model.items.storage.IStorage;
import com.aionemu.gameserver.model.items.storage.Storage;
import com.aionemu.gameserver.model.items.storage.StorageType;
import com.aionemu.gameserver.model.siege.FortressLocation;
import com.aionemu.gameserver.model.team.alliance.PlayerAllianceService;
import com.aionemu.gameserver.model.team.group.PlayerGroupService;
import com.aionemu.gameserver.model.vortex.VortexLocation;
import com.aionemu.gameserver.network.aion.AionConnection;
import com.aionemu.gameserver.network.aion.serverpackets.*;
import com.aionemu.gameserver.network.aion.serverpackets.SM_ENTER_WORLD_CHECK.Msg;
import com.aionemu.gameserver.services.item.ItemChargeService;
import com.aionemu.gameserver.services.item.EnchantSynergyService;
import com.aionemu.gameserver.services.*;
import com.aionemu.gameserver.services.globaltrade.GlobalTradeService;
import com.aionemu.gameserver.services.instance.InstanceService;
import com.aionemu.gameserver.services.LegionService;
import com.aionemu.gameserver.services.SkillLearnService;
import com.aionemu.gameserver.services.mail.MailService;
import com.aionemu.gameserver.services.teleport.TeleportService;
import com.aionemu.gameserver.services.toypet.PetService;
import com.aionemu.gameserver.questEngine.QuestEngine;
import com.aionemu.gameserver.taskmanager.tasks.ExpireTimerTask;
import com.aionemu.gameserver.utils.PacketSendUtility;
import com.aionemu.gameserver.utils.PositionUtil;
import com.aionemu.gameserver.utils.ThreadPoolManager;
import com.aionemu.gameserver.utils.collections.DynamicServerPacketBodySplitList;
import com.aionemu.gameserver.utils.collections.SplitList;
import com.aionemu.gameserver.world.World;

/**
 * PlayerEnterWorldService - Classic 5.0 (EU).
 * Sequencia estrita de login e entrada no mundo alinhada ao PCAP oficial e comprovada no 7 - BACKUP EMULADOR.
 */
public final class PlayerEnterWorldService {

	private static final Logger log = LoggerFactory.getLogger("GAMECONNECTION_LOG");
	private static final Set<Integer> enteringWorld = ConcurrentHashMap.newKeySet();
	private static final ConcurrentHashMap<Integer, Object> lifecycleLocks = new ConcurrentHashMap<>();

	/**
	 * Returns the canonical per-player lifecycle lock shared between {@link PlayerEnterWorldService}
	 * and {@link PlayerLeaveWorldService}, serializing enter/leave transitions for the same objectId
	 * so a mid-login disconnect or shutdown can never race with partial player initialization.
	 */
	static Object getLifecycleLock(int playerObjId) {
		return lifecycleLocks.computeIfAbsent(playerObjId, k -> new Object());
	}

	static void releaseLifecycleLockIfIdle(int playerObjId, Object expectedLock) {
		if (!enteringWorld.contains(playerObjId) && World.getInstance().getPlayer(playerObjId) == null) {
			lifecycleLocks.remove(playerObjId, expectedLock);
		}
	}

	public static void startEnterWorld(final int objectId, final AionConnection client) {
		if (client == null || !client.isClientConnected()) {
			return;
		}
		log.info("[ENTER_WORLD] Solicitacao de entrada no mundo para objectId={}", objectId);
		validateAndEnterWorld(objectId, client);
	}

	private static void validateAndEnterWorld(final int objectId, final AionConnection client) {
		if (client == null || !client.isClientConnected()) {
			return;
		}
		Account account = client.getAccount();
		if (account == null) {
			client.sendPacket(new SM_ENTER_WORLD_CHECK(Msg.CONNECTION_ERROR));
			return;
		}
		PlayerAccountData playerAccData = account.getPlayerAccountData(objectId);
		if (playerAccData == null || playerAccData.getPlayerCommonData() == null) {
			client.sendPacket(new SM_ENTER_WORLD_CHECK(Msg.CONNECTION_ERROR));
			return;
		}
		if (playerAccData.getDeletionDate() != null) {
			log.info("[ENTER_WORLD] Entrada bloqueada para personagem {} marcado para delecao.", objectId);
			client.sendPacket(new SM_ENTER_WORLD_CHECK(Msg.CONNECTION_ERROR));
			return;
		}

		Timestamp lastOnline = playerAccData.getPlayerCommonData().getLastOnline();
		if (lastOnline != null && account.getAccessLevel() < AdminConfig.GM_PANEL) {
			if (System.currentTimeMillis() - lastOnline.getTime() < (GSConfig.CHARACTER_REENTRY_TIME * 1000L)) {
				log.info("[ENTER_WORLD] Reentry delay ativo para objectId={}", objectId);
				client.sendPacket(new SM_ENTER_WORLD_CHECK(Msg.REENTRY_TIME));
				return;
			}
		}

		enterWorldSynchronized(client, objectId, playerAccData);
	}

	public static void enterWorld(AionConnection client, int objectId) {
		if (client == null || !client.isClientConnected()) {
			return;
		}
		Account account = client.getAccount();
		if (account == null) {
			log.warn("[ENTER_WORLD] enterWorld chamado sem account valida para objectId={}", objectId);
			client.sendPacket(new SM_ENTER_WORLD_CHECK(Msg.CONNECTION_ERROR));
			return;
		}
		PlayerAccountData playerAccData = account.getPlayerAccountData(objectId);
		if (playerAccData == null || playerAccData.getPlayerCommonData() == null) {
			client.sendPacket(new SM_ENTER_WORLD_CHECK(Msg.CONNECTION_ERROR));
			return;
		}
		if (playerAccData.getDeletionDate() != null) {
			log.info("[ENTER_WORLD] Entrada bloqueada para personagem {} marcado para delecao.", objectId);
			client.sendPacket(new SM_ENTER_WORLD_CHECK(Msg.CONNECTION_ERROR));
			return;
		}
		enterWorldSynchronized(client, objectId, playerAccData);
	}

	private static void enterWorldSynchronized(AionConnection client, int objectId, PlayerAccountData playerAccData) {
		if (!enteringWorld.add(objectId)) {
			log.warn("Skipping concurrent enter world for {}", objectId);
			return;
		}

		final Object lock = getLifecycleLock(objectId);
		synchronized (lock) {
			try {
				if (!client.isClientConnected()) {
					log.info("[ENTER_WORLD] Cliente desconectou antes da entrada no mundo para objectId={}", objectId);
					return;
				}
				if (World.getInstance().getPlayer(objectId) != null) {
					log.warn("Duplicate character in world on enter world: {}", objectId);
					client.sendPacket(new SM_ENTER_WORLD_CHECK(Msg.REENTRY_TIME));
					return;
				}

				enterWorld(client, objectId, playerAccData);
			} catch (Throwable ex) {
				log.error("Error during enter world {}", objectId, ex);
				Player player = client.getActivePlayer();
				if (player != null) {
					cleanupFailedEnterWorld(client, player);
				}
				if (client.isClientConnected()) {
					client.sendPacket(new SM_ENTER_WORLD_CHECK(Msg.CONNECTION_ERROR));
				}
			} finally {
				enteringWorld.remove(objectId);
				releaseLifecycleLockIfIdle(objectId, lock);
			}
		}
	}

	private static void enterWorld(AionConnection client, int objectId, PlayerAccountData playerAccData) {
		long enterStartMs = System.currentTimeMillis();
		Account account = client.getAccount();
		if (account == null || !client.isClientConnected()) {
			return;
		}
		final Player player = PlayerService.getPlayer(objectId, account);

		if (player == null) {
			log.warn("[ENTER_WORLD] Falha ao carregar player do banco. objectId={}", objectId);
			client.sendPacket(new SM_ENTER_WORLD_CHECK(Msg.CONNECTION_ERROR));
			return;
		}
		if (!client.isClientConnected()) {
			log.info("[ENTER_WORLD] Cliente desconectou durante carregamento de {} (objectId={}); abortando entrada.", player.getName(), objectId);
			cleanupFailedEnterWorld(client, player);
			return;
		}

		if (client.setActivePlayer(player)) {
			player.setClientConnection(client);
			com.lostacademy.lostsocket.core.WebSocketServer.getInstance().bindIfSingleOrLocal(player);
			log.info("[MAC_AUDIT] Player {} has entered world with {} MAC.", player.getName(), client.getMacAddress());
			PlayerCommonData pcd = player.getCommonData();

			client.resetPingFailCount();
			pcd.setOnline(true);
			player.setClientLanguage(client.getClientLanguage());
			if (player.getFriendList() != null) {
				player.getFriendList().setStatus(Status.ONLINE, pcd);
			}
			pcd.setInEditMode(false);
			final Timestamp loginNow = new Timestamp(System.currentTimeMillis());
			ThreadPoolManager.getInstance().execute(() -> {
				synchronized (getLifecycleLock(objectId)) {
					if (player.isOnline() && !player.hasLeftWorld()) {
						PlayerDAO.onlinePlayer(player, true);
						PlayerDAO.storeLastOnlineTime(player.getObjectId(), loginNow);
					}
				}
			});

			World.getInstance().storeObject(player);
			GeoService.getInstance().onRealPlayerEnterWorld(player.getWorldId());

			if (validateFortressZone(player))
				validateVortexZone(player);

			if (TeleportService.hasCompletedTutorialIntro(player)) {
				TeleportService.ensureNormalCapitalBindPoint(player, false);
				if (TeleportService.isTutorialEntryMap(player.getWorldId())) {
					BindPointPosition capital = TeleportService.createNormalCapitalBindPoint(player.getRace());
					World.getInstance().setPosition(player, capital.getMapId(), capital.getX(), capital.getY(), capital.getZ(), capital.getHeading());
				}
			}

			player.getController().onLevelChange(PlayerDAO.getOldCharacterLevel(player.getObjectId()), player.getLevel());
			// o onLevelChange só ensina os níveis novos; skill que virou autoLearn depois (as _high do Brawler eram skillBook) nunca chegava a quem
			// já estava no nível. Antes do spawn não sai mensagem, e o SM_SKILL_LIST logo abaixo já leva as novas
			SkillLearnService.learnNewSkills(player, 1, player.getLevel());

			if (pcd.getLastOnline() != null) {
				long secondsOffline = (System.currentTimeMillis() - pcd.getLastOnline().getTime()) / 1000;
				if (secondsOffline > 10 * 60)
					pcd.resetSalvationPoints();

				updateEnergyOfRepose(player, secondsOffline);

				if (secondsOffline > 5 * 60)
					pcd.setDp(0);
			}

			StigmaService.onPlayerLogin(player);
			player.getEquipment().validateEquippedItemsOnLogin();
			InstanceService.onPlayerLogin(player);

			// 1. SM_ENTER_WORLD_CHECK (0x0133)
			client.sendPacket(new SM_ENTER_WORLD_CHECK(player.getObjectId()));

			// 2. Skills: pacote unico com todas as skills aprendidas
			client.sendPacket(new SM_SKILL_LIST(player.getSkillList().getAllSkills()));
			EnchantSynergyService.onEnterWorld(player); // S 0x173, nível da sinergia de encantamento (oficial: logo depois das skills)
			// conquistas e passe: S_CLEAR_ACHIEVEMENT_EVENT, S_CREATE_ACHIEVEMENT_EVENT e S_BATTLEPASS_LIST, logo depois das skills como na entrada
			// oficial (aionlook.pcapng: 0x116, 0x112 ... 0x117). O servico existia mas nunca era chamado; sem esse estado o cliente manda o C 0x112
			// no mapa pronto e so troca de cena 12 s depois (suspeita da tela preta do Aion Look, em teste em 01/10)
			BattlePassService.getInstance().onEnterWorld(player);

			// 3. Cooldowns
			if (player.getSkillCoolDowns() != null && !player.getSkillCoolDowns().isEmpty()) {
				SM_SKILL_COOLDOWN.sendActiveCooldowns(player);
			} else {
				client.sendPacket(new SM_SKILL_COOLDOWN(player, Collections.emptyMap(), false));
			}
			if (player.getItemCoolDowns() != null) {
				client.sendPacket(new SM_ITEM_COOLDOWN(player.getItemCoolDowns()));
			} else {
				client.sendPacket(new SM_ITEM_COOLDOWN(Collections.emptyMap()));
			}

			// 4. Titulo ativo e colecao adquirida (Action 1 seguida da Action 0 no wire oficial)
			client.sendPacket(SM_TITLE_INFO.selfTitle(pcd.getTitleId(), pcd.getBonusTitleId()));
			client.sendPacket(new SM_TITLE_INFO(player));

			// 5. Animacoes / Motions
			client.sendPacket(new SM_MOTION(player.getMotions().getMotions().values()));

			// 5.1 Classic 5.0 Warmup Sequence (from official Wireshark PCAP)
			client.sendPacket(new SM_CHALLENGE_GUIDE_TABS());
			PlayerWardrobeService.getInstance().onEnterWorld(player); // S 0x122, logo antes do 0x138 como na captura
			int activeRankingBadgeId = com.aionemu.gameserver.services.ranking.RankingService.getInstance().getActiveBadgeId(player.getObjectId());
			client.sendPacket(new SM_RANKING_BADGE(activeRankingBadgeId, player.getPlayerSettings().isRankingBadgeShown()));
			client.sendPacket(com.aionemu.gameserver.services.ranking.RankingService.getInstance().buildBadgeListPacket(player.getObjectId()));
			StorybookService.onEnterWorld(player); // S 0x14C e 0x14D
			MorosService.onEnterWorld(player); // S 0x169, logo depois do 0x14D como na captura
			com.aionemu.gameserver.services.LoginEventService.getInstance().onEnterWorld(player); // S 0x01AA (S_LOGIN_EVENT_INFO)
			com.lostacademy.lostsocket.secure.SecureAreaService.getInstance().onEnterWorld(player); // S 0x16B (SM_ALTER_INFO)
			SlayerService.getInstance().onEnterWorld(player); // S 0x0053 (SM_CONQUEROR_PROTECTOR / Slayer rank)
			PlayerWardrobeService.getInstance().onEnterWorldHairstyle(player); // S 0x177, lista de cabelo do Wardrobe
			client.sendPacket(new SM_AVATAR_PRESENCE_INIT(player.getObjectId()));
			client.sendPacket(new SM_AVATAR_PRESENCE_SYNC(player.getObjectId()));
			com.aionemu.gameserver.services.SkillSkinService.getInstance().sendAllSkins(player);

			// 6. Tutorial Hint (MANDATORIO para o cliente Classic 5.0 fechar carregamento e enviar CM_LEVEL_READY)
			client.sendPacket(new SM_TUTORIAL_HINT());
			client.sendPacket(new SM_TUTORIAL_GUIDE_STATE());

			// 7. UI Settings & Shortcuts
			byte[] uiSettings = player.getPlayerSettings().getUiSettings();
			byte[] shortcuts = player.getPlayerSettings().getShortcuts();
			if (uiSettings != null) {
				client.sendPacket(new SM_UI_SETTINGS(uiSettings, 0));
			}
			if (shortcuts != null) {
				client.sendPacket(new SM_UI_SETTINGS(shortcuts, 1));
			}
			client.sendPacket(new SM_TUTORIAL_LOAD_COMPLETED());

			// 8. Inventario: equipados primeiro (isFirst=true), nao-equipados em blocos de 10 (isFirst=false), terminador vazio, status, estigmas
			sendItemInfos(client, player);

			// 9. SM_LOAD_EQUIPMENT_CHANGE
			PacketSendUtility.sendPacket(player, new SM_LOAD_EQUIPMENT_CHANGE(player));

			// Reenvio de cooldowns apos carregar atalhos da UI e itens do inventario para atualizar icones visuais
			if (player.getItemCoolDowns() != null && !player.getItemCoolDowns().isEmpty()) {
				client.sendPacket(new SM_ITEM_COOLDOWN(player.getItemCoolDowns()));
			}
			if (player.getSkillCoolDowns() != null && !player.getSkillCoolDowns().isEmpty()) {
				SM_SKILL_COOLDOWN.sendActiveCooldowns(player);
			}

			playerLoggedIn(player);

			// 9.1 Channel & Bind Point
			client.sendPacket(new SM_CHANNEL_INFO(player.getPosition()));
			TeleportService.sendObeliskBindPoint(player);
			client.sendPacket(new SM_PLAYER_OBJECT_ID_ECHO(player.getObjectId()));

			// 11. World & Time & Warehouse
			player.setState(CreatureState.ACTIVE);
			client.sendPacket(new SM_PLAYER_SPAWN(player));
			client.sendPacket(new SM_GAME_TIME());
			LegionApplicantService.getInstance().onEnterWorld(player); // S 0x151
			sendWarehouseItemInfos(client, player);

			// 12. Tax Info, Dungeon Cooltimes, Abyss Rank, Status Info
			client.sendPacket(new SM_PRICES());
			client.sendPacket(new SM_INSTANCE_INFO((byte) 2, player));
			client.sendPacket(new SM_ABYSS_RANK(player));
			client.sendPacket(new SM_RENDER_GRAPHIC_INIT());
			client.sendPacket(new SM_STATS_INFO(player));
			CombatTalentRewardService.sendProgress(player);
			QunaService.onEnterWorld(player); // S 0x11B com o saldo da conta; o oficial não manda no login (lê do STS)

			// 13. Quests: listas primeiro e depois o ADD das que entram agora, na ordem da captura subida-1-60 (908.42 s: listas;
			// 911.67 s: S_QUEST ADD 20153). Classic 5.0: auto-completa apenas Ascend (1010/2010) antes das listas.
			int ascendQuestId = player.getRace() == com.aionemu.gameserver.model.Race.ELYOS ? 1010 : 2010;
			var initialQuests = player.getQuestStateList().getAllQuestState();
			boolean newCharacter = initialQuests.isEmpty()
				|| (initialQuests.size() == 1 && player.getQuestStateList().hasQuest(ascendQuestId));
			com.aionemu.gameserver.services.ClassChangeService.ensureClassic50AscensionCompleted(player, false);
			QuestEngine.getInstance().sendCompletedQuests(player);
			client.sendPacket(new SM_QUEST_LIST(player.getQuestStateList().getUncompletedQuests()));
			QuestEngine.getInstance().onLevelChanged(player, !newCharacter);


			// 14. Equipe & Servicos sociais
			PlayerAllianceService.onPlayerLogin(player);
			PlayerGroupService.onPlayerLogin(player);
			PetService.getInstance().onPlayerLogin(player);
			MailService.onPlayerLogin(player);
			BrokerService.getInstance().onPlayerLogin(player);
			GlobalTradeService.getInstance().onPlayerLogin(player);
			WeaponFusionSplitService.onPlayerLogin(player);

			// 15. Macro list
			sendMacroList(client, player);

			// 16. S_CUR_STATUS (1) - status carregando no 5.0
			client.sendPacket(new SM_FRIEND_STATUS(1));
			if (player.isLegionMember()) {
				LegionService.getInstance().onLogin(player);
			}

			// 17. Receitas & Stats
			client.sendPacket(new SM_RECIPE_LIST(player.getRecipeList().getRecipeList()));
			// S_BUDDY_LIST sem pedido, logo depois das receitas, como na entrada oficial (aionlook.pcapng: S 0x83 depois do S 0xD0/0xA4). O emulador
			// nao mandava; o cliente entao nunca seguia com o C 0xB8 (bloqueados) e o C 0x86 (chat). Suspeita, em teste em 01/10: a tela preta do
			// Aion Look (o cliente so troca de cena ~12 s depois do mapa pronto)
			client.sendPacket(new SM_FRIEND_LIST());
			com.aionemu.gameserver.services.craft.SielAnvilService.sendProgress(player);
			player.getLifeStats().updateCurrentStats();

			// 18. Tarefas de expiracao
			for (StorageType st : StorageType.values()) {
				IStorage storage = player.getStorage(st.getId());
				if (storage == null)
					continue;
				for (Item item : storage.getItemsWithKinah()) {
					if (item != null && item.getExpireTime() > 0)
						ExpireTimerTask.getInstance().registerExpirable(item, player);
				}
			}
			if (player.getEquipment() != null) {
				for (Item item : player.getEquipment().getEquippedItems()) {
					if (item != null && item.getExpireTime() > 0)
						ExpireTimerTask.getInstance().registerExpirable(item, player);
				}
			}
			if (player.getMotions() != null) {
				for (Motion motion : player.getMotions().getMotions().values()) {
					if (motion != null && motion.getExpireTime() != 0)
						ExpireTimerTask.getInstance().registerExpirable(motion, player);
				}
			}
			if (player.getEmotions() != null) {
				for (Emotion emotion : player.getEmotions().getEmotions()) {
					if (emotion != null && emotion.getExpireTime() != 0)
						ExpireTimerTask.getInstance().registerExpirable(emotion, player);
				}
			}
			if (player.getTitleList() != null) {
				for (Title title : player.getTitleList().getTitles()) {
					if (title != null && title.getExpireTime() != 0)
						ExpireTimerTask.getInstance().registerExpirable(title, player);
				}
			}

			player.getController().addTask(TaskId.PLAYER_UPDATE,
				ThreadPoolManager.getInstance().scheduleAtFixedRate(new GeneralUpdateTask(player.getObjectId()),
					PeriodicSaveConfig.PLAYER_GENERAL * 1000L, PeriodicSaveConfig.PLAYER_GENERAL * 1000L));
			player.getController().addTask(TaskId.INVENTORY_UPDATE,
				ThreadPoolManager.getInstance().scheduleAtFixedRate(new ItemUpdateTask(player.getObjectId()),
					PeriodicSaveConfig.PLAYER_ITEMS * 1000L, PeriodicSaveConfig.PLAYER_ITEMS * 1000L));

			// 19. Chat & Seguranca
			client.sendPacket(new SM_CHAT_ACCUSE(player));
			client.sendPacket(new SM_SPAM_FILTER_FLAG(player));
			client.sendPacket(new SM_CHANNEL_CHATTING_BLACKLIST_SETTING());
			client.sendPacket(new SM_CHANNEL_CHATTING_PERMISSION()); // logo depois do 0x12C, como no oficial; sem ela o cliente nao entra no chat
			log.info("[ENTER_WORLD] Entrada no mundo concluida para {} em {}ms", player.getName(),
				System.currentTimeMillis() - enterStartMs);
		} else {
			log.warn("[ENTER_WORLD] Falha ao ativar player. objectId={}, player={}, setActivePlayer_ok={}",
				objectId, player, player != null);
			if (player != null) {
				client.setActivePlayer(null);
			}
			client.sendPacket(new SM_ENTER_WORLD_CHECK(Msg.CONNECTION_ERROR));
		}
	}

	private static void cleanupFailedEnterWorld(AionConnection client, Player player) {
		if (player != null) {
			try {
				ExpireTimerTask.getInstance().unregisterExpirables(player);
			} catch (Throwable ignored) {
			}
			try {
				if (player.getController() != null) {
					player.getController().delete();
				}
			} catch (Throwable t) {
				log.error("Failed to delete player controller after enter world error", t);
			}
			try {
				if (player.getCommonData() != null) {
					player.getCommonData().setOnline(false);
				}
				if (player.getInventory() != null) {
					player.getInventory().setOwner(null);
				}
				if (player.getWarehouse() != null) {
					player.getWarehouse().setOwner(null);
				}
				if (player.getAccount() != null && player.getAccount().getAccountWarehouse() != null) {
					player.getAccount().getAccountWarehouse().setOwner(null);
				}
				PlayerDAO.onlinePlayer(player, false);
			} catch (Throwable t) {
				log.error("Failed to cleanup player after enter world error", t);
			}
			player.setClientConnection(null);
		}
		if (client != null) {
			client.setActivePlayer(null);
		}
	}

	private static void sendWarehouseItemInfos(AionConnection client, Player player) {
		WarehouseService.sendWarehouseInfo(player, true);
		for (int i = StorageType.PET_BAG_MIN - 2; i <= StorageType.PET_BAG_MAX; i++) {
			IStorage storage = player.getStorage(i);
			if (storage == null || storage.getItemsWithKinah().isEmpty()) {
				client.sendPacket(new SM_WAREHOUSE_INFO(null, i, 0, true, player));
				continue;
			}
			List<Item> items = storage.getItemsWithKinah();
			SM_WAREHOUSE_INFO.split(items, i, 0, player).forEach(client::sendPacket);
			client.sendPacket(new SM_WAREHOUSE_INFO(null, i, 0, false, player));
		}
		// 5.0 Classic: Inicializa a janela de estigmas (Storage 58) e o slot de síntese/enchant (Storage 59)
		List<Item> stigmaItems = player.getEquipment().getEquippedItemsAllStigma();
		SM_WAREHOUSE_INFO.split(stigmaItems, StorageType.STIGMA.getId(), 0, player).forEach(client::sendPacket);
		client.sendPacket(new SM_WAREHOUSE_INFO(null, StorageType.STIGMA_ENCHANT.getId(), 0, true, player));
	}

	private static void sendItemInfos(AionConnection client, Player player) {
		int questExpands = player.getQuestExpands();
		int npcExpands = player.getNpcExpands();
		player.getInventory().setLimit(StorageType.CUBE.getLimit() + (questExpands + npcExpands) * 9);
		player.getWarehouse().setLimit(StorageType.REGULAR_WAREHOUSE.getLimit() + player.getWarehouseExpansions() * 8);
		Storage inventory = player.getInventory();
		final int CHUNK_SIZE_EQUIP = 4;
		final int CHUNK_SIZE_INVEN = 8;
		boolean isFirstPacket = true;

		List<Item> equipedItems = player.getEquipment().getEquippedItems();
		int equipedSize = equipedItems.size();
		for (int index = 0; index < equipedSize; index += CHUNK_SIZE_EQUIP) {
			int end = Math.min(index + CHUNK_SIZE_EQUIP, equipedSize);
			client.sendPacket(new SM_INVENTORY_INFO(isFirstPacket, equipedItems.subList(index, end), npcExpands,
				questExpands, player));
			isFirstPacket = false;
		}

		List<Item> unequipedItems = inventory.getItemsWithKinah();
		int unequipedSize = unequipedItems.size();
		for (int index = 0; index < unequipedSize; index += CHUNK_SIZE_INVEN) {
			int end = Math.min(index + CHUNK_SIZE_INVEN, unequipedSize);
			client.sendPacket(new SM_INVENTORY_INFO(isFirstPacket, unequipedItems.subList(index, end), npcExpands,
				questExpands, player));
			isFirstPacket = false;
		}

		if (isFirstPacket) {
			client.sendPacket(new SM_INVENTORY_INFO(true, Collections.emptyList(), npcExpands, questExpands, player));
		}

		client.sendPacket(new SM_INVENTORY_INFO());
		// pontos de Sanctification de cada item carregável, logo depois do inventário (oficial: S 0x1D de 11 b, também com 0 pontos)
		ItemChargeService.sendChargePoints(player);
		client.sendPacket(SM_CUBE_UPDATE.stigmaSlots(player.getCommonData().getAdvencedStigmaSlotSize()));
	}

	private static void sendMacroList(AionConnection client, Player player) {
		SplitList<Macros.Macro> macroSplitList = new DynamicServerPacketBodySplitList<>(player.getMacros().getAll(), true, SM_MACRO_LIST.STATIC_BODY_SIZE,
			SM_MACRO_LIST.DYNAMIC_BODY_PART_SIZE_CALCULATOR);
		macroSplitList.forEach(part -> PacketSendUtility.sendPacket(player, new SM_MACRO_LIST(player.getObjectId(), part, part.isFirst())));
	}

	private static void playerLoggedIn(Player player) {
		AionConnection con = player.getClientConnection();
		String accountName = (con != null && con.getAccount() != null) ? con.getAccount().getName() : "unknown";
		log.info("Player Logged In: {} Account: {}", player.getName(), accountName);
		if (player.getCommonData() != null) {
			player.getCommonData().setOnline(true);
		}
	}

	@SuppressWarnings("lossy-conversions")
	private static void updateEnergyOfRepose(Player player, long secondsOffline) {
		player.getCommonData().updateMaxRepose();
		if (player.getCommonData().isReadyForReposeEnergy() && secondsOffline > 4 * 3600) {
			double hours = secondsOffline / 3600d;
			long addReposeEnergy = Math.round((hours / 48) * player.getCommonData().getMaxReposeEnergy());
			player.getCommonData().addReposeEnergy(addReposeEnergy);
		}
	}

	private static boolean validateFortressZone(Player player) {
		FortressLocation fortress = SiegeService.getInstance().findFortress(player.getWorldId(), player.getX(), player.getY(), player.getZ());
		if (fortress != null && fortress.isVulnerable() && fortress.isEnemy(player)) {
			long lastOnlineMillis = player.getCommonData().getLastOnline() == null ? 0 : player.getCommonData().getLastOnline().getTime();
			if (lastOnlineMillis < SiegeService.getInstance().getSiege(fortress).getStartTime()) {
				BindPointPosition bind = TeleportService.resolveEffectiveBindPoint(player);
				if (bind != null) {
					World.getInstance().setPosition(player, bind.getMapId(), bind.getX(), bind.getY(), bind.getZ(), bind.getHeading());
				} else {
					PlayerInitialData.LocationData start = DataManager.PLAYER_INITIAL_DATA.getSpawnLocation(player.getRace());
					World.getInstance().setPosition(player, start.getMapId(), start.getX(), start.getY(), start.getZ(), start.getHeading());
				}
				return false;
			}
		}
		return true;
	}

	private static void validateVortexZone(Player player) {
		VortexLocation loc = VortexService.getInstance().getLocationByWorld(player.getWorldId());
		if (loc != null && player.getRace().equals(loc.getInvadersRace())) {
			if (loc.isInsideLocation(player) && loc.isActive() && loc.getVortexController().getPassedPlayers().containsKey(player.getObjectId()))
				return;

			int mapId = loc.getHomeWorldId();
			float x = loc.getHomePoint().getX();
			float y = loc.getHomePoint().getY();
			float z = loc.getHomePoint().getZ();
			byte h = loc.getHomePoint().getHeading();
			World.getInstance().setPosition(player, mapId, x, y, z, h);
		}
	}
}

class GeneralUpdateTask implements Runnable {

	private static final Logger log = LoggerFactory.getLogger(GeneralUpdateTask.class);
	private final int playerId;

	GeneralUpdateTask(int playerId) {
		this.playerId = playerId;
	}

	@Override
	public void run() {
		Player player = World.getInstance().getPlayer(playerId);
		if (player != null) {
			try {
				if (player.isDirty(Player.DirtyFlag.ABYSS_RANK)) {
					player.clearDirty(Player.DirtyFlag.ABYSS_RANK);
					AbyssRankDAO.storeAbyssRank(player);
				}
				if (player.isDirty(Player.DirtyFlag.SKILLS)) {
					player.clearDirty(Player.DirtyFlag.SKILLS);
					PlayerSkillListDAO.storeSkills(player);
				}
				if (player.isDirty(Player.DirtyFlag.QUESTS)) {
					player.clearDirty(Player.DirtyFlag.QUESTS);
					PlayerQuestListDAO.store(player);
				}
				PlayerDAO.storePlayer(player);
			} catch (Exception ex) {
				log.error("Exception during periodic saving of player " + player.getName(), ex);
			}
		}
	}
}

class ItemUpdateTask implements Runnable {

	private static final Logger log = LoggerFactory.getLogger(ItemUpdateTask.class);
	private final int playerId;

	ItemUpdateTask(int playerId) {
		this.playerId = playerId;
	}

	@Override
	public void run() {
		Player player = World.getInstance().getPlayer(playerId);
		if (player != null && player.isDirty(Player.DirtyFlag.INVENTORY)) {
			try {
				player.clearDirty(Player.DirtyFlag.INVENTORY);
				InventoryDAO.store(player);
				ItemStoneListDAO.save(player);
			} catch (Exception ex) {
				log.error("Exception during periodic saving of player items " + player.getName(), ex);
			}
		}
	}
}
