package com.aionemu.gameserver.services.player;

import java.sql.Timestamp;
import java.util.concurrent.Future;

import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

import com.aionemu.gameserver.world.geo.GeoService;
import com.aionemu.gameserver.configs.main.AutoGroupConfig;
import com.aionemu.gameserver.dao.*;
import com.aionemu.gameserver.dataholders.DataManager;
import com.aionemu.gameserver.dataholders.PlayerInitialData.LocationData;
import com.aionemu.gameserver.model.TaskId;
import com.aionemu.gameserver.model.gameobjects.Summon;
import com.aionemu.gameserver.model.gameobjects.player.BindPointPosition;
import com.aionemu.gameserver.model.gameobjects.player.FriendList;
import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.model.gameobjects.player.PlayerCommonData;
import com.aionemu.gameserver.model.summons.UnsummonType;
import com.aionemu.gameserver.model.team.alliance.PlayerAllianceService;
import com.aionemu.gameserver.model.team.group.PlayerGroupService;
import com.aionemu.gameserver.model.templates.item.actions.DecomposeAction;
import com.aionemu.gameserver.network.aion.AionConnection;
import com.aionemu.gameserver.network.aion.clientpackets.CM_QUIT;
import com.aionemu.gameserver.network.chatserver.ChatServer;
import com.aionemu.gameserver.questEngine.QuestEngine;
import com.aionemu.gameserver.questEngine.model.QuestEnv;
import com.aionemu.gameserver.services.*;
import com.aionemu.gameserver.services.RecallService.CancelReason;
import com.aionemu.gameserver.services.findgroup.FindGroupService;
import com.aionemu.gameserver.services.instance.InstanceService;
import com.aionemu.gameserver.services.item.EnchantSynergyService;
import com.aionemu.gameserver.services.item.ItemSkillService;
import com.aionemu.gameserver.services.summons.SummonsService;
import com.aionemu.gameserver.taskmanager.tasks.ExpireTimerTask;
import com.aionemu.gameserver.taskmanager.tasks.PlayerMoveTaskManager;
import com.aionemu.gameserver.utils.ThreadPoolManager;
import com.aionemu.gameserver.utils.audit.GMService;
import com.aionemu.gameserver.world.World;
import com.aionemu.gameserver.world.WorldPosition;

/**
 * Thread-safe, idempotent, null-safe player logout & world-teardown service.
 * Serialized per {@code objectId} with {@link PlayerEnterWorldService} so mid-login crashes
 * or concurrent {@code CM_QUIT} / {@code onDisconnect} / shutdown calls can never race or run twice.
 *
 * @author Lost Academy Team & Durak
 */
public class PlayerLeaveWorldService {

	private static final Logger log = LoggerFactory.getLogger(PlayerLeaveWorldService.class);

	private static void safeRun(Player player, String step, Runnable action) {
		try {
			action.run();
		} catch (Throwable t) {
			log.error("Error in leaveWorld step [{}] for {}", step, player != null ? player.getName() : "null", t);
		}
	}

	/**
	 * Called when a player loses client connection, e.g. process crash or network drop.
	 * Must only be called from {@link AionConnection#onDisconnect()}.
	 */
	public static void leaveWorldDelayed(Player player, long delayInMillis) {
		if (player == null || player.hasLeftWorld()) {
			return;
		}
		long safeDelay = Math.max(0L, delayInMillis);
		Future<?> leaveWorldTask = ThreadPoolManager.getInstance().schedule(() -> leaveWorld(player), safeDelay);
		if (player.getController() != null) {
			player.getController().addTask(TaskId.DESPAWN, leaveWorldTask);
		}
	}

