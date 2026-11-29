package com.aionemu.gameserver.network.aion.serverpackets;

import static com.aionemu.gameserver.network.aion.serverpackets.AbstractPlayerInfoPacket.CHARNAME_MAX_LENGTH;

import com.aionemu.gameserver.model.house.House;
import com.aionemu.gameserver.model.templates.housing.PartType;
import com.aionemu.gameserver.network.aion.AionServerPacket;

/**
 * @author Lost Academy Team & Durak
 */
public abstract class AbstractHouseInfoPacket extends AionServerPacket {

	public static final int SIGN_NOTICE_MAX_LENGTH = 64;
	protected final House house;

	protected AbstractHouseInfoPacket(House house) {
		this.house = house;
	}

	protected void writeCommonInfo() {
		writeD(0);
		writeD(house.getAddress().getId());
		writeD(house.getOwnerId());
		writeD(house.getBuilding().getType().getId());
		writeC(1); // unk

		writeD(house.getBuilding().getId());
		writeC(house.getHouseOwnerStates());
		writeC(house.getDoorState().getId());

		writeS(house.getOwnerName(), CHARNAME_MAX_LENGTH);

		writeD(0); // legion id (removed in Battle Royale)

		writeC(house.isShowOwnerName() ? 1 : 0);
		writeS(house.getSignNotice(), SIGN_NOTICE_MAX_LENGTH); // client can display much longer strings but then decor won't show

		for (PartType partType : PartType.values()) {
			for (int roomNo = 0; roomNo < partType.getRooms(); roomNo++) {
				Integer decorId = house.getRegistry().getUsedDecorId(partType, roomNo);
				writeD(decorId == null ? 0 : decorId);
			}
		}
		writeD(0);
		writeD(0);
		writeC(0); // show legion flags near house door: 0 = none
		writeB(new byte[6]); // legion emblem & color
	}
}
