package ai.portals;

import java.util.List;
import java.util.Map;
import java.util.Set;
import java.util.concurrent.ConcurrentHashMap;

import com.aionemu.gameserver.ai.AIName;
import com.aionemu.gameserver.configs.main.AIConfig;
import com.aionemu.gameserver.dataholders.DataManager;
import com.aionemu.gameserver.model.ChatType;
import com.aionemu.gameserver.model.DialogAction;
import com.aionemu.gameserver.model.animations.TeleportAnimation;
import com.aionemu.gameserver.model.gameobjects.Creature;
import com.aionemu.gameserver.model.gameobjects.Npc;
import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.model.templates.npcshout.NpcShout;
import com.aionemu.gameserver.model.templates.npcshout.ShoutEventType;
import com.aionemu.gameserver.network.aion.serverpackets.SM_DIALOG_WINDOW;
import com.aionemu.gameserver.network.aion.serverpackets.SM_SYSTEM_MESSAGE;
import com.aionemu.gameserver.questEngine.QuestEngine;
import com.aionemu.gameserver.questEngine.model.QuestEnv;
import com.aionemu.gameserver.services.teleport.TeleportService;
import com.aionemu.gameserver.utils.PacketSendUtility;
import com.aionemu.gameserver.utils.PositionUtil;

import ai.GeneralNpcAI;

/**
 * AI for Gatekeeper NPCs at capital entrance maps:
 * - 730648 (Sanctum Soldier — Sanctum Gate 110030000 -> Sanctum 110010000)
 * - 730649 (Pandaemonium Guardian — Pandaemonium Entrance 120030000 -> Pandaemonium 120010000)
 *
 * Emits the official Classic 5.0 proximity shout ("A short check is performed before teleporting.",
 * STR_CHAT_LC1a_LGuard_GUIDE_02 = 465354 / STR_CHAT_DC1a_DGuard_GUIDE_02 = 465358) once on approach
 * with anti-spam range latch and per-player cooldown, and updates bind point to the normal capital
 * when teleporting the player inside.
 *
 * @author Lost Academy Group
 */
@AIName("city_gate_teleport")
public class CityGateTeleportAI extends GeneralNpcAI {

	public static final float PROXIMITY_SHOUT_RANGE = 15.0f;
	public static final long PROXIMITY_SHOUT_COOLDOWN_MS = 60_000L;
	public static final int SHOUT_SANCTUM_SOLDIER_CHECK = 465354;
	public static final int SHOUT_PANDAEMONIUM_GUARDIAN_CHECK = 465358;

	private final Map<Integer, Long> lastProximityShoutByPlayer = new ConcurrentHashMap<>();
	private final Set<Integer> playersInProximity = ConcurrentHashMap.newKeySet();

	public CityGateTeleportAI(Npc owner) {
		super(owner);
	}

	@Override
	protected void handleCreatureSee(Creature creature) {
		super.handleCreatureSee(creature);
		if (creature instanceof Player player) {
			evaluateProximityShout(player, System.currentTimeMillis());
		}
	}

	@Override
	protected void handleCreatureMoved(Creature creature) {
		super.handleCreatureMoved(creature);
		if (creature instanceof Player player) {
			evaluateProximityShout(player, System.currentTimeMillis());
		}
	}

	@Override
	protected void handleCreatureNotSee(Creature creature) {
		super.handleCreatureNotSee(creature);
		if (creature instanceof Player player) {
			playersInProximity.remove(player.getObjectId());
		}
	}

	@Override
	protected void handleDespawned() {
		playersInProximity.clear();
		lastProximityShoutByPlayer.clear();
		super.handleDespawned();
	}