	/**
	 * Saves a player and removes them from the world exactly once.
	 * Called from {@link CM_QUIT}, {@link #leaveWorldDelayed(Player, long)}, or {@link AionConnection#onServerClose()}.
	 */
	public static void leaveWorld(Player player) {
		if (player == null) {
			return;
		}

		final int objectId = player.getObjectId();
		final Object lifecycleLock = PlayerEnterWorldService.getLifecycleLock(objectId);
		synchronized (lifecycleLock) {
			if (!player.markLeaveWorldStarted()) {
				return; // Idempotent guard: already executed or in progress for this session
			}

			if (player.getController() != null) {
				safeRun(player, "cancelDespawnTask", () -> player.getController().cancelTask(TaskId.DESPAWN));
			}

			final AionConnection con = player.getClientConnection();
			player.setClientConnection(null); // semi-offline: PacketSendUtility stops transmitting

			final Timestamp lastOnline = new Timestamp(System.currentTimeMillis());
			final PlayerCommonData pcd = player.getCommonData();

			try {
				safeRun(player, "DpsService", () -> com.lostacademy.Dps_Meter.DpsService.sendPlayerState(player, false, false));
				safeRun(player, "ComboService", () -> com.lostacademy.lostsocket.combat.ComboService.getInstance().onPlayerLogout(player));
				safeRun(player, "BattlePassService", () -> BattlePassService.getInstance().onLeaveWorld(player));

				safeRun(player, "validatePosition", () -> {
					WorldPosition pos = player.getPosition();
					if (pos == null || pos.getMapRegion() == null) {
						log.warn(player + " had invalid position: " + pos + " so he was reset to bind point");
						BindPointPosition bp = com.aionemu.gameserver.services.teleport.TeleportService.resolveEffectiveBindPoint(player);
						if (bp != null) {
							pos = World.getInstance().createPosition(bp.getMapId(), bp.getX(), bp.getY(), bp.getZ(), bp.getHeading(), 1);
						} else if (player.getRace() != null) {
							LocationData ld = DataManager.PLAYER_INITIAL_DATA.getSpawnLocation(player.getRace());
							if (ld != null) {
								pos = World.getInstance().createPosition(ld.getMapId(), ld.getX(), ld.getY(), ld.getZ(), ld.getHeading(), 1);
							}
						}
						if (pos != null) {
							player.setPosition(pos);
						}
					}
				});

				safeRun(player, "FindGroupService", () -> FindGroupService.getInstance().onLogout(player));
				safeRun(player, "RecallService", () -> RecallService.getInstance().cancel(player, CancelReason.CANCELLED));
				if (player.getResponseRequester() != null) {
					safeRun(player, "ResponseRequester", () -> player.getResponseRequester().denyAll());
				}
				if (player.getFriendList() != null && pcd != null) {
					safeRun(player, "FriendList", () -> player.getFriendList().setStatus(FriendList.Status.OFFLINE, pcd));
				}
				safeRun(player, "BrokerService", () -> BrokerService.getInstance().removePlayerCache(player));
				safeRun(player, "ExchangeService", () -> ExchangeService.getInstance().cancelExchange(player));
				safeRun(player, "RepurchaseService", () -> RepurchaseService.getInstance().removeRepurchaseItems(player));
				if (AutoGroupConfig.AUTO_GROUP_ENABLE) {
					safeRun(player, "AutoGroupService", () -> AutoGroupService.getInstance().onLogout(player));
				}
				safeRun(player, "MultiClientingService", () -> MultiClientingService.onLeaveWorld(player));
				if (player.getPosition() != null) {
					safeRun(player, "NavigationCache", () -> GeoService.getInstance().onRealPlayerLeaveWorld(player.getWorldId()));
				}
				safeRun(player, "InstanceService", () -> InstanceService.onLogout(player));
				safeRun(player, "GMService", () -> GMService.getInstance().onPlayerLogout(player));
				safeRun(player, "KiskService", () -> KiskService.getInstance().onLogout(player));
				safeRun(player, "ItemSkillService", () -> ItemSkillService.onLogout(player));
				safeRun(player, "EnchantSynergyService", () -> EnchantSynergyService.onLogout(player));
				safeRun(player, "SielEnergyService", () -> SielEnergyService.getInstance().onLogout(player));
				safeRun(player, "MorosService", () -> MorosService.onLogout(player));
				safeRun(player, "DecomposeAction", () -> DecomposeAction.selectionClosed(player));
				safeRun(player, "PlayerMoveTaskManager", () -> PlayerMoveTaskManager.getInstance().removePlayer(player));
				safeRun(player, "CM_QUEST_TELEPORT", () -> com.aionemu.gameserver.network.aion.clientpackets.CM_QUEST_TELEPORT.onPlayerLogout(objectId));
				safeRun(player, "LegionBuffService", () -> com.aionemu.gameserver.services.LegionBuffService.getInstance().onPlayerLogout(objectId));
				safeRun(player, "LoginEventService", () -> com.aionemu.gameserver.services.LoginEventService.getInstance().onPlayerLogout(player));
				safeRun(player, "SkillSkinService", () -> com.aionemu.gameserver.services.SkillSkinService.getInstance().onLogout(objectId));
				safeRun(player, "SiegeService", () -> SiegeService.getInstance().getRvrEventPlayers().remove(player));

				safeRun(player, "ReviveAndDuel", () -> {
					if (player.isDead()) {
						if (player.isInInstance() || player.getWorldId() == 400030000) {
							PlayerReviveService.instanceRevive(player);
						} else {
							PlayerReviveService.bindRevive(player);
						}
					}
					if (DuelService.getInstance().isDueling(player)) {
						DuelService.getInstance().loseDuel(player);
					}
					if (player.getBlendingState() != null) {
						player.getBlendingState().clear();
					}
				});

				if (player.getEffectController() != null) {
					safeRun(player, "PlayerEffectsDAO", () -> {
						player.getEffectController().removeNonStorableEffectsForLogout();
						PlayerEffectsDAO.storePlayerEffects(player);
					});
				}
				safeRun(player, "ItemCooldownsDAO", () -> ItemCooldownsDAO.storeItemCooldowns(player));
				if (player.getLifeStats() != null) {
					safeRun(player, "PlayerLifeStatsDAO", () -> PlayerLifeStatsDAO.updatePlayerLifeStat(player));
				}

				safeRun(player, "PlayerGroupService", () -> PlayerGroupService.onPlayerLogout(player));
				safeRun(player, "PlayerAllianceService", () -> PlayerAllianceService.onPlayerLogout(player));
				safeRun(player, "LegionWhUpdate", () -> LegionService.getInstance().LegionWhUpdate(player));

				if (player.getEffectController() != null) {
					safeRun(player, "removeAllEffects", () -> player.getEffectController().removeAllEffects(true));
				}
				if (player.getLifeStats() != null) {
					safeRun(player, "cancelLifeStatTasks", () -> player.getLifeStats().cancelAllTasks());
				}

				Summon summon = player.getSummon();
				if (summon != null) {
					safeRun(player, "SummonsService", () -> SummonsService.release(summon, UnsummonType.LOGOUT));
				}
				safeRun(player, "PlayerCooldownsDAO", () -> PlayerCooldownsDAO.storePlayerCooldowns(player));
				safeRun(player, "CombatPowerDAO", () -> {
					int cp = com.aionemu.gameserver.services.CombatTalentService.calculateCombatPower(player);
					com.aionemu.gameserver.dao.CombatPowerDAO.storeCombatPower(objectId, cp);
				});
				if (player.getPet() != null && player.getPet().getController() != null) {
					safeRun(player, "PetDelete", () -> player.getPet().getController().delete());
				}
				if (player.getPostman() != null && player.getPostman().getController() != null) {
					safeRun(player, "PostmanDelete", () -> player.getPostman().getController().delete());
				}

				safeRun(player, "ExpireTimerTask", () -> ExpireTimerTask.getInstance().unregisterExpirables(player));
				if (player.getInteractionTask() != null) {
					safeRun(player, "InteractionTask", () -> player.getInteractionTask().abort());
				}

				safeRun(player, "QuestEngine", () -> QuestEngine.getInstance().onLogOut(new QuestEnv(null, player, 0)));
				if (player.getController() != null) {
					safeRun(player, "ControllerDelete", () -> player.getController().delete());
				}

				if (pcd != null) {
					pcd.setOnline(false);
					pcd.setLastOnline(lastOnline);
				}
				if (player.isLegionMember()) { // must be called after setOnline and setLastOnline
					safeRun(player, "LegionService", () -> LegionService.getInstance().onLogout(player));
				}
				if (pcd != null && player.getPosition() != null) {
					pcd.setX(player.getX());
					pcd.setY(player.getY());
					pcd.setZ(player.getZ());
					pcd.setHeading(player.getHeading());
				}

				safeRun(player, "ChatServer", () -> ChatServer.getInstance().sendPlayerLogout(player));

				safeRun(player, "PlayerService.storePlayer", () -> PlayerService.storePlayer(player));

				if (player.getInventory() != null) {
					player.getInventory().setOwner(null);
				}
				if (player.getWarehouse() != null) {
					player.getWarehouse().setOwner(null);
				}
				if (player.getAccount() != null && player.getAccount().getAccountWarehouse() != null) {
					player.getAccount().getAccountWarehouse().setOwner(null);
				}

				safeRun(player, "PlayerDAO.storeOldCharacterLevel", () -> PlayerDAO.storeOldCharacterLevel(objectId, player.getLevel()));
				safeRun(player, "PlayerDAO.storeLastOnlineTime", () -> PlayerDAO.storeLastOnlineTime(objectId, lastOnline));
			} finally {
				safeRun(player, "PlayerDAO.onlinePlayer(false)", () -> PlayerDAO.onlinePlayer(player, false));
				if (player.getAccount() != null) {
					safeRun(player, "AccountService.invalidateCache",
						() -> com.aionemu.gameserver.services.AccountService.invalidateCache(player.getAccount().getId()));
				}
				if (con != null && con.getActivePlayer() == player) {
					con.setActivePlayer(null);
				}
				PlayerEnterWorldService.releaseLifecycleLockIfIdle(objectId, lifecycleLock);
			}
		}
	}
}
