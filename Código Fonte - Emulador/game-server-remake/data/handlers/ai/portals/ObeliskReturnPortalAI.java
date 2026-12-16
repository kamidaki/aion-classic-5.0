package ai.portals;

import com.aionemu.gameserver.ai.AIName;
import com.aionemu.gameserver.model.DialogAction;
import com.aionemu.gameserver.model.gameobjects.Npc;
import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.network.aion.serverpackets.SM_DIALOG_WINDOW;
import com.aionemu.gameserver.questEngine.QuestEngine;
import com.aionemu.gameserver.questEngine.model.QuestEnv;
import com.aionemu.gameserver.services.teleport.TeleportService;
import com.aionemu.gameserver.utils.PacketSendUtility;

import ai.GeneralNpcAI;

/**
 * Exit Abyss Rift portals (Apheta Beluslan 800861/800862, Laphsaran 801161/801166)
 * whose official Classic 5.0 client dialogs offer "Teleport to the registered Obelisk."
 * via {@code HACTION_SETPRO1} (10000).
 *
 * @author Lost Academy Group
 */
@AIName("obelisk_return_portal")
public class ObeliskReturnPortalAI extends GeneralNpcAI {

	public ObeliskReturnPortalAI(Npc owner) {
		super(owner);
	}

	@Override
	public boolean onDialogSelect(Player player, int dialogActionId, int questId, int extendedRewardIndex) {
		if (questId > 0 && QuestEngine.getInstance().onDialog(new QuestEnv(getOwner(), player, questId, dialogActionId))) {
			return true;
		}
		if (dialogActionId == DialogAction.SETPRO1 || dialogActionId == DialogAction.TELEPORT_SIMPLE) {
			PacketSendUtility.sendPacket(player, new SM_DIALOG_WINDOW(getObjectId(), 0));
			TeleportService.moveToBindLocation(player);
			return true;
		}
		if (dialogActionId == DialogAction.NULL || dialogActionId == 0 || dialogActionId == DialogAction.FINISH_DIALOG) {
			PacketSendUtility.sendPacket(player, new SM_DIALOG_WINDOW(getObjectId(), 0));
			return true;
		}
		return super.onDialogSelect(player, dialogActionId, questId, extendedRewardIndex);
	}
}
