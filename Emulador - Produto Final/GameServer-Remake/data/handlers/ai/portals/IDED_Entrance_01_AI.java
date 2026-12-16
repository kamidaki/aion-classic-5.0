package ai.portals;

import static com.aionemu.gameserver.model.DialogAction.FINISH_DIALOG;
import static com.aionemu.gameserver.model.DialogAction.NULL;
import static com.aionemu.gameserver.model.DialogAction.SETPRO1;

import com.aionemu.gameserver.ai.AIName;
import com.aionemu.gameserver.configs.administration.AdminConfig;
import com.aionemu.gameserver.dataholders.DataManager;
import com.aionemu.gameserver.model.gameobjects.Npc;
import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.model.templates.portal.PortalPath;
import com.aionemu.gameserver.network.aion.serverpackets.SM_DIALOG_WINDOW;
import com.aionemu.gameserver.services.teleport.PortalService;
import com.aionemu.gameserver.utils.PacketSendUtility;

/**
 * AI oficial do portal Rift 803571 (IDED_Entrance_01) para a Arena of Fate (330040000 / IDEvent_damage_01).
 * Espelha as páginas de {@code IDED_Entrance_01.html} do cliente AION Classic 5.0:
 * <ul>
 *   <li>{@code 1011} ({@code select1}): página inicial com opção {@code SETPRO1 (10000)} para entrar.</li>
 *   <li>{@code 1693} ({@code select3}): erro de entrada em grupo/aliança (instância estritamente solo).</li>
 *   <li>{@code 1352} ({@code select2}): erro de nível mínimo (Lv 60+) ou entradas/recarga esgotadas.</li>
 * </ul>
 *
 * @author Lost Academy Group
 */
@AIName("ided_entrance")
public class IDED_Entrance_01_AI extends PortalDialogAI {

	private static final int ARENA_OF_FATE_WORLD_ID = 330040000;
	private static final int MIN_ENTRY_LEVEL = 60;
	private static final int DIALOG_START = 1011;
	private static final int DIALOG_ERR_LEVEL_OR_COOLTIME = 1352;
	private static final int DIALOG_ERR_IN_TEAM = 1693;

	public IDED_Entrance_01_AI(Npc owner) {
		super(owner);
	}

	@Override
	protected void handleDialogStart(Player player) {
		PacketSendUtility.sendPacket(player, new SM_DIALOG_WINDOW(getObjectId(), DIALOG_START));
	}

	@Override
	public boolean onDialogSelect(Player player, int dialogActionId, int questId, int extendedRewardIndex) {
		if (dialogActionId == NULL || dialogActionId == 0 || dialogActionId == FINISH_DIALOG) {
			PacketSendUtility.sendPacket(player, new SM_DIALOG_WINDOW(getObjectId(), 0));
			return true;
		}
		if (questId == 0 && dialogActionId == SETPRO1) {
			if (!AdminConfig.canBypassEntryRequirements(player)) {
				if (player.isInTeam()) {
					PacketSendUtility.sendPacket(player, new SM_DIALOG_WINDOW(getObjectId(), DIALOG_ERR_IN_TEAM));
					return true;
				}
				var cooltime = DataManager.INSTANCE_COOLTIME_DATA.getInstanceCooltimeByWorldId(ARENA_OF_FATE_WORLD_ID);
				int minLvl = MIN_ENTRY_LEVEL;
				int maxLvl = 0;
				if (cooltime != null) {
					int cfgMin = player.getRace() == com.aionemu.gameserver.model.Race.ELYOS ? cooltime.getEnterMinLevelLight() : cooltime.getEnterMinLevelDark();
					if (cfgMin > minLvl) {
						minLvl = cfgMin;
					}
					maxLvl = player.getRace() == com.aionemu.gameserver.model.Race.ELYOS ? cooltime.getEnterMaxLevelLight() : cooltime.getEnterMaxLevelDark();
				}
				if (player.getLevel() < minLvl || (maxLvl > 0 && player.getLevel() > maxLvl)
					|| player.getPortalCooldownList().isPortalUseDisabled(ARENA_OF_FATE_WORLD_ID)) {
					PacketSendUtility.sendPacket(player, new SM_DIALOG_WINDOW(getObjectId(), DIALOG_ERR_LEVEL_OR_COOLTIME));
					return true;
				}
			}
			PortalPath portalPath = DataManager.PORTAL2_DATA.getPortalDialogPath(getNpcId(), dialogActionId, player);
			if (portalPath != null) {
				PortalService.port(portalPath, player, getOwner());
			} else {
				PacketSendUtility.sendPacket(player, new SM_DIALOG_WINDOW(getObjectId(), 0));
			}
			return true;
		}
		return super.onDialogSelect(player, dialogActionId, questId, extendedRewardIndex);
	}
}