	/**
	 * Evaluates proximity and anti-spam cooldown for a player approaching this gatekeeper.
	 *
	 * @return true if the shout was emitted, false if out of range, already latched inside range, or on cooldown
	 */
	public boolean evaluateProximityShout(Player player, long nowMs) {
		if (player == null || player.isDead() || !AIConfig.SHOUTS_ENABLE) {
			return false;
		}
		Npc owner = getOwner();
		if (owner == null || owner.isDead()) {
			return false;
		}
		int playerId = player.getObjectId();
		boolean inRange = PositionUtil.isInRange(owner, player, PROXIMITY_SHOUT_RANGE);
		if (!inRange) {
			playersInProximity.remove(playerId);
			return false;
		}
		// Latch prevents continuous repetition while player stays within proximity range
		if (!playersInProximity.add(playerId)) {
			return false;
		}
		Long lastTime = lastProximityShoutByPlayer.get(playerId);
		if (lastTime != null && (nowMs - lastTime) < PROXIMITY_SHOUT_COOLDOWN_MS) {
			return false;
		}
		int stringId = resolveProximityShoutStringId();
		if (stringId <= 0) {
			return false;
		}
		lastProximityShoutByPlayer.put(playerId, nowMs);
		PacketSendUtility.sendPacket(player, new SM_SYSTEM_MESSAGE(ChatType.NPC, owner, stringId));
		return true;
	}

	public int resolveProximityShoutStringId() {
		Npc owner = getOwner();
		int npcId = getNpcId();
		if (owner != null && owner.getPosition() != null && DataManager.NPC_SHOUT_DATA != null) {
			List<NpcShout> shouts = DataManager.NPC_SHOUT_DATA.getNpcShouts(owner.getPosition().getMapId(), npcId, ShoutEventType.SEE);
			if (shouts != null && !shouts.isEmpty()) {
				return shouts.get(0).getStringId();
			}
		}
		return getDefaultProximityShoutStringId(npcId);
	}

	public static int getDefaultProximityShoutStringId(int npcId) {
		if (npcId == 730648) {
			return SHOUT_SANCTUM_SOLDIER_CHECK;
		}
		if (npcId == 730649) {
			return SHOUT_PANDAEMONIUM_GUARDIAN_CHECK;
		}
		return 0;
	}

	@Override
	protected void handleDialogStart(Player player) {
		super.handleDialogStart(player);
	}

	@Override
	public boolean onDialogSelect(Player player, int dialogActionId, int questId, int extendedRewardIndex) {
		if (QuestEngine.getInstance().onDialog(new QuestEnv(getOwner(), player, questId, dialogActionId))) {
			return true;
		}

		if (dialogActionId == DialogAction.NULL || dialogActionId == 0 || dialogActionId == DialogAction.FINISH_DIALOG) {
			PacketSendUtility.sendPacket(player, new SM_DIALOG_WINDOW(getObjectId(), 0));
			return true;
		}

		if (dialogActionId == DialogAction.TELEPORT_SIMPLE || dialogActionId == DialogAction.SETPRO1) {
			if (getNpcId() == 730648) {
				// Sanctum Gate (110030000) -> Sanctum (110010000)
				PacketSendUtility.sendPacket(player, new SM_DIALOG_WINDOW(getObjectId(), 0));
				TeleportService.ensureNormalCapitalBindPoint(player, true);
				TeleportService.teleportTo(player, 110010000, 1313.25f, 1512.011f, 568.107f, (byte) 58, TeleportAnimation.FADE_OUT_BEAM);
				return true;
			} else if (getNpcId() == 730649) {
				// Pandaemonium Entrance (120030000) -> Pandaemonium (120010000)
				PacketSendUtility.sendPacket(player, new SM_DIALOG_WINDOW(getObjectId(), 0));
				TeleportService.ensureNormalCapitalBindPoint(player, true);
				TeleportService.teleportTo(player, 120010000, 1657.5f, 1398.7f, 194.7f, (byte) 0, TeleportAnimation.FADE_OUT_BEAM);
				return true;
			}
		}

		return super.onDialogSelect(player, dialogActionId, questId, extendedRewardIndex);
	}
}
