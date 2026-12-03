package com.aionemu.gameserver.model.templates.item.actions;

import javax.xml.bind.annotation.XmlAccessType;
import javax.xml.bind.annotation.XmlAccessorType;
import javax.xml.bind.annotation.XmlAttribute;
import javax.xml.bind.annotation.XmlType;

import com.aionemu.gameserver.controllers.observer.ItemUseObserver;
import com.aionemu.gameserver.dataholders.DataManager;
import com.aionemu.gameserver.model.TaskId;
import com.aionemu.gameserver.model.gameobjects.Item;
import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.model.templates.item.ReturnLocList;
import com.aionemu.gameserver.network.aion.serverpackets.SM_ITEM_USAGE_ANIMATION;
import com.aionemu.gameserver.network.aion.serverpackets.SM_SYSTEM_MESSAGE;
import com.aionemu.gameserver.services.teleport.TeleportService;
import com.aionemu.gameserver.utils.PacketSendUtility;
import com.aionemu.gameserver.utils.ThreadPoolManager;

/**
 * @author Lost Academy Team & Durak
 */
@XmlAccessorType(XmlAccessType.FIELD)
@XmlType(name = "MultiReturnAction")
public class MultiReturnAction extends AbstractItemAction {

	@XmlAttribute(name = "id")
	protected int id;

	@Override
	public boolean canAct(Player player, Item item, Item targetItem, Object... params) {
		if (params != null && params.length > 0 && params[0] instanceof Integer indexReturn) {
			var list = DataManager.MULTIRETURN_DATA.getReturnLocListById(id);
			if (list == null || indexReturn < 0 || indexReturn >= list.size()) {
				return false;
			}
			ReturnLocList loc = list.get(indexReturn);
			if (loc != null && loc.getAlias() != null && loc.getWorldid() > 0) {
				return TeleportService.canUseTeleportScroll(player, loc.getAlias().toUpperCase(), loc.getWorldid(), true);
			}
		}
		return true;
	}

	@Override
	public void act(final Player player, final Item item, final Item targetItem, Object... params) {
		int castingDelay = item.getItemTemplate().getCastingDelay();
		int indexReturn = (int) params[0];
		PacketSendUtility.broadcastPacket(player,
			new SM_ITEM_USAGE_ANIMATION(player.getObjectId(), item.getObjectId(), item.getItemId(), castingDelay, 0, 0), true);

		final ItemUseObserver observer = new ItemUseObserver() {

			@Override
			public void abort() {
				player.getController().cancelTask(TaskId.ITEM_USE);
				PacketSendUtility.sendPacket(player, SM_SYSTEM_MESSAGE.STR_ITEM_CANCELED());
				PacketSendUtility.broadcastPacket(player, new SM_ITEM_USAGE_ANIMATION(player.getObjectId(), item.getObjectId(), item.getItemId(), 0, 2, 0),
					true);
				player.getObserveController().removeObserver(this);
			}
		};
		if (castingDelay <= 0) {
			finishUse(player, item, observer, indexReturn);
			return;
		}

		player.getObserveController().attach(observer);
		player.getController().addTask(TaskId.ITEM_USE, ThreadPoolManager.getInstance().schedule(() -> {
			player.getObserveController().removeObserver(observer);
			finishUse(player, item, observer, indexReturn);
		}, castingDelay));
	}

	private void finishUse(Player player, Item item, ItemUseObserver observer, int indexReturn) {
		var list = DataManager.MULTIRETURN_DATA.getReturnLocListById(id);
		ReturnLocList loc = (list != null && indexReturn >= 0 && indexReturn < list.size()) ? list.get(indexReturn) : null;
		if (loc != null && loc.getAlias() != null && loc.getWorldid() > 0) {
			String portalName = loc.getAlias().toUpperCase();
			if (!TeleportService.canUseTeleportScroll(player, portalName, loc.getWorldid(), true)) {
				observer.abort();
				return;
			}
			if (!player.getInventory().decreaseByObjectId(item.getObjectId(), 1)) {
				observer.abort();
				return;
			}
			player.startCooldown(item);
			TeleportService.useTeleportScroll(player, portalName, loc.getWorldid());
			PacketSendUtility.sendPacket(player, SM_SYSTEM_MESSAGE.STR_USE_ITEM(item.getL10n()));
		}
	}
}
