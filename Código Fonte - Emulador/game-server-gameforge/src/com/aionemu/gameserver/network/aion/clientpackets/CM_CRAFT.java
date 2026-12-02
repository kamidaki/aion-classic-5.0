package com.aionemu.gameserver.network.aion.clientpackets;

import java.util.HashMap;
import java.util.Map;
import java.util.Set;

import com.aionemu.gameserver.GameServer;
import com.aionemu.gameserver.model.gameobjects.VisibleObject;
import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.network.aion.AionClientPacket;
import com.aionemu.gameserver.network.aion.AionConnection.State;
import com.aionemu.gameserver.services.craft.CraftService;
import com.aionemu.gameserver.skillengine.task.CraftingTask;
import com.aionemu.gameserver.utils.PositionUtil;

/**
 * @author Lost Academy Team & Durak
 */
public class CM_CRAFT extends AionClientPacket {

	private int unk;
	private int targetTemplateId;
	private int recipeId;
	private int targetObjId;
	private int craftType;
	private Map<Integer, Long> materialsData;

	public CM_CRAFT(int opcode, Set<State> validStates) {
		super(opcode, validStates);
	}

	@Override
	protected void readImpl() {
		// Classic 5.0 C_COMBINE (0x011F, Game.dll 0x1801655B0 & 0x1805AA3B5):
		// [C unk][D targetTemplateId][D recipeId][D targetObjId][H materialsCount] + n * ([D itemId][Q itemCount])
		materialsData = new HashMap<>();
		unk = readUC();
		targetTemplateId = readD();
		recipeId = readD();
		targetObjId = readD();
		int materialsCount = readUH();
		craftType = 0;
		for (int i = 0; i < materialsCount && getRemainingBytes() >= 12; i++)
			materialsData.put(readD(), readQ());
	}

	@Override
	protected void runImpl() {
		Player player = getConnection().getActivePlayer();

		if (player == null || !player.isSpawned())
			return;
		if (unk == 0 && recipeId == 0) {
			// Cancel active craft (Game.dll 0x1805AA3B5 sends 15 zero bytes)
			if (player.getInteractionTask() instanceof CraftingTask craftingTask && craftingTask.isInProgress()) {
				craftingTask.abort();
			}
			return;
		}
		if (GameServer.isShuttingDownSoon()) // stop crafting to avoid unnecessary material loss 
			return;

		// 129 = Morph Substances
		if (unk != 129) {
			VisibleObject staticObject = player.getKnownList().getObject(targetObjId);
			if (staticObject == null || !PositionUtil.isInRange(player, staticObject, 10)
				|| staticObject.getObjectTemplate().getTemplateId() != targetTemplateId)
				return;
		}

		CraftService.startCrafting(player, recipeId, targetObjId, craftType, materialsData);
	}
}
