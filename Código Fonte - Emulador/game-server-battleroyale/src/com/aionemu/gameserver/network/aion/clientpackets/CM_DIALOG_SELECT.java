package com.aionemu.gameserver.network.aion.clientpackets;

import static com.aionemu.gameserver.model.DialogAction.*;

import java.util.Set;

import org.slf4j.LoggerFactory;

import com.aionemu.gameserver.configs.administration.AdminConfig;
import com.aionemu.gameserver.configs.main.CustomConfig;
import com.aionemu.gameserver.dataholders.DataManager;
import com.aionemu.gameserver.model.gameobjects.Creature;
import com.aionemu.gameserver.model.gameobjects.Npc;
import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.network.aion.AionClientPacket;
import com.aionemu.gameserver.network.aion.AionConnection.State;
import com.aionemu.gameserver.services.ClassChangeService;
import com.aionemu.gameserver.services.DialogService;
import com.aionemu.gameserver.utils.PacketSendUtility;
import com.aionemu.gameserver.utils.audit.AuditLogger;

/**
 * @author Lost Academy Team & Durak
 */
public class CM_DIALOG_SELECT extends AionClientPacket {

	/**
	 * Target object id that client wants to TALK WITH or 0 if wants to unselect
	 */
	private int targetObjectId;
	private int dialogActionId;
	private int extendedRewardIndex;
	private int lastPage;
	private int questId;
	@SuppressWarnings("unused")
	private int unk;

	public CM_DIALOG_SELECT(int opcode, Set<State> validStates) {
		super(opcode, validStates);
	}

	@Override
	protected void readImpl() {
		targetObjectId = readD();
		dialogActionId = readUH();
		extendedRewardIndex = readUH();
		lastPage = readUH();
		questId = readD();
		unk = readUH(); // unk 4.7
	}

	@Override
	protected void runImpl() {
		Player player = getConnection().getActivePlayer();
		if (player.isProtectionActive())
			player.getController().stopProtectionActiveTask();

		if (player.isTrading())
			return;

		String dialogActionName = nameOf(dialogActionId);
		if (player.hasAccess(AdminConfig.DIALOG_INFO)) {
			PacketSendUtility.sendMessage(player, "Quest ID: " + questId + ", Dialog Action: " + dialogActionName + " (ID: " + dialogActionId + ")");
		}
		if (dialogActionName == null) {
			LoggerFactory.getLogger(CM_DIALOG_SELECT.class)
				.warn("Received unknown dialog action id " + dialogActionId + " (quest " + questId + ") from " + player);
			return;
		}

		if (targetObjectId == 0 || targetObjectId == player.getObjectId()) {
			if (questId == 1010 || questId == 2010 || (CustomConfig.ENABLE_SIMPLE_2NDCLASS && (questId == 1006 || questId == 2008)))
				ClassChangeService.changeClassToSelection(player, dialogActionId);
			return;
		}

		if (player.getKnownList().getObject(targetObjectId) instanceof Creature target) {
			if (target instanceof Npc npc) {
				boolean isFunctionDialog = DataManager.NPC_DATA.isFunctionDialog(dialogActionId);
				if (isFunctionDialog && !npc.getObjectTemplate().supportsAction(dialogActionId)) {
					AuditLogger.log(player, "tried to use unsupported dialog action " + dialogActionName + " on " + npc);
					return;
				}
				if ((isFunctionDialog || dialogActionId < SELECT1) && !DialogService.isInteractionAllowed(player, npc)) {
					AuditLogger.log(player, "tried to illegally use dialog action " + dialogActionName + " on " + npc);
					return;
				}
			}
			target.getController().onDialogSelect(dialogActionId, lastPage, player, questId, extendedRewardIndex);
		}
	}
}
